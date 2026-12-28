## Export ranges

workspace-export-range-whole-song = Seluruh lagu
workspace-export-range-loop = Area loop

## Crash recovery

workspace-recovery-unclean-title = { -app-name } tidak tertutup dengan benar
workspace-recovery-forced-title = { -app-name } ditutup paksa
workspace-recovery-reports-title = Laporan crash
workspace-recovery-reports-help = Laporan crash hanya tersimpan di komputer ini. Kalau mau melaporkan bug, ekspor salah satunya lalu kirimkan.
workspace-recovery-nothing = Tidak ada lagi yang bisa dipulihkan.
workspace-recovery-delete-reports = Hapus laporan
workspace-recovery-auto-saved = Pekerjaan Anda yang belum disimpan sudah kami amankan
workspace-recovery-saved-from = "{ $name }", { $time }
workspace-recovery-discard = Buang
workspace-recovery-recover = Pulihkan
workspace-recovery-export-report = Ekspor laporan
workspace-recovery-export-dialog = Ekspor laporan crash

## Recent projects

workspace-recent-read-failed = Gagal membaca proyek terbaru
workspace-recent-empty = Belum ada proyek terbaru
workspace-recent-clear = Kosongkan Daftar Terbaru
workspace-recent-clear-failed = Gagal mengosongkan daftar proyek terbaru
workspace-recent-missing-title = Proyek tidak ditemukan
workspace-recent-missing-message = "{ $name }" sudah tidak ada. Hapus dari daftar terbaru?
workspace-recent-remove-failed = Gagal menghapus proyek dari daftar

## Unsaved changes

workspace-unsaved-title = Perubahan belum disimpan
workspace-unsaved-message = Simpan dulu perubahan di "{ $name }" sebelum ditutup? Kalau tidak, perubahannya akan hilang.
workspace-unsaved-discard = Tidak usah

## Export panel

workspace-export-title = Ekspor Proyek
workspace-export-choose-directory = Pilih dulu folder tujuan ekspornya.
workspace-export-failed = Ekspor gagal
workspace-export-file-name = Nama File
workspace-export-location = Lokasi Ekspor
workspace-export-select-directory = Pilih Folder...
workspace-export-format = Format
workspace-export-sample-rate = Sample Rate
workspace-export-bit-depth = Bit Depth / Bitrate
workspace-export-tail = Sisa Bunyi di Akhir
workspace-export-tail-cut = Potong
workspace-export-tail-leave = Biarkan
workspace-export-tail-wrap = Sambung ke Awal
workspace-export-range = Rentang
workspace-export-range-help = Ekspor area loop dimulai di tengah lagu, jadi not yang mulai sebelum area itu tidak ikut terdengar.
workspace-export-range-help-midi = Ekspor dimulai dari awal loop. Not yang melewati batas loop dipotong di batas itu.
workspace-export-midi-help = Menyimpan not, pedal, pitch bend, CC, dan tempo dari trek MIDI. Trek audio tidak ikut disimpan.
workspace-export-open-folder = Buka foldernya setelah ekspor
workspace-export-rendering = Me-render: { $percent }%
workspace-export-cancel = Batalkan Ekspor
workspace-export-start = Ekspor Audio

## Files

workspace-file-type-project = Proyek Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Proyek Karbeat (.karbeat)
workspace-file-type-channel-template = Template Channel (.effch)
workspace-file-type-audio = Audio { $format } (.{ $extension })
workspace-file-export = Ekspor
workspace-file-open-project = Buka proyek
workspace-file-save-project = Simpan proyek
workspace-file-save-template = Simpan template channel
workspace-file-open-template = Muat template channel
workspace-saving-project = Menyimpan proyek...
workspace-loading-project = Memuat proyek...
workspace-creating-project = Membuat proyek...
workspace-untitled = Tanpa Judul
workspace-sample-folder-dialog = Tambah folder sumber sampel
workspace-mixer-telemetry-unavailable = Meter mixer tidak tersedia
workspace-master-scope-unavailable = Tampilan output master tidak tersedia
workspace-master-scope-waveform = Waveform output master. Klik untuk melihat spektrum.
workspace-master-scope-spectrum = Spektrum output master. Klik untuk melihat waveform.
workspace-loudness-unavailable = Meter loudness tidak tersedia
workspace-loudness-tooltip = Loudness dan peak dari hasil mix akhir. M: 400 ms terakhir, S: 3 detik terakhir, I: sejak terakhir di-reset. Klik untuk me-reset I dan peak.
workspace-loudness-peak = Peak

## Control panel

workspace-view-tracks = Trek
workspace-view-piano-roll = Piano Roll
workspace-view-mixer = Mixer
workspace-view-source = Sumber
workspace-transport-play = Putar
workspace-transport-pause = Jeda
workspace-transport-stop = Berhenti
workspace-transport-loop = Loop
workspace-snap-to-grid = Snap ke Grid
workspace-follow-playhead = Ikuti Playhead
workspace-metronome = Metronom
workspace-count-in = { $bars ->
    [0] Count-in sebelum merekam: mati
   *[other] Count-in sebelum merekam: { $bars } bar
}
workspace-punch = Punch in/out: hanya merekam di dalam area punch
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
workspace-tool-time-rift = Time Rift
workspace-readout-signature = SIG
workspace-readout-bar = BAR
workspace-readout-beat = KETUK
workspace-readout-time = WAKTU
workspace-readout-count-in = COUNT-IN
workspace-dock-switch-view = Ganti tampilan
workspace-dock-pick-tool = Pilih alat
workspace-dock-more = Kontrol lainnya

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Tempo sekarang diatur oleh otomasi. Perubahan di sini mengatur tempo proyek, yang dipakai saat otomasinya mati.
