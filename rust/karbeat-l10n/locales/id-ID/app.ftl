## Startup

app-settings-reset-title = Pengaturan kembali ke awal
app-settings-reset-message = Pengaturan di { $file } tidak bisa dibaca ({ $reason }), jadi kami memakai nilai bawaan. File lamanya masih tersimpan sebagai { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Pemulihan setelah crash tidak tersedia
app-crash-discard-failed = Gagal membuang proyek yang dipulihkan
app-crash-report-export-failed = Gagal mengekspor laporan
app-crash-report-saved = Laporan tersimpan
app-crash-report-exported = Laporan crash tersimpan di { $path }
app-crash-report-exported-with-log = Laporan crash tersimpan di { $path }, dan log-nya di { $log }
app-crash-reports-delete-failed = Gagal menghapus laporan crash

## Timeline

app-timeline-loop-set-failed = Gagal mengatur area loop
app-timeline-loop-clear-failed = Gagal menghapus area loop
app-timeline-punch-set-failed = Gagal mengatur area punch
app-timeline-punch-clear-failed = Gagal menghapus area punch
app-timeline-rift-failed = Gagal membuka Time Rift
app-timeline-cue-add-failed = Gagal menambah penanda cue
app-timeline-cue-remove-failed = Gagal menghapus penanda cue
app-timeline-cue-edit-failed = Gagal mengedit penanda cue
app-timeline-bounce-failed = Gagal me-render area loop
app-timeline-bounced-title = Sudah di-render ke sumber baru
app-timeline-bounced-message = Hasil render area loop ada di daftar sumber.

## Background work

app-job-cancelled = Tugas latar belakang { $id } dibatalkan.
app-job-failed = Ada tugas latar belakang yang gagal
app-blocking-timeout-title = Prosesnya agak lama
app-blocking-timeout-message = “{ $task }” belum selesai setelah { $seconds } detik. Prosesnya tetap berjalan di latar belakang, jadi Anda bisa lanjut bekerja.
app-blocking-cancelled = “{ $task }” dibatalkan sebelum sempat dimulai.
app-blocking-failed = Terjadi kesalahan

## Recording

app-recording-arm-failed = Gagal menyiapkan trek untuk rekaman
app-recording-input-on-title = Input audio aktif
app-recording-input-on-message = Input audio tadi mati, jadi kami nyalakan. Perangkatnya bisa diganti di Pengaturan.
app-recording-nothing-title = Belum ada yang bisa direkam
app-recording-nothing-message = Pilih dulu trek audio atau MIDI yang mau direkam.
app-recording-past-punch-message = Pemutaran dimulai setelah titik punch out. Mundurkan playhead ke sebelum titik itu, atau matikan punch in/out.
app-punch-no-region-title = Area punch belum ada
app-punch-no-region-message = Klik kanan penggaris timeline untuk menentukan titik punch in dan punch out.
app-recording-save-failed = Gagal menyimpan rekaman
app-recordings-save-failed = Gagal menyimpan hasil rekaman

## Project

app-project-recover-failed = Gagal memulihkan proyek
app-project-audio-load-failed = Gagal memuat audio
app-project-source-delete-failed = Gagal menghapus sumber audio
app-project-source-replace-failed = Gagal mengganti sumber audio
app-project-pattern-delete-failed = Gagal menghapus pattern
app-project-midi-import-failed = Gagal mengimpor file MIDI
app-project-info-update-failed = Gagal memperbarui informasi proyek
app-project-undo-failed = Gagal mengurungkan
app-project-redo-failed = Gagal mengulangi
app-project-refresh-failed = { $action }: proyek gagal dimuat ulang
app-project-instrument-rename-failed = Gagal mengganti nama instrumen
app-project-trim-failed = Gagal memangkas audio
app-project-envelope-edit-failed = Gagal mengedit envelope waveform
app-project-saved-title = Proyek tersimpan
app-project-saved-message = Proyek Anda tersimpan di { $path }

## Automation targets

app-automation-missing-effect = Efek tidak ditemukan
app-automation-missing-instrument = Instrumen tidak ditemukan
app-automation-track = Trek
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Lainnya

## Tracks

app-tracks-input-change-failed = Gagal mengubah input trek
app-tracks-samples-audio-only = Sampel audio hanya bisa ditaruh di trek audio
app-tracks-move-type-mismatch = Klip { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] otomasi
} tidak bisa dipindahkan ke trek { $target ->
    [audio] audio
    [midi] MIDI
   *[automation] otomasi
}

