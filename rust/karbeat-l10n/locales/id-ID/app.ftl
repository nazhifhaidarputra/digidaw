## Startup

app-settings-reset-title = Pengaturan diatur ulang
app-settings-reset-message = Pengaturan di { $file } tidak dapat dibaca ({ $reason }). Nilai bawaan dipakai; file lama disimpan sebagai { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Pemulihan crash tidak tersedia
app-crash-discard-failed = Tidak dapat membuang proyek yang dipulihkan
app-crash-report-export-failed = Tidak dapat mengekspor laporan
app-crash-report-saved = Laporan disimpan
app-crash-report-exported = Laporan crash diekspor ke { $path }
app-crash-report-exported-with-log = Laporan crash diekspor ke { $path }, beserta log-nya di { $log }
app-crash-reports-delete-failed = Tidak dapat menghapus laporan crash

## Timeline

app-timeline-loop-set-failed = Tidak dapat mengatur wilayah loop
app-timeline-loop-clear-failed = Tidak dapat menghapus wilayah loop
app-timeline-punch-set-failed = Tidak dapat mengatur wilayah punch
app-timeline-punch-clear-failed = Tidak dapat menghapus wilayah punch
app-timeline-rift-failed = Tidak dapat membuka celah waktu
app-timeline-cue-add-failed = Tidak dapat menambah penanda cue
app-timeline-cue-remove-failed = Tidak dapat menghapus penanda cue
app-timeline-cue-edit-failed = Tidak dapat menyunting penanda cue
app-timeline-bounce-failed = Tidak dapat me-render wilayah loop
app-timeline-bounced-title = Di-render ke sumber baru
app-timeline-bounced-message = Wilayah loop sekarang ada di daftar sumber.

## Background work

app-job-cancelled = Tugas latar belakang { $id } dibatalkan.
app-job-failed = Tugas latar belakang gagal
app-blocking-timeout-title = Operasi melewati batas waktu
app-blocking-timeout-message = “{ $task }” tidak selesai dalam { $seconds } detik dan dilepas; tugas ini tetap berjalan di latar belakang.
app-blocking-cancelled = “{ $task }” dibatalkan sebelum dimulai.
app-blocking-failed = Operasi gagal

## Recording

app-recording-arm-failed = Tidak dapat menyiapkan trek untuk merekam
app-recording-input-on-title = Masukan audio menyala
app-recording-input-on-message = Masukan audio tadinya mati, jadi dinyalakan. Ubah perangkat masukan di Pengaturan.
app-recording-nothing-title = Tidak ada yang direkam
app-recording-nothing-message = Pilih trek audio atau MIDI untuk merekam.
app-recording-past-punch-message = Pemutaran dimulai setelah punch out. Pindahkan playhead ke sebelumnya, atau matikan punch in/out.
app-punch-no-region-title = Tidak ada wilayah punch
app-punch-no-region-message = Klik kanan penggaris linimasa untuk mengatur tempat rekaman mulai dan berhenti.
app-recording-save-failed = Tidak dapat menyimpan rekaman
app-recordings-save-failed = Tidak dapat menyimpan rekaman-rekaman

## Project

app-project-recover-failed = Tidak dapat memulihkan proyek
app-project-audio-load-failed = Tidak dapat memuat audio
app-project-source-delete-failed = Tidak dapat menghapus sumber audio
app-project-source-replace-failed = Tidak dapat mengganti sumber audio
app-project-pattern-delete-failed = Tidak dapat menghapus pola
app-project-midi-import-failed = Tidak dapat mengimpor file MIDI
app-project-info-update-failed = Tidak dapat memperbarui informasi proyek
app-project-undo-failed = Tidak dapat mengurungkan
app-project-redo-failed = Tidak dapat mengulangi
app-project-refresh-failed = { $action }: gagal menyegarkan proyek
app-project-instrument-rename-failed = Tidak dapat mengganti nama instrumen
app-project-trim-failed = Tidak dapat memangkas audio
app-project-envelope-edit-failed = Tidak dapat menyunting envelope waveform
app-project-saved-title = Proyek disimpan
app-project-saved-message = Proyek berhasil disimpan ke { $path }

## Automation targets

app-automation-missing-effect = Efek hilang
app-automation-missing-instrument = Instrumen hilang
app-automation-track = Trek
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Lainnya

## Tracks

app-tracks-input-change-failed = Tidak dapat mengubah masukan trek
app-tracks-samples-audio-only = Sampel audio hanya bisa dijatuhkan ke trek audio
app-tracks-move-type-mismatch = Klip { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] otomasi
} tidak dapat dipindahkan ke trek { $target ->
    [audio] audio
    [midi] MIDI
   *[automation] otomasi
}

