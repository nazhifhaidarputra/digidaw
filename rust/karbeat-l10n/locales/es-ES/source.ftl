source-could-not-select-audio = No se ha podido seleccionar el audio
source-loading-audio = Cargando audio...
source-could-not-select-midi = No se ha podido seleccionar un archivo MIDI
source-importing-midi = Importando MIDI...
source-midi-imported-title = Archivo MIDI importado
source-midi-imported = { $tracks ->
    [one] Se ha añadido 1 pista de sampler
   *[other] Se han añadido { $tracks } pistas de sampler
} con { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}.
source-midi-imported-with-tempo = { $tracks ->
    [one] Se ha añadido 1 pista de sampler
   *[other] Se han añadido { $tracks } pistas de sampler
} con { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}. El archivo está a { $bpm } BPM; el tempo del proyecto no cambia.
source-rename = Cambiar nombre de { $plugin }
source-instrument-name = Nombre del instrumento
source-empty-shows = Si se deja vacío, se muestra { $plugin }
source-rename-pattern = Cambiar nombre del patrón
source-new-pattern-name = Nuevo nombre del patrón
source-delete-audio-source = ¿Eliminar la fuente de audio?
source-delete-pattern = ¿Eliminar el patrón?
source-error = Error: { $error }
source-preview = Previsualizar
source-stop = Detener
source-trim-start-s = Recorte inicial (s)
source-trim-end-s = Recorte final (s)
source-reset-trim = Restablecer recorte
source-attack = Ataque { $time }
source-decay = Caída { $time }
source-sustain = Sostenido { $sustain } %
source-release = Liberación { $time }
source-loop-crossfade = Fundido cruzado del bucle { $time }
source-points = Puntos { $count }
source-audio-edit = Edición de audio
source-pitch = Tono
source-fine = Fino
source-keep-the-voice-character-when = Conservar el carácter de la voz al cambiar el tono
source-tempo = Tempo
source-detect-tempo = Detectar tempo
source-tempo-range-hint = Elige el rango de BPM que quieres buscar.
source-set-tempo = Fijar tempo
source-set-tempo-hint = Escribe el tempo al que se grabó el audio. Sustituye el tempo y los pulsos detectados.
source-tempo-invalid = Introduce un tempo de 20 a 400 BPM
source-replace-audio = Reemplazar audio
source-fit-to-tempo = Ajustar al tempo
source-beat-by-beat = Tiempo a tiempo
source-put-in-timeline = Colocar en la línea de tiempo
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Duración
source-duration-value = { $seconds } s
source-path = Ruta
source-trim-start = Recortar inicio
source-trim-end = Recortar final
source-plays-seconds = Reproduce { $seconds } s
source-mode-resampled = Remuestreado
source-mode-stretch = Estirado
source-mode-default-hint = Suena a su propia velocidad
source-mode-resampled-hint = Sigue el tempo y el tono cambia con él
source-mode-stretch-hint = Sigue el tempo y mantiene el tono
source-normalize = Normalizar
source-invert = Invertir fase
source-reverse = Invertir
source-realtime = Tiempo real
source-realtime-on-hint = El tono y el tempo se procesan con un estirador en tiempo real; desactívalo para renderizarlos sin conexión con calidad máxima
source-realtime-off-hint = El tono y el tempo se renderizan sin conexión; actívalo para estirarlos durante la reproducción
source-formants = Formantes
source-tempo-detected = { $bpm } BPM · { $steady } % estable
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo desconocido
source-rendering = Renderizando…
source-fitted-beats = Ajustado tiempo a tiempo
source-fitted-tempo = Ajustado al tempo del proyecto
source-follows-tempo-live = Sigue el tempo del proyecto en tiempo real
source-warp-needs-tempo = Detecta primero el tempo
source-warp-needs-offline = El ajuste tiempo a tiempo requiere estiramiento sin conexión
source-warp-hint = Estirar tiempo a tiempo para que cada tiempo caiga en la cuadrícula
source-delete-clip-count = { $count ->
    [0] Ningún clip de la línea de tiempo lo usa.
    [one] Se quitará de la línea de tiempo 1 clip que lo reproduce.
   *[other] Se quitarán de la línea de tiempo { $count } clips que lo reproducen.
}
source-delete-removed = «{ $name }» se quitará del proyecto. { $clips }
source-delete-audio-kept = El archivo de audio del disco no se elimina y puedes deshacer esta acción.
source-delete-undo = Puedes deshacer esta acción.
source-instruments-generators = Instrumentos / Generadores
source-instruments = Instrumentos
source-no-instruments = No hay instrumentos.
source-audio-clips = Clips de audio
source-no-audio-files = No hay archivos de audio.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Error al cargar las fuentes de audio: { $error }
source-patterns = Patrones
source-no-patterns = No hay patrones.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Elegir un archivo de audio
source-choose-midi = Elegir un archivo MIDI
