## Export ranges

workspace-export-range-whole-song = Seluruh lagu
workspace-export-range-loop = Wilayah loop

## Crash recovery

workspace-recovery-unclean-title = { -app-name } tidak tertutup dengan benar
workspace-recovery-forced-title = { -app-name } ditutup paksa
workspace-recovery-reports-title = Laporan crash
workspace-recovery-reports-help = Laporan crash tetap tersimpan di komputer ini. Ekspor salah satunya untuk dibagikan saat melaporkan bug.
workspace-recovery-nothing = Tidak ada lagi yang perlu dipulihkan.
workspace-recovery-delete-reports = Hapus laporan
workspace-recovery-auto-saved = Pekerjaan yang belum disimpan telah disimpan otomatis
workspace-recovery-saved-from = "{ $name }" dari { $time }
workspace-recovery-discard = Buang
workspace-recovery-recover = Pulihkan
workspace-recovery-export-report = Ekspor laporan
workspace-recovery-export-dialog = Ekspor laporan crash

## Recent projects

workspace-recent-read-failed = Tidak dapat membaca proyek terbaru
workspace-recent-empty = Tidak ada proyek terbaru
workspace-recent-clear = Kosongkan Daftar Terbaru
workspace-recent-clear-failed = Tidak dapat mengosongkan proyek terbaru
workspace-recent-missing-title = Proyek tidak ditemukan
workspace-recent-missing-message = "{ $name }" sudah tidak ada. Hapus dari Buka terbaru?
workspace-recent-remove-failed = Tidak dapat menghapus proyek terbaru

## Unsaved changes

workspace-unsaved-title = Perubahan belum disimpan
workspace-unsaved-message = Simpan perubahan pada "{ $name }" sebelum menutupnya? Perubahan yang belum disimpan akan hilang.
workspace-unsaved-discard = Jangan simpan

## Export panel

workspace-export-title = Ekspor Proyek
workspace-export-choose-directory = Pilih folder ekspor terlebih dahulu.
workspace-export-failed = Ekspor gagal
workspace-export-file-name = Nama File
workspace-export-location = Lokasi Ekspor
workspace-export-select-directory = Pilih Folder...
workspace-export-format = Format
workspace-export-sample-rate = Sample Rate
workspace-export-bit-depth = Bit Depth / Bitrate
workspace-export-tail = Penanganan Ekor
workspace-export-tail-cut = Potong Sisa
workspace-export-tail-leave = Biarkan Sisa
workspace-export-tail-wrap = Lipat Sisa
workspace-export-range = Rentang
workspace-export-range-help = Ekspor wilayah loop dimulai di tengah lagu: not yang dimulai sebelumnya tetap diam.
workspace-export-range-help-midi = Ekspor wilayah loop dimulai di awal loop. Not yang melewati batasnya dipotong di sana.
workspace-export-midi-help = Menyimpan not, pedal, pitch bend, CC, dan tempo trek MIDI. Trek audio tidak disertakan.
workspace-export-open-folder = Buka folder setelah ekspor
workspace-export-rendering = Me-render: { $percent }%
workspace-export-cancel = Batalkan Ekspor
workspace-export-start = Ekspor Audio

## Files

workspace-file-type-project = Proyek Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Proyek Karbeat (.karbeat)
workspace-file-type-channel-template = Templat Kanal (.effch)
workspace-file-type-audio = Audio { $format } (.{ $extension })
workspace-file-export = Ekspor
workspace-file-open-project = Buka proyek
workspace-file-save-project = Simpan proyek
workspace-file-save-template = Simpan templat kanal
workspace-file-open-template = Muat templat kanal
workspace-saving-project = Menyimpan proyek...
workspace-loading-project = Memuat proyek...
workspace-creating-project = Membuat proyek...
workspace-untitled = Tanpa Judul
workspace-sample-folder-dialog = Tambah folder sumber sampel
workspace-mixer-telemetry-unavailable = Telemetri mixer tidak tersedia
workspace-master-scope-unavailable = Tampilan keluaran master tidak tersedia
workspace-master-scope-waveform = Bentuk gelombang keluaran master. Klik untuk menampilkan spektrum.
workspace-master-scope-spectrum = Spektrum keluaran master. Klik untuk menampilkan bentuk gelombang.
workspace-loudness-unavailable = Meter kenyaringan tidak tersedia
workspace-loudness-tooltip = Kenyaringan dan puncak hasil mix akhir. M: 400 ms terakhir, S: 3 detik terakhir, I: sejak pengaturan ulang terakhir. Klik untuk mengatur ulang I dan puncak.
workspace-loudness-peak = Puncak

## Control panel

workspace-view-tracks = Trek
workspace-view-piano-roll = Piano Roll
workspace-view-mixer = Mixer
workspace-view-source = Sumber
workspace-transport-play = Putar
workspace-transport-pause = Jeda
workspace-transport-stop = Berhenti
workspace-transport-loop = Loop
workspace-snap-to-grid = Tempel ke Grid
workspace-follow-playhead = Ikuti Playhead
workspace-metronome = Metronom
workspace-count-in = { $bars ->
    [0] Hitungan masuk sebelum merekam: mati
   *[other] Hitungan masuk sebelum merekam: { $bars } bar
}
workspace-punch = Punch in/out: rekam hanya di dalam wilayah punch
workspace-midi-keyboard = KB MIDI
workspace-tool-pan-select = Geser/Pilih
workspace-tool-slice = Iris
workspace-tool-cut = Potong
workspace-tool-draw = Gambar
workspace-tool-move = Pindah
workspace-tool-delete = Hapus
workspace-tool-range-select = Pilih Rentang
workspace-tool-select = Pilih
workspace-tool-resize = Ubah Ukuran
workspace-tool-time-rift = Celah Waktu
workspace-readout-signature = SIG
workspace-readout-bar = BAR
workspace-readout-beat = KETUK
workspace-readout-time = WAKTU
workspace-readout-count-in = HITUNGAN
workspace-dock-switch-view = Ganti tampilan
workspace-dock-pick-tool = Pilih alat
workspace-dock-more = Kontrol lainnya

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Otomasi tempo mengendalikan tempo. Perubahan mengatur tempo proyek, yang dipakai selama otomasi nonaktif.
