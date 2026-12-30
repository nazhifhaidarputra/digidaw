## Language

settings-language-title = Idioma
settings-language-field = Idioma de la aplicación
settings-language-system = Predeterminado del sistema ({ $language })
settings-language-help = Cambia el idioma de los menús, los diálogos y los mensajes. Los parámetros de los plugins conservan su nombre.
settings-language-change-title = ¿Cambiar el idioma?
settings-language-change-warning = Vas a cambiar el idioma de la aplicación. Fíjate bien en dónde está este menú, no vaya a ser que acabes «lost in translation». ¿Seguro que quieres cambiar el idioma?
settings-language-change-confirm = Cambiar idioma
settings-language-change-failed = No se ha podido cambiar el idioma
settings-language-load-failed = No se han podido cargar los ajustes de idioma

## Settings screen

settings-title = Ajustes
settings-close = Cerrar ajustes
settings-page-placeholder = Esta página aún no está disponible.
settings-menu-general = General
settings-menu-general-description = Historial de deshacer, guardado automático, carpetas y otros ajustes básicos.
settings-menu-host-devices = Host y dispositivos
settings-menu-host-devices-description = Elige el host de audio, los dispositivos para escuchar y grabar, y los controladores MIDI.
settings-menu-project = Proyecto
settings-menu-project-description = Edita la información que se guarda con este proyecto.
settings-menu-appearance = Apariencia
settings-menu-appearance-description = Cambia el tema, los colores, el fondo y la fuente.
settings-menu-audio = Audio
settings-menu-audio-description = Ajusta la frecuencia de muestreo DSP, el tamaño de bloque y el sonido del metrónomo.
settings-menu-key-bindings = Atajos de teclado
settings-menu-key-bindings-description = Consulta y cambia los atajos de teclado.
settings-menu-plugins = Plugins
settings-menu-plugins-description = Busca plugins de terceros y elige en qué carpetas buscarlos.
settings-menu-logs = Registros
settings-menu-logs-description = Consulta los registros recientes y elige qué se registra.
settings-menu-info = Información
settings-menu-info-description = Consulta la versión, borra la caché o informa de un error.

## General

