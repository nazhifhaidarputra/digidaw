## Export ranges

workspace-export-range-whole-song = Canción completa
workspace-export-range-loop = Región de bucle

## Crash recovery

workspace-recovery-unclean-title = { -app-name } no se cerró correctamente
workspace-recovery-forced-title = Se forzó el cierre de { -app-name }
workspace-recovery-reports-title = Informes de error
workspace-recovery-reports-help = Los informes de error no salen de este equipo. Si quieres avisarnos de un error, exporta uno y adjúntalo.
workspace-recovery-nothing = No queda nada más que recuperar.
workspace-recovery-delete-reports = Eliminar informes
workspace-recovery-auto-saved = Tu trabajo sin guardar sigue aquí
workspace-recovery-saved-from = «{ $name }», { $time }
workspace-recovery-discard = Descartar
workspace-recovery-recover = Recuperar
workspace-recovery-export-report = Exportar informe
workspace-recovery-export-dialog = Exportar informe de error

## Recent projects

workspace-recent-read-failed = No se han podido leer los proyectos recientes
workspace-recent-empty = No hay proyectos recientes
workspace-recent-clear = Vaciar la lista
workspace-recent-clear-failed = No se ha podido vaciar la lista
workspace-recent-missing-title = Proyecto no encontrado
workspace-recent-missing-message = «{ $name }» ya no existe. ¿Quieres quitarlo de los recientes?
workspace-recent-remove-failed = No se ha podido quitar el proyecto de la lista

## Unsaved changes

workspace-unsaved-title = Cambios sin guardar
workspace-unsaved-message = ¿Quieres guardar los cambios de «{ $name }» antes de cerrar? Si no, se perderán.
workspace-unsaved-discard = No guardar

## Export panel

workspace-export-title = Exportar proyecto
workspace-export-choose-directory = Elige primero en qué carpeta exportar.
workspace-export-failed = No se ha podido exportar
workspace-export-file-name = Nombre de archivo
workspace-export-location = Ubicación de exportación
workspace-export-select-directory = Seleccionar carpeta...
workspace-export-format = Formato
workspace-export-sample-rate = Frecuencia de muestreo
workspace-export-bit-depth = Profundidad de bits / Tasa de bits
workspace-export-tail = Sonido tras el final
workspace-export-tail-cut = Cortar
workspace-export-tail-leave = Dejar que se apague
workspace-export-tail-wrap = Pasar al principio
workspace-export-range = Rango
workspace-export-range-help = La exportación empieza a mitad de la canción, así que no se oyen las notas que empezaron antes del bucle.
workspace-export-range-help-midi = La exportación empieza donde empieza el bucle. Las notas que se salen de él se cortan en el borde.
workspace-export-midi-help = Guarda las notas, el pedal, el pitch bend, los CC y el tempo de las pistas MIDI, pero no las pistas de audio.
workspace-export-open-folder = Abrir la carpeta tras exportar
workspace-export-rendering = Renderizando: { $percent } %
workspace-export-cancel = Cancelar exportación
workspace-export-start = Exportar audio

## Files

workspace-file-type-project = Proyecto de Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Proyecto de Karbeat (.karbeat)
workspace-file-type-channel-template = Plantilla de canal (.effch)
workspace-file-type-audio = Audio { $format } (.{ $extension })
workspace-file-export = Exportar
workspace-file-open-project = Abrir proyecto
workspace-file-save-project = Guardar proyecto
workspace-file-save-template = Guardar plantilla de canal
workspace-file-open-template = Cargar plantilla de canal
workspace-saving-project = Guardando el proyecto...
workspace-loading-project = Cargando el proyecto...
workspace-creating-project = Creando el proyecto...
workspace-untitled = Sin título
workspace-sample-folder-dialog = Añadir carpeta de samples
workspace-mixer-telemetry-unavailable = Los niveles del mezclador no están disponibles
workspace-master-scope-unavailable = El visor de la salida máster no está disponible
workspace-master-scope-waveform = Forma de onda de la salida máster. Haz clic para ver el espectro.
workspace-master-scope-spectrum = Espectro de la salida máster. Haz clic para ver la forma de onda.
workspace-loudness-unavailable = El medidor de loudness no está disponible
workspace-loudness-tooltip = Loudness y pico de la mezcla final. M: los últimos 400 ms, S: los últimos 3 segundos, I: desde el último reinicio. Haz clic para poner a cero I y el pico.
workspace-loudness-peak = Pico

## Control panel

workspace-view-tracks = Pistas
workspace-view-piano-roll = Piano roll
workspace-view-mixer = Mezclador
workspace-view-source = Fuentes
workspace-transport-play = Reproducir
workspace-transport-pause = Pausa
workspace-transport-stop = Detener
workspace-transport-loop = Bucle
workspace-snap-to-grid = Ajustar a la cuadrícula
workspace-follow-playhead = Seguir el cabezal
workspace-metronome = Metrónomo
workspace-count-in = { $bars ->
    [0] Cuenta previa a la grabación: desactivada
    [one] Cuenta previa a la grabación: { $bars } compás
   *[other] Cuenta previa a la grabación: { $bars } compases
}
workspace-punch = Punch in/out: graba solo dentro de la región de punch
workspace-midi-keyboard = Teclado MIDI
workspace-tool-pan-select = Mano/Seleccionar
workspace-tool-slice = Cortar
workspace-tool-cut = Cortar
workspace-tool-draw = Dibujar
workspace-tool-move = Mover
workspace-tool-delete = Borrar
workspace-tool-range-select = Seleccionar rango
workspace-tool-select = Seleccionar
workspace-tool-resize = Redimensionar
workspace-tool-time-rift = Time Rift
workspace-readout-signature = SIG
workspace-readout-bar = COMP
workspace-readout-beat = TPO
workspace-readout-time = TIEMPO
workspace-readout-count-in = CUENTA
workspace-dock-switch-view = Cambiar de vista
workspace-dock-pick-tool = Elegir herramienta
workspace-dock-more = Más controles

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Ahora el tempo sigue su automatización. Aquí cambias el tempo del proyecto, que se usa cuando la automatización está desactivada.
