## Language

settings-language-title = Bahasa
settings-language-field = Bahasa aplikasi
settings-language-system = Bawaan sistem ({ $language })
settings-language-help = Mengganti bahasa menu, dialog, dan pesan. Nama parameter plugin tetap mengikuti plugin-nya.
settings-language-change-title = Ganti bahasa?
settings-language-change-warning = Bahasa aplikasi akan diganti. Ingat-ingat dulu letak menu ini, ya, supaya Anda tidak "lost in translation". Yakin mau mengganti bahasa?
settings-language-change-confirm = Ganti bahasa
settings-language-change-failed = Gagal mengganti bahasa
settings-language-load-failed = Gagal memuat pengaturan bahasa

## Settings screen

settings-title = Pengaturan
settings-close = Tutup pengaturan
settings-page-placeholder = Halaman ini belum tersedia.
settings-menu-general = Umum
settings-menu-general-description = Riwayat urungkan, simpan otomatis, folder, dan pengaturan umum lainnya.
settings-menu-host-devices = Host & Perangkat
settings-menu-host-devices-description = Pilih host audio, perangkat untuk memutar dan merekam, serta controller MIDI.
settings-menu-project = Proyek
settings-menu-project-description = Edit informasi yang tersimpan bersama proyek ini.
settings-menu-appearance = Tampilan
settings-menu-appearance-description = Ganti tema, warna, latar belakang, dan font.
settings-menu-audio = Audio
settings-menu-audio-description = Atur sample rate DSP, ukuran blok, dan suara metronom.
settings-menu-key-bindings = Pintasan Keyboard
settings-menu-key-bindings-description = Lihat dan ubah pintasan keyboard.
settings-menu-plugins = Plugin
settings-menu-plugins-description = Cari plugin pihak ketiga dan tentukan folder yang dipindai.
settings-menu-logs = Log
settings-menu-logs-description = Lihat log terbaru dan atur seberapa detail pencatatannya.
settings-menu-info = Info
settings-menu-info-description = Lihat versi aplikasi, kosongkan cache, dan laporkan bug.

## General

settings-general-history-limit = Batas riwayat urungkan
settings-general-history-entries = { $count } entri
settings-general-history-help = Makin kecil batasnya, makin hemat memori. Kalau batasnya diturunkan, langkah urungkan dan ulangi yang paling lama langsung dihapus. Pilihan Nonaktif mengosongkan semua riwayat.
settings-general-auto-save = Simpan otomatis
settings-general-auto-save-enable = Aktifkan simpan otomatis
settings-general-auto-save-interval = Simpan otomatis setiap
settings-general-auto-save-help = Simpan otomatis membuat salinan pemulihan dari perubahan yang belum disimpan, tanpa pernah menimpa file proyek Anda. Kalau { -app-name } crash, salinannya bisa dipulihkan saat aplikasi dibuka lagi.
settings-general-interval-seconds = { $count } detik
settings-general-interval-minutes = { $count } menit
settings-general-folders = Folder
settings-general-project-folder = Folder proyek bawaan
settings-general-project-folder-unset = Belum diatur. Dialog simpan dan buka akan dimulai dari lokasi pilihan sistem.
settings-general-project-folder-choose = Pilih folder proyek bawaan
settings-general-export-folder = Folder ekspor bawaan
settings-general-export-folder-unset = Belum diatur. Anda perlu memilih folder setiap kali mengekspor.
settings-general-export-folder-choose = Pilih folder ekspor bawaan
settings-general-folder-missing = Folder ini sudah tidak ada, jadi tidak dipakai lagi.
settings-general-recent-projects = Proyek terbaru
settings-general-recent-projects-show = Tampilkan proyek terbaru
settings-general-recent-projects-help = Menampilkan proyek yang baru dibuka di menu Proyek, bagian Buka yang terbaru. Kalau disembunyikan, daftarnya tetap ada.
settings-general-load-failed = Gagal memuat pengaturan
settings-general-history-apply-failed = Gagal menerapkan batas riwayat
settings-general-history-update-failed = Gagal memperbarui batas riwayat
settings-general-history-not-saved = Batas riwayat sudah berlaku, tapi gagal disimpan
settings-general-auto-save-load-failed = Gagal memuat pengaturan simpan otomatis
settings-general-auto-save-apply-failed = Gagal menerapkan pengaturan simpan otomatis
settings-general-auto-save-update-failed = Gagal memperbarui simpan otomatis
settings-general-auto-save-not-saved = Simpan otomatis sudah berlaku, tapi gagal disimpan
settings-general-folder-choose-failed = Gagal memilih folder
settings-general-folder-save-failed = Gagal menyimpan folder
settings-general-recent-projects-save-failed = Gagal menyimpan pengaturan proyek terbaru