settings-general-history-limit = Límite del historial de deshacer
settings-general-history-entries = { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
settings-general-history-help = Con un límite más bajo se usa menos memoria. Si lo reduces, los pasos más antiguos desaparecen al momento. Con Desactivado se vacía todo el historial, también el de rehacer.
settings-general-auto-save = Guardado automático
settings-general-auto-save-enable = Activar el guardado automático
settings-general-auto-save-interval = Guardar automáticamente cada
settings-general-auto-save-help = Guarda una copia de los cambios que aún no has guardado, sin tocar nunca el archivo del proyecto. Si { -app-name } se cierra de golpe, podrás recuperarla la próxima vez que lo abras.
settings-general-interval-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
settings-general-folders = Carpetas
settings-general-project-folder = Carpeta de proyectos predeterminada
settings-general-project-folder-unset = Sin definir. Al abrir y guardar, el sistema decide en qué carpeta empezar.
settings-general-project-folder-choose = Elegir la carpeta de proyectos predeterminada
settings-general-export-folder = Carpeta de exportación predeterminada
settings-general-export-folder-unset = Sin definir. Eliges una carpeta en cada exportación.
settings-general-export-folder-choose = Elegir la carpeta de exportación predeterminada
settings-general-folder-missing = Esta carpeta ya no existe, así que no se usa.
settings-general-recent-projects = Proyectos recientes
settings-general-recent-projects-show = Mostrar proyectos recientes
settings-general-recent-projects-help = Muestra los últimos proyectos en el menú Proyecto, en Abrir reciente. Si los ocultas, la lista no se pierde.
settings-general-load-failed = No se han podido cargar los ajustes
settings-general-history-apply-failed = No se ha podido aplicar el límite del historial
settings-general-history-update-failed = No se ha podido actualizar el límite del historial
settings-general-history-not-saved = El nuevo límite ya funciona, pero no se ha podido guardar
settings-general-auto-save-load-failed = No se han podido cargar los ajustes de guardado automático
settings-general-auto-save-apply-failed = No se han podido aplicar los ajustes de guardado automático
settings-general-auto-save-update-failed = No se ha podido actualizar el guardado automático
settings-general-auto-save-not-saved = El guardado automático ha cambiado, pero el ajuste no se ha podido guardar
settings-general-folder-choose-failed = No se ha podido elegir una carpeta
settings-general-folder-save-failed = No se ha podido guardar la carpeta
settings-general-recent-projects-save-failed = No se ha podido guardar el ajuste de proyectos recientes

## Audio

settings-audio-description = Estos ajustes son para el procesamiento de audio de la aplicación. El flujo del dispositivo de abajo es solo informativo y no pasa nada si sus valores son distintos.
settings-audio-sample-rate = Frecuencia de muestreo DSP
settings-audio-hertz = { $value } Hz
settings-audio-block-size = Tamaño de bloque DSP
settings-audio-frames = { $count ->
    [one] { $count } muestra
   *[other] { $count } muestras
}
settings-audio-block-latency = Un bloque DSP dura unos { $milliseconds } ms. Con bloques más pequeños hay menos latencia, pero la CPU trabaja más.
settings-audio-applying = Aplicando…
settings-audio-revert = Revertir
settings-audio-metronome = Sonido del metrónomo
settings-audio-metronome-default = Clic predeterminado
settings-audio-metronome-choose = Elegir sonido
settings-audio-metronome-use-default = Usar el predeterminado
settings-audio-metronome-help = Tu sonido se oye una octava más alto en el primer tiempo y tal cual en los demás. Cada tiempo corta el sonido del anterior.
settings-audio-device-stream = Flujo del dispositivo (solo lectura)
settings-audio-device-stream-starting = Iniciando el flujo del dispositivo…
settings-audio-device-output = Salida: { $device }
settings-audio-device-sample-rate = Frecuencia de muestreo del dispositivo: { $value } Hz
settings-audio-device-buffer = Búfer del dispositivo: { $count } muestras
settings-audio-device-channels = Canales: { $count }
settings-audio-reset-title = Ajustes DSP restablecidos
settings-audio-reset-message = Los valores DSP guardados no son compatibles, así que hemos vuelto a los predeterminados.
settings-audio-initialize-failed = No se han podido inicializar los ajustes DSP
settings-audio-apply-failed = No se han podido aplicar los ajustes DSP
settings-audio-not-saved = Los ajustes DSP ya funcionan, pero no se han podido guardar

## Host & Devices

settings-host-description = Elige por dónde se oye el audio y con qué dispositivo se graba en las pistas de audio.
settings-host-audio-host = Host de audio
settings-host-system-default = Predeterminado del sistema
settings-host-output-device = Dispositivo de salida
settings-host-system-default-output = Salida predeterminada del sistema
settings-host-current-default = { $device } (predeterminado actual)
settings-host-audio-input = Entrada de audio
settings-host-input-enable = Activar la entrada de audio
settings-host-input-help = Permite grabar y monitorizar el dispositivo de entrada en las pistas de audio. Se activa sola cuando armas una pista.
settings-host-input-device = Dispositivo de entrada
settings-host-system-default-input = Entrada predeterminada del sistema
settings-host-input-retry = Volver a buscar entradas
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } canales
settings-host-retry = Volver a buscar dispositivos
settings-host-fallback-active = { $reason } De momento, el audio sale por la salida predeterminada del sistema.
settings-host-active-stream = Flujo del dispositivo activo
settings-host-active-stream-summary = { $rate } Hz · { $frames } muestras · { $channels } canales
settings-host-output-load-failed = No se han podido cargar los ajustes de salida
settings-host-input-load-failed = No se han podido cargar los ajustes de entrada
settings-host-discover-hosts-failed = No se han podido detectar los hosts de audio
settings-host-saved-host-unavailable = El host de audio que elegiste no está disponible.
settings-host-saved-output-unavailable = El dispositivo de salida que elegiste no está disponible.
settings-host-output-fallback-title = Ha cambiado la salida de audio
settings-host-output-fallback-message = { $reason } Usamos en su lugar la salida predeterminada del sistema.
settings-host-output-replaced-title = Reproduciendo en otro dispositivo
settings-host-output-replaced-message = La salida que elegiste no está disponible, así que el audio suena por { $device }.
settings-host-output-replaced-reason = Motivo: { $reason }
settings-host-output-replaced-retry = Reintentar con la salida elegida
settings-host-output-replaced-retry-failed = No se ha podido cambiar a la salida elegida
settings-host-input-enabled-not-saved = La entrada de audio está activada, pero el ajuste no se ha podido guardar
settings-host-input-fallback-title = Ha cambiado la entrada de audio
settings-host-input-fallback-message = El dispositivo de entrada que elegiste no está disponible, así que usamos la entrada predeterminada del sistema.
settings-host-input-change-failed = No se ha podido cambiar la entrada de audio
settings-host-input-not-saved = La entrada de audio ha cambiado, pero no se ha podido guardar
settings-host-midi = Controladores MIDI
settings-host-midi-help = Con los controladores activados tocas y grabas las pistas MIDI armadas. Si no hay ninguna, tocas la pista seleccionada.
settings-host-midi-none = No hay ningún controlador MIDI. Conecta uno y aparecerá aquí.
settings-host-midi-unavailable = No se ha podido conectar. Quizá lo esté usando otra aplicación.
settings-host-midi-load-failed = No se han podido cargar los ajustes de los controladores MIDI
settings-host-midi-change-failed = No se ha podido cambiar el controlador MIDI
settings-host-midi-not-saved = El controlador MIDI ha cambiado, pero no se ha podido guardar
settings-host-discover-outputs-failed = No se han podido detectar los dispositivos de salida
settings-host-output-change-failed = No se ha podido cambiar la salida de audio
settings-host-output-not-saved = La salida de audio ha cambiado, pero no se ha podido guardar

