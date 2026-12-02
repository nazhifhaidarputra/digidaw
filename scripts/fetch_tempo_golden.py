#!/usr/bin/env python3
"""Fetches the golden set for the tempo detection tests: real music loops with expert BPMs.

The loops come from the Freesound Loop Dataset (FSL10K, https://zenodo.org/records/3967852,
Ramires et al., ISMIR 2020). Its annotations are CC BY 4.0 and every loop carries its own
Creative Commons license; only CC0 and CC BY loops are used here. The 8.8 GB archive is not
downloaded: the loops are read out of it with HTTP range requests.

A loop is used when every expert who annotated it agreed on one BPM, marked the tempo as
defined, the loop as well cut, and did not discard it. The selection is deterministic,
spread over tempo ranges, and limited per uploader so no single sample pack dominates.

Usage: python3 -I scripts/fetch_tempo_golden.py [--count N] [--out DIR]

The default output, rust/karbeat-analysis/golden-data/, is ignored by git. It holds
audio/<freesound id>.wav and manifest.tsv (id, bpm, license, author, name, url) for
attribution. Running the script again downloads only what is missing.
"""

import argparse
import hashlib
import http.client
import io
import json
import struct
import sys
import time
import urllib.error
import urllib.request
import zipfile
from collections import defaultdict
from pathlib import Path

RECORD = "https://zenodo.org/api/records/3967852/files"
ANNOTATIONS_URL = f"{RECORD}/annotations.zip/content"
ANNOTATIONS_MD5 = "3920ee437802cf047a990b2968fa066c"
ARCHIVE_URL = f"{RECORD}/FSL10K.zip/content"
ARCHIVE_SIZE = 8_841_802_341
LICENSES = {
    "http://creativecommons.org/publicdomain/zero/1.0/": "CC0-1.0",
    "http://creativecommons.org/licenses/by/3.0/": "CC-BY-3.0",
    "http://creativecommons.org/licenses/by/4.0/": "CC-BY-4.0",
}
# Tempo ranges the selection is spread over, as (lowest, highest) BPM.
TEMPO_BINS = [(0, 80), (80, 100), (100, 120), (120, 140), (140, 160), (160, 1000)]
PER_UPLOADER = 3
MIN_SECONDS = 2.0
MAX_SECONDS = 120.0
ATTEMPTS = 4
USER_AGENT = "tempo-golden-fetch/1.0"


def request(url, headers=None, length=None):
    """Reads `url`, retrying transient failures and, with `length`, short reads."""
    for attempt in range(1, ATTEMPTS + 1):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, **(headers or {})})
            with urllib.request.urlopen(req, timeout=120) as response:
                data = response.read()
            if length is not None and len(data) != length:
                raise http.client.IncompleteRead(data, length - len(data))
            return data
        except (urllib.error.URLError, http.client.HTTPException, TimeoutError, ConnectionError) as error:
            if attempt == ATTEMPTS:
                raise
            print(f"  retrying after: {error}", file=sys.stderr)
            time.sleep(2 * attempt)
    raise AssertionError("unreachable")


class RemoteFile:
    """A read-only, seekable view of a remote file, fetched in blocks with range requests."""

    BLOCK = 1 << 21

    def __init__(self, url, size):
        self.url, self.size, self.pos = url, size, 0
        self.cache_start, self.cache = 0, b""

    def seekable(self):
        return True

    def tell(self):
        return self.pos

    def seek(self, offset, whence=0):
        base = {0: 0, 1: self.pos, 2: self.size}[whence]
        self.pos = base + offset
        return self.pos

    def read(self, n=-1):
        if n is None or n < 0:
            n = self.size - self.pos
        n = min(n, self.size - self.pos)
        if n <= 0:
            return b""
        offset = self.pos - self.cache_start
        if not (0 <= offset and offset + n <= len(self.cache)):
            end = min(self.pos + max(n, self.BLOCK), self.size) - 1
            self.cache = request(self.url, {"Range": f"bytes={self.pos}-{end}"}, end + 1 - self.pos)
            self.cache_start, offset = self.pos, 0
        data = self.cache[offset : offset + n]
        self.pos += len(data)
        return data


def agreed_bpms(annotations_zip):
    """Freesound id -> BPM, for loops every annotator agreed on, with the annotator count."""
    by_sound = defaultdict(list)
    for name in annotations_zip.namelist():
        if name.endswith(".json") and "sound-" in name:
            sound = name.rsplit("sound-", 1)[1].removesuffix(".json")
            by_sound[sound].append(json.loads(annotations_zip.read(name)))
    agreed = {}
    for sound, annotations in by_sound.items():
        usable = all(
            not a.get("discard")
            and a.get("defined_tempo")
            and a.get("well_cut")
            and str(a.get("bpm", "")).strip() not in ("", "none")
            for a in annotations
        )
        if not usable:
            continue
        bpms = {round(float(a["bpm"]), 3) for a in annotations}
        if len(bpms) == 1:
            agreed[sound] = (bpms.pop(), len(annotations))
    return agreed