## Mixer channel templates

app-mixer-template-save-failed = Gagal menyimpan template channel
app-mixer-template-saved = Template channel disimpan ke { $path }
app-mixer-template-load-failed = Gagal memuat template channel
app-mixer-template-loaded = Template channel dimuat
app-mixer-template-skipped = Beberapa plugin tidak tersedia, jadi dilewati: { $plugins }
app-track-clone-failed = Gagal menduplikasi trek
app-track-cloned = Trek diduplikasi
app-track-clone-skipped = Beberapa plugin tidak tersedia, jadi dilewati: { $plugins }

## Menu bar

app-menu-project = Proyek
app-menu-new-project = Proyek baru
app-menu-open-project = Buka proyek
app-menu-open-recent = Buka yang terbaru
app-menu-save-project = Simpan Proyek
app-menu-save-as = Simpan Sebagai...
app-menu-import = Impor…
app-menu-import-audio = Impor Audio
app-menu-import-midi = Impor MIDI
app-menu-export-project = Ekspor Proyek
app-menu-settings = Pengaturan
app-menu-quit = Keluar dari { -app-name }
app-menu-edit = Edit
app-menu-undo = Urungkan
app-menu-redo = Ulangi
app-menu-view = Tampilan
app-menu-zoom-in = Perbesar
app-menu-zoom-out = Perkecil

## Updates

app-update-available = Pembaruan { $version }
app-update-downloading = Mengunduh pembaruan… { $percent }%
app-update-installing = Memasang pembaruan…
app-update-ready = Buka ulang untuk memperbarui
app-update-notification-title = Pembaruan tersedia
app-update-notification-message = { -app-name } { $version } sudah tersedia. Klik "Pembaruan" di bagian atas untuk memasangnya.
app-update-dialog-title = Perbarui ke { $version }?
app-update-dialog-message = { -app-name } { $version } sudah tersedia, sedangkan versi Anda sekarang { $current }. Pembaruan akan diunduh dan dipasang, lalu { -app-name } dibuka ulang.
app-update-dialog-install = Unduh dan pasang
app-update-dialog-later = Nanti
app-update-dialog-release-page = Halaman rilis
app-update-dialog-installing = Sedang memasang pembaruan. Sistem mungkin akan meminta kata sandi Anda.
app-update-dialog-ready = { -app-name } { $version } sudah siap. Buka ulang aplikasinya untuk menyelesaikan pembaruan.
app-update-dialog-restart = Buka ulang sekarang
app-update-dialog-failed = Pembaruan gagal: { $reason }
app-update-dialog-unsupported = { -app-name } ini dipasang lewat "{ $package }", jadi tidak bisa memperbarui sendiri. Perbarui dengan cara yang sama seperti saat memasangnya, atau unduh { $version } dari halaman rilis.
app-update-error-status = Server pembaruan membalas dengan status { $status }.
app-update-error-response = Balasan dari server pembaruan tidak bisa dibaca.
app-update-error-no-package = Rilis ini tidak punya paket "{ $package }".
app-update-error-no-checksum = Rilis ini tidak punya checksum untuk { $file }.
app-update-error-checksum = File yang diunduh rusak karena checksum-nya tidak cocok.
app-update-error-download-size = Unduhan terhenti sebelum filenya lengkap.
app-update-error-install = Penginstal berhenti dengan kode { $code }.
app-update-error-cancelled = Unduhan dibatalkan.
app-update-error-not-ready = Pembaruan belum terpasang.
app-update-error-restart = Gagal membuka versi baru: { $reason }
app-tracks-group-edit-failed = Gagal mengubah grup trek
app-tracks-clone-other-lanes-title = Klip tetap di treknya masing-masing
app-tracks-clone-other-lanes = Klip ini disalin dari beberapa trek, jadi hanya bisa ditempel ke trek-trek yang sama. Klik salah satu treknya, lalu tempel lagi.