## Project

settings-project-image-open-failed = No se ha podido abrir la imagen
settings-project-cover-save-failed = No se ha podido guardar la portada
settings-project-updated = Información del proyecto actualizada
settings-project-title = Título
settings-project-title-required = Ponle un título al proyecto
settings-project-author = Autor
settings-project-author-help = Si hay varios artistas, sepáralos con ;
settings-project-genre = Género
settings-project-version = Versión del proyecto
settings-project-description = Descripción
settings-project-created-at = Creado el
settings-project-saving = Guardando…
settings-project-save = Guardar la información del proyecto
settings-project-cover = Portada
settings-project-cover-help = Imagen cuadrada que se incluye en el audio exportado
settings-project-cover-choose = Elegir imagen…
settings-project-cover-replace = Sustituir…
settings-project-changed-banner = El proyecto ha cambiado y aquí tienes cambios sin guardar.
settings-project-keep-edits = Conservar mis cambios
settings-project-reload = Recargar proyecto

## Appearance

settings-appearance-color-theme = Tema de color
settings-appearance-load-theme = Cargar tema JSON
settings-appearance-color-theme-help = Cada tema de color trae sus propios colores y su brillo. Elige Predeterminado para usar el modo del tema y el color de acento.
settings-appearance-theme-mode = Modo del tema
settings-appearance-mode-system = Sistema
settings-appearance-mode-light = Claro
settings-appearance-mode-dark = Oscuro
settings-appearance-accent = Color de acento
settings-appearance-background = Fondo del espacio de trabajo
settings-appearance-background-default = Fondo predeterminado
settings-appearance-background-choose = Elegir imagen
settings-appearance-background-crop = Recorte de la imagen
settings-appearance-background-crop-preview = Vista previa
settings-appearance-background-crop-help = Arrastra el marco para moverlo o una esquina para cambiar su tamaño. La vista previa tiene la misma forma que tu ventana.
settings-appearance-background-crop-reset = Mostrar toda la imagen
settings-appearance-background-fit = Tamaño de la imagen
settings-appearance-background-opacity = Opacidad del fondo: { $percent } %
settings-appearance-font = Fuente de la aplicación
settings-appearance-font-system = Fuente del sistema
settings-appearance-font-system-named = Fuente del sistema ({ $family })
settings-appearance-font-default = { $family } (predeterminada)
settings-appearance-font-file = Archivo de fuente: { $file }
settings-appearance-font-search = Buscar fuentes
settings-appearance-font-choose = Elegir TTF u OTF
settings-appearance-assets-help = { -app-name } usa tus archivos desde donde están. Si mueves o eliminas alguno, vuelve la apariencia predeterminada.
settings-appearance-theme = Tema
settings-appearance-theme-remove = Quitar tema
settings-appearance-theme-remove-title = ¿Quitar el tema de color?
settings-appearance-theme-remove-message = «{ $name }» desaparecerá del menú de temas.{ $active ->
    [yes] {" "}Lo estás usando ahora, así que { -app-name } volverá al tema Predeterminado.
   *[no] {""}
}

    El archivo { $file } no se elimina. Puedes volver a añadirlo con Cargar tema JSON.