## Audio

settings-audio-description = Pengaturan ini untuk pemrosesan audio di dalam aplikasi. Nilai stream perangkat di bawah hanya bisa dibaca, dan tidak masalah kalau berbeda.
settings-audio-sample-rate = Sample rate DSP
settings-audio-hertz = { $value } Hz
settings-audio-block-size = Ukuran blok DSP
settings-audio-frames = { $count } frame
settings-audio-block-latency = Satu blok DSP kira-kira { $milliseconds } ms. Blok yang lebih kecil mengurangi latensi, tapi CPU jadi bekerja lebih keras.
settings-audio-applying = Menerapkan…
settings-audio-revert = Kembalikan
settings-audio-metronome = Suara metronom
settings-audio-metronome-default = Klik bawaan
settings-audio-metronome-choose = Pilih suara
settings-audio-metronome-use-default = Pakai bawaan
settings-audio-metronome-help = Suara Anda diputar apa adanya di ketukan lemah, dan satu oktaf lebih tinggi di ketukan pertama. Setiap ketukan memotong sisa bunyi ketukan sebelumnya.
settings-audio-device-stream = Stream perangkat (hanya bisa dibaca)
settings-audio-device-stream-starting = Stream perangkat sedang dimulai…
settings-audio-device-output = Output: { $device }
settings-audio-device-sample-rate = Sample rate perangkat: { $value } Hz
settings-audio-device-buffer = Buffer callback perangkat: { $count } frame
settings-audio-device-channels = Channel: { $count }
settings-audio-reset-title = Pengaturan DSP kembali ke awal
settings-audio-reset-message = Nilai DSP yang tersimpan tidak didukung, jadi dikembalikan ke bawaan.
settings-audio-initialize-failed = Gagal menyiapkan pengaturan DSP
settings-audio-apply-failed = Gagal menerapkan pengaturan DSP
settings-audio-not-saved = Pengaturan DSP sudah berlaku, tapi gagal disimpan

## Host & Devices