## Mixer channel templates

app-mixer-template-save-failed = Tidak dapat menyimpan templat kanal
app-mixer-template-saved = Templat kanal disimpan ke { $path }
app-mixer-template-load-failed = Tidak dapat memuat templat kanal
app-mixer-template-loaded = Templat kanal dimuat
app-mixer-template-skipped = Plugin yang tidak tersedia dilewati: { $plugins }
app-track-clone-failed = Tidak dapat mengkloning trek
app-track-cloned = Trek dikloning
app-track-clone-skipped = Plugin yang tidak tersedia dilewati: { $plugins }

## Menu bar

app-menu-project = Proyek
app-menu-new-project = Proyek baru
app-menu-open-project = Buka proyek
app-menu-open-recent = Buka terbaru
app-menu-save-project = Simpan Proyek
app-menu-save-as = Simpan Sebagai...
app-menu-import = Impor…
app-menu-import-audio = Impor Audio
app-menu-import-midi = Impor MIDI
app-menu-export-project = Ekspor Proyek
app-menu-settings = Pengaturan
app-menu-quit = Keluar dari { -app-name }
app-menu-edit = Sunting
app-menu-undo = Urungkan
app-menu-redo = Ulangi
app-menu-view = Tampilan
app-menu-zoom-in = Perbesar
app-menu-zoom-out = Perkecil

## Updates

app-update-available = Pembaruan Baru { $version }
app-update-downloading = Mengunduh pembaruan… { $percent }%
app-update-installing = Memasang pembaruan…
app-update-ready = Mulai ulang untuk memperbarui
app-update-notification-title = Pembaruan tersedia
app-update-notification-message = { -app-name } { $version } sudah tersedia. Klik "Pembaruan Baru" di bagian atas untuk memasangnya.
app-update-dialog-title = Perbarui ke { $version }?
app-update-dialog-message = { -app-name } { $version } sudah tersedia; salinan ini versi { $current }. Pembaruan akan diunduh dan dipasang, lalu { -app-name } dimulai ulang.
app-update-dialog-install = Unduh dan pasang
app-update-dialog-later = Nanti
app-update-dialog-release-page = Halaman rilis
app-update-dialog-installing = Memasang pembaruan. Sistem mungkin meminta kata sandi Anda.
app-update-dialog-ready = { -app-name } { $version } sudah siap. Mulai ulang sekarang untuk menyelesaikan pembaruan.
app-update-dialog-restart = Mulai ulang sekarang
app-update-dialog-failed = Pembaruan gagal: { $reason }
app-update-dialog-unsupported = Salinan { -app-name } ini dipasang sebagai "{ $package }" dan tidak dapat memperbarui dirinya sendiri. Perbarui dengan cara yang sama seperti saat memasangnya, atau unduh { $version } dari halaman rilis.
app-update-error-status = Server pembaruan menjawab dengan status { $status }.
app-update-error-response = Server pembaruan mengirim respons yang tidak dapat dibaca.
app-update-error-no-package = Rilis ini tidak memiliki paket "{ $package }".
app-update-error-no-checksum = Rilis ini tidak memiliki checksum untuk { $file }.
app-update-error-checksum = Berkas yang diunduh rusak: checksum-nya tidak cocok.
app-update-error-download-size = Unduhan berhenti sebelum seluruh berkas diterima.
app-update-error-install = Pemasang berhenti dengan kode keluar { $code }.
app-update-error-cancelled = Unduhan dibatalkan.
app-update-error-not-ready = Pembaruan belum dipasang.
app-update-error-restart = Tidak dapat memulai versi baru: { $reason }
app-tracks-group-edit-failed = Tidak dapat mengubah grup trek
app-tracks-clone-other-lanes-title = Klip tetap di treknya sendiri
app-tracks-clone-other-lanes = Klip ini disalin dari beberapa trek, jadi hanya dapat ditempel ke trek yang sama. Klik salah satunya lalu tempel lagi.