settings-appearance-palette-purple = Morado
settings-appearance-palette-blue = Azul
settings-appearance-palette-teal = Verde azulado
settings-appearance-palette-orange = Naranja
settings-appearance-palette-red = Rojo
settings-appearance-palette-green = Verde
settings-appearance-palette-pink = Rosa
settings-appearance-palette-cyan = Cian
settings-appearance-palette-indigo = Índigo
settings-appearance-palette-amber = Ámbar
settings-appearance-palette-lime = Lima
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Grafito
settings-appearance-fit-cover = Rellenar
settings-appearance-fit-contain = Imagen completa
settings-appearance-fit-fill = Estirar
settings-appearance-load-failed = No se han podido cargar los ajustes de apariencia
settings-appearance-background-unavailable-title = No se encuentra la imagen de fondo
settings-appearance-background-unavailable-message = La imagen que elegiste no está disponible, así que usamos el fondo predeterminado.
settings-appearance-font-unavailable-title = No se encuentra la fuente
settings-appearance-font-unavailable-default-message = La fuente que elegiste no está disponible, así que usamos la predeterminada.
settings-appearance-theme-unavailable-title = No se puede usar el tema de color
settings-appearance-theme-unavailable-message = { $count ->
    [one] Falta un archivo de tema de color o ya no es válido. Lo hemos quitado del menú de temas.
   *[other] Faltan { $count } archivos de tema de color o ya no son válidos. Los hemos quitado del menú de temas.
}
settings-appearance-theme-apply-failed = No se ha podido aplicar el tema de color
settings-appearance-theme-choose-failed = No se ha podido elegir el tema de color
settings-appearance-theme-load-failed = No se ha podido cargar el tema de color
settings-appearance-theme-remove-failed = No se ha podido quitar el tema de color
settings-appearance-background-choose-failed = No se ha podido elegir la imagen de fondo
settings-appearance-font-choose-failed = No se ha podido elegir la fuente
settings-appearance-font-load-failed = No se ha podido cargar la fuente
settings-appearance-not-saved = La apariencia ha cambiado, pero no se ha podido guardar

## Key bindings

settings-keys-search = Buscar comandos
settings-keys-reset-all = Restablecer todo
settings-keys-no-match = No se ha encontrado ningún comando.
settings-keys-capture-hint = { $hint } Pulsa Esc para cancelar.
settings-keys-reset-all-title = ¿Restablecer todos los atajos?
settings-keys-reset-all-message = Todos los comandos volverán a su atajo predeterminado.
settings-keys-default = Predeterminado: { $chord }
settings-keys-reset = Restablecer { $command }
settings-keys-change = Cambiar
settings-keys-change-title = Cambiar { $command }
settings-keys-press = Pulsa el nuevo atajo