settings-host-description = Pilih perangkat untuk memutar audio dan merekam ke trek audio.
settings-host-audio-host = Host audio
settings-host-system-default = Bawaan sistem
settings-host-output-device = Perangkat output
settings-host-system-default-output = Output bawaan sistem
settings-host-current-default = { $device } (bawaan saat ini)
settings-host-audio-input = Input audio
settings-host-input-enable = Aktifkan input audio
settings-host-input-help = Supaya trek audio bisa merekam dan memantau perangkat input. Otomatis menyala saat trek disiapkan untuk rekaman.
settings-host-input-device = Perangkat input
settings-host-system-default-input = Input bawaan sistem
settings-host-input-retry = Cari ulang perangkat input
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } channel
settings-host-retry = Cari ulang perangkat
settings-host-fallback-active = { $reason } Audio sekarang diputar di output bawaan sistem.
settings-host-active-stream = Stream perangkat aktif
settings-host-active-stream-summary = { $rate } Hz · { $frames } frame · { $channels } channel
settings-host-output-load-failed = Gagal memuat pengaturan output
settings-host-input-load-failed = Gagal memuat pengaturan input
settings-host-discover-hosts-failed = Gagal menemukan host audio
settings-host-saved-host-unavailable = Host audio pilihan Anda tidak tersedia.
settings-host-saved-output-unavailable = Perangkat output pilihan Anda tidak tersedia.
settings-host-output-fallback-title = Output audio berganti
settings-host-output-fallback-message = { $reason } Untuk sementara kami memakai output bawaan sistem.
settings-host-output-replaced-title = Diputar di perangkat lain
settings-host-output-replaced-message = Output pilihan Anda tidak tersedia, jadi audio diputar di { $device }.
settings-host-output-replaced-reason = Alasan: { $reason }
settings-host-output-replaced-retry = Coba lagi output pilihan saya
settings-host-output-replaced-retry-failed = Gagal beralih ke output pilihan Anda
settings-host-input-enabled-not-saved = Input audio sudah aktif, tapi pengaturannya gagal disimpan
settings-host-input-fallback-title = Input audio berganti
settings-host-input-fallback-message = Perangkat input pilihan Anda tidak tersedia, jadi kami memakai input bawaan sistem.
settings-host-input-change-failed = Gagal mengubah input audio
settings-host-input-not-saved = Input audio sudah diganti, tapi gagal disimpan
settings-host-midi = Controller MIDI
settings-host-midi-help = Controller yang aktif memainkan dan merekam trek MIDI yang disiapkan untuk rekaman. Kalau tidak ada, controller memainkan trek yang dipilih.
settings-host-midi-none = Controller MIDI tidak ditemukan. Colokkan satu, nanti muncul di sini.
settings-host-midi-unavailable = Gagal terhubung. Mungkin controller ini sedang dipakai aplikasi lain.
settings-host-midi-load-failed = Gagal memuat pengaturan controller MIDI
settings-host-midi-change-failed = Gagal mengubah controller MIDI
settings-host-midi-not-saved = Controller MIDI sudah diganti, tapi gagal disimpan
settings-host-discover-outputs-failed = Gagal menemukan perangkat output
settings-host-output-change-failed = Gagal mengubah output audio
settings-host-output-not-saved = Output audio sudah diganti, tapi gagal disimpan

## Project

settings-project-image-open-failed = Gagal membuka gambar
settings-project-cover-save-failed = Gagal menyimpan sampul
settings-project-updated = Info proyek diperbarui
settings-project-title = Judul
settings-project-title-required = Judulnya belum diisi
settings-project-author = Pembuat
settings-project-author-help = Kalau artisnya lebih dari satu, pisahkan dengan ;
settings-project-genre = Genre
settings-project-version = Versi proyek
settings-project-description = Deskripsi
settings-project-created-at = Dibuat pada
settings-project-saving = Menyimpan…
settings-project-save = Simpan info proyek
settings-project-cover = Sampul
settings-project-cover-help = Gambar persegi yang disertakan di audio hasil ekspor
settings-project-cover-choose = Pilih gambar…
settings-project-cover-replace = Ganti…
settings-project-changed-banner = Proyeknya berubah, sedangkan editan Anda di sini belum disimpan.
settings-project-keep-edits = Pertahankan editan
settings-project-reload = Muat ulang proyek

## Appearance