def wav_seconds(data):
    """Duration of a WAV file the Rust tests can read (PCM or float), else None."""
    if len(data) < 12 or data[:4] != b"RIFF" or data[8:12] != b"WAVE":
        return None
    position, fmt, data_size = 12, None, None
    while position + 8 <= len(data):
        chunk, size = data[position : position + 4], struct.unpack("<I", data[position + 4 : position + 8])[0]
        body = data[position + 8 : position + 8 + size]
        if chunk == b"fmt " and len(body) >= 16:
            fmt = struct.unpack("<HHIIHH", body[:16])
        elif chunk == b"data":
            data_size = size
        position += 8 + size + (size & 1)
    if fmt is None or data_size is None:
        return None
    tag, channels, rate, _, block_align, bits = fmt
    readable = (tag == 1 and bits in (8, 16, 24, 32)) or (tag == 3 and bits == 32) or tag == 0xFFFE
    if not readable or channels == 0 or rate == 0 or block_align == 0:
        return None
    return data_size / block_align / rate


def ordered_candidates(agreed, metadata):
    """Usable loops in a stable pseudo-random order, multi-annotator loops first."""
    candidates = []
    for sound, (bpm, annotators) in agreed.items():
        info = metadata.get(sound)
        if info is None or info.get("license") not in LICENSES:
            continue
        key = hashlib.sha256(sound.encode()).hexdigest()
        candidates.append((annotators < 2, key, sound, bpm, info))
    candidates.sort()
    return candidates


def main():
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--count", type=int, default=180, help="number of loops (default 180)")
    parser.add_argument("--out", type=Path, default=root / "rust/karbeat-analysis/golden-data")
    args = parser.parse_args()
    audio_dir = args.out / "audio"
    audio_dir.mkdir(parents=True, exist_ok=True)

    print("Fetching FSL10K annotations")
    raw = request(ANNOTATIONS_URL)
    if hashlib.md5(raw).hexdigest() != ANNOTATIONS_MD5:
        sys.exit("annotations.zip checksum mismatch")
    agreed = agreed_bpms(zipfile.ZipFile(io.BytesIO(raw)))

    print("Reading the FSL10K archive index")
    archive = zipfile.ZipFile(RemoteFile(ARCHIVE_URL, ARCHIVE_SIZE))
    # Audio is named by Freesound id, sometimes followed by `_<uploader id>`.
    members = {
        Path(info.filename).stem.split("_")[0]: info
        for info in archive.infolist()
        if "/audio/" in f"/{info.filename}" and info.filename.endswith(".wav")
    }
    metadata = json.loads(archive.read("metadata.json"))

    per_bin = -(-args.count // len(TEMPO_BINS))
    bins = defaultdict(int)
    uploaders = defaultdict(int)
    rows = []
    for _, _, sound, bpm, info in ordered_candidates(agreed, metadata):
        if len(rows) >= args.count:
            break
        tempo_bin = next(i for i, (low, high) in enumerate(TEMPO_BINS) if low <= bpm < high)
        uploader = info.get("username", "")
        member = members.get(sound)
        if member is None or bins[tempo_bin] >= per_bin or uploaders[uploader] >= PER_UPLOADER:
            continue
        target = audio_dir / f"{sound}.wav"
        if target.is_file():
            data = target.read_bytes()
        else:
            data = archive.read(member)
        seconds = wav_seconds(data)
        if seconds is None or not MIN_SECONDS <= seconds <= MAX_SECONDS:
            continue
        if not target.is_file():
            partial = target.with_suffix(".part")
            partial.write_bytes(data)
            partial.rename(target)
        bins[tempo_bin] += 1
        uploaders[uploader] += 1
        url = f"https://freesound.org/s/{sound}/"
        name = str(info.get("name", "")).replace("\t", " ").replace("\n", " ")
        rows.append(f"{sound}\t{bpm:g}\t{LICENSES[info['license']]}\t{uploader}\t{name}\t{url}")
        print(f"  [{len(rows)}/{args.count}] {sound} {bpm:g} BPM ({seconds:.1f} s)")

    header = "id\tbpm\tlicense\tauthor\tname\turl"
    (args.out / "manifest.tsv").write_text("\n".join([header, *rows]) + "\n", encoding="utf-8")
    print(f"Wrote {len(rows)} loops to {args.out}")


if __name__ == "__main__":
    main()