## Plugins

settings-plugins-description = { -app-name } recuerda los plugins que encuentra y solo busca otros cuando se lo pides. Comprueba cada uno en un proceso aparte, así que un plugin defectuoso no cierra la aplicación.
settings-plugins-additional-folders = Otras carpetas que analizar
settings-plugins-no-additional-folders = Aún no has añadido ninguna carpeta.
settings-plugins-add-folder = Añadir carpeta
settings-plugins-system-folders = Carpetas del sistema que analizar
settings-plugins-no-system-folders = Este sistema no tiene carpetas de plugins estándar.
settings-plugins-timeout = Tiempo límite por plugin
settings-plugins-scanning = Analizando…
settings-plugins-scan-now = Analizar ahora
settings-plugins-cancelling = Cancelando…
settings-plugins-cancel-scan = Cancelar análisis
settings-plugins-retry-failed = Reintentar los plugins fallidos o bloqueados
settings-plugins-preparing = Preparando el análisis…
settings-plugins-progress = { $completed } de { $total } módulos · { $count ->
    [one] { $count } plugin detectado
   *[other] { $count } plugins detectados
}
settings-plugins-scan-cancelled = Análisis cancelado. Siguen en la lista { $count } plugins.
settings-plugins-scan-complete = Análisis terminado. Plugins encontrados: { $count }.
settings-plugins-failures = Plugins sin analizar: { $count }
settings-plugins-external-catalog = Plugins externos
settings-plugins-catalog-summary = { $available } disponibles, { $unavailable } no disponibles
settings-plugins-remove-folder = Quitar carpeta
settings-plugins-folder-choose = Elegir carpeta de plugins
settings-plugins-initialize-failed = No se han podido inicializar los ajustes de plugins
settings-plugins-folder-choose-failed = No se ha podido elegir la carpeta de plugins
settings-plugins-save-failed = No se han podido guardar los ajustes de plugins
settings-plugins-scan-failed = No se han podido analizar los plugins
settings-plugins-cancel-failed = No se ha podido cancelar el análisis de plugins

## Logs

settings-logs-description = Registros de la aplicación (Flutter) y del motor de audio (Rust), cada uno con su origen.
settings-logs-capture-level = Nivel de captura
settings-logs-retained = Entradas conservadas
settings-logs-search = Buscar en los registros
settings-logs-display-level = Nivel de visualización
settings-logs-source = Origen
settings-logs-source-all = Todos
settings-logs-resume = Reanudar visualización
settings-logs-pause = Pausar visualización
settings-logs-copy = Copiar filtrados
settings-logs-export = Exportar filtrados
settings-logs-count = { $shown } mostradas • { $captured }/{ $maximum } capturadas{ $paused ->
    [yes] {" "}• visualización en pausa
   *[no] {""}
}
settings-logs-empty = No se ha encontrado ningún registro.
settings-logs-copy-failed = No se han podido copiar los registros
settings-logs-copied = Registros filtrados copiados
settings-logs-export-failed = No se han podido exportar los registros
settings-logs-exported = Registros exportados a { $path }
settings-logs-export-dialog = Exportar registros de { -app-name }
settings-logs-clear-title = ¿Borrar los registros?
settings-logs-clear-message = Se borrará todo lo que aparece aquí.
settings-logs-clear-confirm = Borrar registros
settings-logs-load-failed = No se han podido cargar los ajustes de registro
settings-logs-not-saved = El ajuste de registros ya funciona, pero no se ha podido guardar

## Info