settings-appearance-color-theme = Tema warna
settings-appearance-load-theme = Muat tema JSON
settings-appearance-color-theme-help = Tema warna punya kecerahan dan warnanya sendiri. Pilih Bawaan kalau ingin memakai mode tema dan palet aksen.
settings-appearance-theme-mode = Mode tema
settings-appearance-mode-system = Sistem
settings-appearance-mode-light = Terang
settings-appearance-mode-dark = Gelap
settings-appearance-accent = Palet aksen
settings-appearance-background = Latar belakang ruang kerja
settings-appearance-background-default = Latar belakang bawaan
settings-appearance-background-choose = Pilih gambar
settings-appearance-background-crop = Pangkas gambar
settings-appearance-background-crop-preview = Pratinjau
settings-appearance-background-crop-help = Geser bagian dalam bingkai untuk memindahkannya, atau tarik sudutnya untuk mengubah ukuran. Bentuk pratinjau sama dengan jendela aplikasi.
settings-appearance-background-crop-reset = Tampilkan seluruh gambar
settings-appearance-background-fit = Ukuran gambar
settings-appearance-background-opacity = Opasitas latar belakang: { $percent }%
settings-appearance-font = Font aplikasi
settings-appearance-font-system = Font sistem
settings-appearance-font-system-named = Font sistem ({ $family })
settings-appearance-font-default = { $family } (bawaan)
settings-appearance-font-file = File font: { $file }
settings-appearance-font-search = Cari font
settings-appearance-font-choose = Pilih TTF atau OTF
settings-appearance-assets-help = { -app-name } memakai file Anda langsung dari lokasinya sekarang. Kalau filenya dipindah atau dihapus, tampilan kembali ke bawaan.
settings-appearance-theme = Tema
settings-appearance-theme-remove = Hapus tema
settings-appearance-theme-remove-title = Hapus tema warna?
settings-appearance-theme-remove-message = “{ $name }” akan dihapus dari menu tema.{ $active ->
    [yes] {" "}Tema ini sedang dipakai, jadi { -app-name } akan kembali ke tema Bawaan.
   *[no] {""}
}

    File { $file } tidak ikut terhapus, jadi bisa ditambahkan lagi lewat Muat tema JSON.
settings-appearance-palette-purple = Ungu
settings-appearance-palette-blue = Biru
settings-appearance-palette-teal = Hijau kebiruan
settings-appearance-palette-orange = Oranye
settings-appearance-palette-red = Merah
settings-appearance-palette-green = Hijau
settings-appearance-palette-pink = Merah muda
settings-appearance-palette-cyan = Sian
settings-appearance-palette-indigo = Nila
settings-appearance-palette-amber = Kuning amber
settings-appearance-palette-lime = Hijau limau
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Grafit
settings-appearance-fit-cover = Penuhi area
settings-appearance-fit-contain = Tampilkan utuh
settings-appearance-fit-fill = Regangkan
settings-appearance-load-failed = Gagal memuat pengaturan tampilan
settings-appearance-background-unavailable-title = Gambar latar belakang tidak ditemukan
settings-appearance-background-unavailable-message = Gambar latar pilihan Anda tidak tersedia, jadi kami memakai latar bawaan.
settings-appearance-font-unavailable-title = Font tidak ditemukan
settings-appearance-font-unavailable-default-message = Font pilihan Anda tidak tersedia, jadi kami memakai font bawaan.
settings-appearance-theme-unavailable-title = Tema warna tidak bisa dipakai
settings-appearance-theme-unavailable-message = { $count } file tema warna hilang atau sudah tidak valid, jadi kami hapus dari menu tema.
settings-appearance-theme-apply-failed = Gagal menerapkan tema warna
settings-appearance-theme-choose-failed = Gagal memilih tema warna
settings-appearance-theme-load-failed = Gagal memuat tema warna
settings-appearance-theme-remove-failed = Gagal menghapus tema warna
settings-appearance-background-choose-failed = Gagal memilih gambar latar belakang
settings-appearance-font-choose-failed = Gagal memilih font
settings-appearance-font-load-failed = Gagal memuat font
settings-appearance-not-saved = Tampilan sudah berubah, tapi gagal disimpan

## Key bindings

settings-keys-search = Cari perintah
settings-keys-reset-all = Atur ulang semua
settings-keys-no-match = Tidak ada perintah yang cocok.
settings-keys-capture-hint = { $hint } Tekan Escape untuk membatalkan.
settings-keys-reset-all-title = Atur ulang semua pintasan?
settings-keys-reset-all-message = Semua perintah akan kembali ke pintasan bawaannya.
settings-keys-default = Bawaan: { $chord }
settings-keys-reset = Atur ulang { $command }
settings-keys-change = Ubah
settings-keys-change-title = Ubah { $command }
settings-keys-press = Tekan pintasan yang baru

