## Startup

app-settings-reset-title = Ajustes restablecidos
app-settings-reset-message = No se han podido leer los ajustes de { $file } ({ $reason }), así que hemos vuelto a los predeterminados. El archivo anterior sigue guardado como { $backup }.

## Crash recovery

app-crash-recovery-unavailable = La recuperación tras un cierre inesperado no está disponible
app-crash-discard-failed = No se ha podido descartar el proyecto recuperado
app-crash-report-export-failed = No se ha podido exportar el informe
app-crash-report-saved = Informe guardado
app-crash-report-exported = Informe de error exportado a { $path }
app-crash-report-exported-with-log = Informe de error exportado a { $path }, con su registro en { $log }
app-crash-reports-delete-failed = No se han podido eliminar los informes de error

## Timeline

app-timeline-loop-set-failed = No se ha podido establecer la región de bucle
app-timeline-loop-clear-failed = No se ha podido borrar la región de bucle
app-timeline-punch-set-failed = No se ha podido establecer la región de punch
app-timeline-punch-clear-failed = No se ha podido borrar la región de punch
app-timeline-rift-failed = No se ha podido abrir Time Rift
app-timeline-cue-add-failed = No se ha podido añadir el marcador
app-timeline-cue-remove-failed = No se ha podido quitar el marcador
app-timeline-cue-edit-failed = No se ha podido editar el marcador
app-timeline-bounce-failed = No se ha podido renderizar la región de bucle
app-timeline-bounced-title = Bucle renderizado
app-timeline-bounced-message = Ya tienes la región de bucle en la lista de fuentes.

## Background work

app-job-cancelled = Se ha cancelado la tarea en segundo plano { $id }.
app-job-failed = Ha fallado una tarea en segundo plano
app-blocking-timeout-title = Está tardando más de lo previsto
app-blocking-timeout-message = «{ $task }» no ha terminado en { $seconds } s y sigue en segundo plano. Mientras tanto, puedes seguir trabajando.
app-blocking-cancelled = «{ $task }» se ha cancelado antes de empezar.
app-blocking-failed = Algo ha salido mal

## Recording

app-recording-arm-failed = No se ha podido armar la pista
app-recording-input-on-title = Entrada de audio activada
app-recording-input-on-message = La entrada de audio estaba desactivada, así que la hemos activado. Puedes cambiar de dispositivo en Ajustes.
app-recording-nothing-title = No hay ninguna pista que grabar
app-recording-nothing-message = Selecciona primero una pista de audio o MIDI.
app-recording-past-punch-message = La reproducción ha empezado después del punch out. Lleva el cabezal a un punto anterior o desactiva el punch in/out.
app-punch-no-region-title = Aún no hay región de punch
app-punch-no-region-message = Haz clic derecho en la regla de la línea de tiempo para colocar el punch in y el punch out.
app-recording-save-failed = No se ha podido guardar la grabación
app-recordings-save-failed = No se han podido guardar las grabaciones

## Project

app-project-recover-failed = No se ha podido recuperar el proyecto
app-project-audio-load-failed = No se ha podido cargar el audio
app-project-source-delete-failed = No se ha podido eliminar la fuente de audio
app-project-source-replace-failed = No se ha podido reemplazar la fuente de audio
app-project-pattern-delete-failed = No se ha podido eliminar el patrón
app-project-midi-import-failed = No se ha podido importar el archivo MIDI
app-project-info-update-failed = No se ha podido actualizar la información del proyecto
app-project-undo-failed = No se ha podido deshacer
app-project-redo-failed = No se ha podido rehacer
app-project-refresh-failed = { $action }: no se ha podido actualizar el proyecto
app-project-instrument-rename-failed = No se ha podido cambiar el nombre del instrumento
app-project-trim-failed = No se ha podido recortar el audio
app-project-envelope-edit-failed = No se ha podido editar la envolvente de la forma de onda
app-project-saved-title = Proyecto guardado
app-project-saved-message = Proyecto guardado en { $path }

## Automation targets

app-automation-missing-effect = Efecto no encontrado
app-automation-missing-instrument = Instrumento no encontrado
app-automation-track = Pista
app-automation-bus = Bus
app-automation-master = Máster
app-automation-transport = Transporte
app-automation-other-group = Otros