settings-info-description = { -app-name } es una estación de trabajo de audio digital (DAW) multiplataforma, hecha con Flutter y Rust.
settings-info-application = Aplicación
settings-info-version-unavailable = No se ha podido consultar la versión.
settings-info-name = Nombre
settings-info-version = Versión
settings-info-distribution = Paquete
settings-info-distribution-debian = Paquete Debian (.deb)
settings-info-distribution-rpm = Paquete RPM
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archivo (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Instalador de Windows
settings-info-distribution-windows-portable = Windows portátil (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Compilado desde el código fuente
settings-info-cache = Caché
settings-info-cache-size = Tamaño
settings-info-cache-clearable = Se puede borrar
settings-info-cache-help = Elimina el audio que dejaron los proyectos cerrados y los renderizados antiguos. No toca la lista de plugins, las portadas ni los archivos del proyecto abierto.
settings-info-cache-clear = Borrar caché
settings-info-cache-clear-title = ¿Borrar la caché?
settings-info-cache-clear-message = Se eliminarán para siempre { $size } de archivos que ya no se usan. Tus proyectos guardados no cambian.
settings-info-cache-cleared = Caché borrada: has recuperado { $size }
settings-info-cache-clear-failed = No se ha podido borrar la caché
settings-info-cache-unavailable = No se ha podido consultar el tamaño de la caché.
settings-info-report-bug = Informar de un error
settings-info-report-bug-help = Cuéntanos tu versión de { -app-name }, tu sistema operativo, cómo se produce el error, qué esperabas y qué ha pasado. Si tienes registros, adjúntalos.
settings-info-copy-url = Copiar el enlace para informar
settings-info-copy-url-failed = No se ha podido copiar el enlace
settings-info-url-copied = Enlace para informar copiado

## Cover art and file dialogs

settings-cover-crop-title = Recortar portada
settings-cover-crop-help = Arrastra para mover, usa la rueda o pellizca para hacer zoom
settings-cover-crop-use = Usar imagen
settings-project-cover-dialog = Elegir una imagen de portada
settings-audio-metronome-dialog = Elegir el sonido del metrónomo
settings-audio-metronome-setting-load-failed = No se ha podido cargar el ajuste del sonido del metrónomo
settings-audio-metronome-unavailable-title = No se encuentra el sonido del metrónomo
settings-audio-metronome-unavailable-message = El sonido que elegiste no está disponible, así que usamos el clic predeterminado.
settings-audio-metronome-choose-failed = No se ha podido elegir el sonido del metrónomo
settings-audio-metronome-load-failed = No se ha podido cargar el sonido del metrónomo
settings-audio-metronome-restore-failed = No se ha podido restablecer el sonido predeterminado del metrónomo
settings-audio-metronome-not-saved = El sonido del metrónomo ha cambiado, pero no se ha podido guardar
settings-appearance-background-dialog = Elegir el fondo del espacio de trabajo
settings-appearance-font-dialog = Elegir la fuente de la aplicación
settings-appearance-theme-dialog = Elegir tema de color
settings-appearance-theme-too-large = El archivo del tema de color supera 1 MB

## Color theme files

settings-theme-invalid = Tema de color no válido:
settings-theme-invalid-json = El archivo no es un JSON válido: { $reason }
settings-theme-not-object = El tema debe ser un objeto JSON.
settings-theme-unknown-field = Campo desconocido "{ $field }".
settings-theme-missing-field = Falta "{ $field }".
settings-theme-colors-not-object = "colors" debe ser un objeto de funciones de color.
settings-theme-name-not-text = "name" debe ser texto.
settings-theme-name-empty = "name" no puede estar vacío.
settings-theme-name-too-long = "name" debe tener como máximo { $maximum } caracteres.
settings-theme-brightness-invalid = "brightness" debe ser "light" o "dark".
settings-theme-missing-color = Falta el color obligatorio "{ $role }".
settings-theme-color-invalid = El color "{ $role }" debe escribirse como "#RRGGBB" o "#RRGGBBAA".
settings-theme-unknown-color = Color desconocido "{ $role }".