## Plugins

settings-plugins-description = { -app-name } mengingat plugin yang sudah ditemukan dan hanya memindai kalau diminta. Setiap plugin diperiksa di proses terpisah, jadi plugin yang bermasalah tidak membuat aplikasi crash.
settings-plugins-additional-folders = Folder tambahan untuk dipindai
settings-plugins-no-additional-folders = Belum ada folder tambahan.
settings-plugins-add-folder = Tambah folder
settings-plugins-system-folders = Folder sistem yang dipindai
settings-plugins-no-system-folders = Sistem ini tidak punya folder plugin standar.
settings-plugins-timeout = Batas waktu per plugin
settings-plugins-scanning = Memindai…
settings-plugins-scan-now = Pindai sekarang
settings-plugins-cancelling = Membatalkan…
settings-plugins-cancel-scan = Batalkan pemindaian
settings-plugins-retry-failed = Coba lagi plugin yang gagal atau diblokir
settings-plugins-preparing = Menyiapkan pemindaian…
settings-plugins-progress = { $completed } dari { $total } modul · { $count } plugin ditemukan
settings-plugins-scan-cancelled = Pemindaian dibatalkan. { $count } plugin tetap disimpan di daftar.
settings-plugins-scan-complete = Pemindaian selesai. { $count } plugin ditemukan.
settings-plugins-failures = { $count } plugin gagal dipindai
settings-plugins-external-catalog = Plugin eksternal
settings-plugins-catalog-summary = { $available } tersedia, { $unavailable } tidak tersedia
settings-plugins-remove-folder = Hapus folder
settings-plugins-folder-choose = Pilih folder plugin
settings-plugins-initialize-failed = Gagal menyiapkan pengaturan plugin
settings-plugins-folder-choose-failed = Gagal memilih folder plugin
settings-plugins-save-failed = Gagal menyimpan pengaturan plugin
settings-plugins-scan-failed = Pemindaian plugin gagal
settings-plugins-cancel-failed = Gagal membatalkan pemindaian plugin

## Logs

settings-logs-description = Log dari aplikasi (Flutter) dan mesin audio (Rust), lengkap dengan keterangan asalnya.
settings-logs-capture-level = Tingkat pencatatan
settings-logs-retained = Entri yang disimpan
settings-logs-search = Cari log
settings-logs-display-level = Tingkat tampilan
settings-logs-source = Sumber
settings-logs-source-all = Semua
settings-logs-resume = Lanjutkan tampilan
settings-logs-pause = Jeda tampilan
settings-logs-copy = Salin hasil filter
settings-logs-export = Ekspor hasil filter
settings-logs-count = { $shown } ditampilkan • { $captured }/{ $maximum } tercatat{ $paused ->
    [yes] {" "}• tampilan dijeda
   *[no] {""}
}
settings-logs-empty = Tidak ada log yang cocok.
settings-logs-copy-failed = Gagal menyalin log
settings-logs-copied = Log hasil filter disalin
settings-logs-export-failed = Gagal mengekspor log
settings-logs-exported = Log tersimpan di { $path }
settings-logs-export-dialog = Ekspor log { -app-name }
settings-logs-clear-title = Hapus semua log?
settings-logs-clear-message = Semua isi penampil log akan dihapus.
settings-logs-clear-confirm = Hapus log
settings-logs-load-failed = Gagal memuat pengaturan log
settings-logs-not-saved = Pengaturan log sudah berlaku, tapi gagal disimpan

## Info