## Tracks

app-tracks-input-change-failed = No se ha podido cambiar la entrada de la pista
app-tracks-samples-audio-only = Los samples solo se pueden soltar en pistas de audio
app-tracks-move-type-mismatch = No se { $count ->
    [one] puede mover un clip
   *[other] pueden mover clips
} de { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] automatización
} a una pista de { $target ->
    [audio] audio
    [midi] MIDI
   *[automation] automatización
}

## Mixer channel templates

app-mixer-template-save-failed = No se ha podido guardar la plantilla de canal
app-mixer-template-saved = Plantilla de canal guardada en { $path }
app-mixer-template-load-failed = No se ha podido cargar la plantilla de canal
app-mixer-template-loaded = Plantilla de canal cargada
app-mixer-template-skipped = Algunos plugins no están disponibles y se han omitido: { $plugins }
app-track-clone-failed = No se ha podido duplicar la pista
app-track-cloned = Pista duplicada
app-track-clone-skipped = Algunos plugins no están disponibles y se han omitido: { $plugins }

## Menu bar

app-menu-project = Proyecto
app-menu-new-project = Nuevo proyecto
app-menu-open-project = Abrir proyecto
app-menu-open-recent = Abrir reciente
app-menu-save-project = Guardar proyecto
app-menu-save-as = Guardar como...
app-menu-import = Importar…
app-menu-import-audio = Importar audio
app-menu-import-midi = Importar MIDI
app-menu-export-project = Exportar proyecto
app-menu-settings = Ajustes
app-menu-quit = Salir de { -app-name }
app-menu-edit = Edición
app-menu-undo = Deshacer
app-menu-redo = Rehacer
app-menu-view = Ver
app-menu-zoom-in = Acercar
app-menu-zoom-out = Alejar

## Updates

app-update-available = Nueva actualización { $version }
app-update-downloading = Descargando actualización… { $percent } %
app-update-installing = Instalando actualización…
app-update-ready = Reiniciar para actualizar
app-update-notification-title = Actualización disponible
app-update-notification-message = Ya está aquí { -app-name } { $version }. Haz clic en «Nueva actualización», arriba, para instalarla.
app-update-dialog-title = ¿Actualizar a { $version }?
app-update-dialog-message = Ya está disponible { -app-name } { $version }; ahora usas la { $current }. Cuando la actualización se descargue e instale, { -app-name } se reiniciará.
app-update-dialog-install = Descargar e instalar
app-update-dialog-later = Más tarde
app-update-dialog-release-page = Página de la versión
app-update-dialog-installing = Instalando la actualización. Puede que el sistema te pida la contraseña.
app-update-dialog-ready = { -app-name } { $version } está listo. Reinicia para completar la actualización.
app-update-dialog-restart = Reiniciar ahora
app-update-dialog-failed = No se ha podido actualizar: { $reason }
app-update-dialog-unsupported = Este { -app-name } se instaló con «{ $package }» y no puede actualizarse solo. Actualízalo igual que lo instalaste o descarga { $version } desde la página de la versión.
app-update-error-status = El servidor de actualizaciones ha respondido con el estado { $status }.
app-update-error-response = No se ha podido leer la respuesta del servidor de actualizaciones.
app-update-error-no-package = Esta versión no tiene paquete «{ $package }».
app-update-error-no-checksum = Esta versión no incluye la suma de comprobación de { $file }.
app-update-error-checksum = La suma de comprobación no coincide: el archivo descargado está dañado.
app-update-error-download-size = La descarga se ha cortado antes de terminar.
app-update-error-install = El instalador se ha detenido con el código { $code }.
app-update-error-cancelled = Has cancelado la descarga.
app-update-error-not-ready = La actualización aún no está instalada.
app-update-error-restart = No se ha podido iniciar la nueva versión: { $reason }
app-tracks-group-edit-failed = No se ha podido cambiar el grupo de pistas
app-tracks-clone-other-lanes-title = Estos clips solo van en sus pistas
app-tracks-clone-other-lanes = Has copiado estos clips de varias pistas, así que solo se pueden pegar en esas mismas pistas. Haz clic en una de ellas y vuelve a pegar.