settings-info-description = { -app-name } adalah digital audio workstation lintas platform yang dibangun dengan Flutter dan Rust.
settings-info-application = Aplikasi
settings-info-version-unavailable = Informasi versi tidak ditemukan.
settings-info-name = Nama
settings-info-version = Versi
settings-info-distribution = Paket
settings-info-distribution-debian = Paket Debian (.deb)
settings-info-distribution-rpm = Paket RPM
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Arsip (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Penginstal Windows
settings-info-distribution-windows-portable = Windows portabel (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Di-build dari kode sumber
settings-info-cache = Cache
settings-info-cache-size = Ukuran
settings-info-cache-clearable = Bisa dikosongkan
settings-info-cache-help = Ini menghapus sisa audio dari proyek yang sudah ditutup dan render sebelumnya. Daftar plugin, sampul proyek, dan file yang dipakai proyek yang sedang terbuka tetap aman.
settings-info-cache-clear = Kosongkan cache
settings-info-cache-clear-title = Kosongkan cache?
settings-info-cache-clear-message = File sisa sebesar { $size } akan dihapus permanen. Proyek yang sudah disimpan tidak terpengaruh.
settings-info-cache-cleared = Cache dikosongkan, ruang { $size } kembali lega
settings-info-cache-clear-failed = Gagal mengosongkan cache
settings-info-cache-unavailable = Ukuran cache tidak bisa dibaca.
settings-info-report-bug = Laporkan bug
settings-info-report-bug-help = Mohon cantumkan versi { -app-name }, sistem operasi, cara memunculkan bug-nya, hasil yang seharusnya, dan apa yang terjadi, plus log kalau ada.
settings-info-copy-url = Salin URL laporan bug
settings-info-copy-url-failed = Gagal menyalin URL
settings-info-url-copied = URL laporan bug disalin

## Cover art and file dialogs

settings-cover-crop-title = Pangkas sampul
settings-cover-crop-help = Geser untuk memindahkan, scroll atau cubit untuk zoom
settings-cover-crop-use = Pakai gambar
settings-project-cover-dialog = Pilih gambar sampul
settings-audio-metronome-dialog = Pilih suara metronom
settings-audio-metronome-setting-load-failed = Gagal memuat pengaturan suara metronom
settings-audio-metronome-unavailable-title = Suara metronom tidak ditemukan
settings-audio-metronome-unavailable-message = Suara metronom pilihan Anda tidak tersedia, jadi kami memakai klik bawaan.
settings-audio-metronome-choose-failed = Gagal memilih suara metronom
settings-audio-metronome-load-failed = Gagal memuat suara metronom
settings-audio-metronome-restore-failed = Gagal mengembalikan suara metronom bawaan
settings-audio-metronome-not-saved = Suara metronom sudah diganti, tapi gagal disimpan
settings-appearance-background-dialog = Pilih latar belakang ruang kerja
settings-appearance-font-dialog = Pilih font aplikasi
settings-appearance-theme-dialog = Pilih tema warna
settings-appearance-theme-too-large = File tema warna lebih besar dari 1 MB

## Color theme files

settings-theme-invalid = Tema warna ini tidak bisa dipakai:
settings-theme-invalid-json = File ini bukan JSON yang valid: { $reason }
settings-theme-not-object = Tema harus berupa objek JSON.
settings-theme-unknown-field = Field "{ $field }" tidak dikenali.
settings-theme-missing-field = "{ $field }" belum ada.
settings-theme-colors-not-object = "colors" harus berupa objek berisi peran warna.
settings-theme-name-not-text = "name" harus berupa teks.
settings-theme-name-empty = "name" tidak boleh kosong.
settings-theme-name-too-long = "name" paling banyak { $maximum } karakter.
settings-theme-brightness-invalid = "brightness" harus "light" atau "dark".
settings-theme-missing-color = Warna wajib "{ $role }" belum ada.
settings-theme-color-invalid = Warna "{ $role }" harus ditulis sebagai "#RRGGBB" atau "#RRGGBBAA".
settings-theme-unknown-color = Warna "{ $role }" tidak dikenali.
