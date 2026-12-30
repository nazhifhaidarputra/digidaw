## Language

settings-language-title = Idioma
settings-language-field = Idioma da aplicação
settings-language-system = Predefinição do sistema ({ $language })
settings-language-help = Muda o idioma dos menus, das caixas de diálogo e das mensagens. Os parâmetros dos plugins mantêm os nomes originais.
settings-language-change-title = Mudar o idioma?
settings-language-change-warning = Vai mudar o idioma da aplicação. Fixe bem onde está este menu, não vá ficar «lost in translation». Quer mesmo mudar o idioma?
settings-language-change-confirm = Mudar o idioma
settings-language-change-failed = Não foi possível mudar o idioma
settings-language-load-failed = Não foi possível carregar as definições de idioma

## Settings screen

settings-title = Definições
settings-close = Fechar definições
settings-page-placeholder = Esta página ainda não está disponível.
settings-menu-general = Geral
settings-menu-general-description = Histórico de anulação, gravação automática, pastas e outras definições básicas.
settings-menu-host-devices = Host e dispositivos
settings-menu-host-devices-description = Escolha o host de áudio, os dispositivos para ouvir e gravar e os controladores MIDI.
settings-menu-project = Projeto
settings-menu-project-description = Edite as informações guardadas com este projeto.
settings-menu-appearance = Aspeto
settings-menu-appearance-description = Mude o tema, as cores, o fundo e o tipo de letra.
settings-menu-audio = Áudio
settings-menu-audio-description = Ajuste a frequência de amostragem DSP, o tamanho de bloco e o som do metrónomo.
settings-menu-key-bindings = Atalhos de teclado
settings-menu-key-bindings-description = Veja e altere os atalhos de teclado.
settings-menu-plugins = Plugins
settings-menu-plugins-description = Encontre plugins de terceiros e escolha as pastas a analisar.
settings-menu-logs = Registos
settings-menu-logs-description = Consulte os registos recentes e escolha o que é registado.
settings-menu-info = Informações
settings-menu-info-description = Veja a versão, limpe a cache ou comunique um erro.

## General

settings-general-history-limit = Limite do histórico de anulação
settings-general-history-entries = { $count ->
    [one] { $count } passo
   *[other] { $count } passos
}
settings-general-history-help = Um limite mais baixo gasta menos memória. Se o reduzir, os passos mais antigos desaparecem logo. Desativado limpa todo o histórico, incluindo o que podia refazer.
settings-general-auto-save = Gravação automática
settings-general-auto-save-enable = Ativar a gravação automática
settings-general-auto-save-interval = Gravar automaticamente a cada
settings-general-auto-save-help = Guarda uma cópia das alterações que ainda não guardou, sem nunca mexer no ficheiro do projeto. Se o { -app-name } falhar, pode recuperá-la na próxima vez que o abrir.
settings-general-interval-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
settings-general-folders = Pastas
settings-general-project-folder = Pasta de projetos predefinida
settings-general-project-folder-unset = Não definida. Ao abrir e guardar, é o sistema que escolhe a pasta inicial.
settings-general-project-folder-choose = Escolher a pasta de projetos predefinida
settings-general-export-folder = Pasta de exportação predefinida
settings-general-export-folder-unset = Não definida. Escolhe uma pasta em cada exportação.
settings-general-export-folder-choose = Escolher a pasta de exportação predefinida
settings-general-folder-missing = Esta pasta já não existe, por isso não é usada.
settings-general-recent-projects = Projetos recentes
settings-general-recent-projects-show = Mostrar projetos recentes
settings-general-recent-projects-help = Mostra os últimos projetos no menu Projeto, em Abrir recente. Se os ocultar, a lista não se perde.
settings-general-load-failed = Não foi possível carregar as definições
settings-general-history-apply-failed = Não foi possível aplicar o limite do histórico
settings-general-history-update-failed = Não foi possível atualizar o limite do histórico
settings-general-history-not-saved = O novo limite já está ativo, mas não foi possível guardá-lo
settings-general-auto-save-load-failed = Não foi possível carregar as definições de gravação automática
settings-general-auto-save-apply-failed = Não foi possível aplicar as definições de gravação automática
settings-general-auto-save-update-failed = Não foi possível atualizar a gravação automática
settings-general-auto-save-not-saved = A gravação automática mudou, mas não foi possível guardar a definição
settings-general-folder-choose-failed = Não foi possível escolher uma pasta
settings-general-folder-save-failed = Não foi possível guardar a pasta
settings-general-recent-projects-save-failed = Não foi possível guardar a definição de projetos recentes

## Audio

settings-audio-description = Estas definições são para o processamento de áudio da aplicação. O fluxo do dispositivo, em baixo, é só informativo e não faz mal se os valores forem diferentes.
settings-audio-sample-rate = Frequência de amostragem DSP
settings-audio-hertz = { $value } Hz
settings-audio-block-size = Tamanho de bloco DSP
settings-audio-frames = { $count ->
    [one] { $count } amostra
   *[other] { $count } amostras
}
settings-audio-block-latency = Um bloco DSP dura cerca de { $milliseconds } ms. Blocos mais pequenos reduzem a latência, mas dão mais trabalho ao processador.
settings-audio-applying = A aplicar…
settings-audio-revert = Reverter
settings-audio-metronome = Som do metrónomo
settings-audio-metronome-default = Clique predefinido
settings-audio-metronome-choose = Escolher som
settings-audio-metronome-use-default = Usar o predefinido
settings-audio-metronome-help = O seu som toca uma oitava acima no primeiro tempo e tal como é nos restantes. Cada tempo corta o som do anterior.
settings-audio-device-stream = Fluxo do dispositivo (só de leitura)
settings-audio-device-stream-starting = A iniciar o fluxo do dispositivo…
settings-audio-device-output = Saída: { $device }
settings-audio-device-sample-rate = Frequência de amostragem do dispositivo: { $value } Hz
settings-audio-device-buffer = Buffer do dispositivo: { $count } amostras
settings-audio-device-channels = Canais: { $count }
settings-audio-reset-title = Definições DSP repostas
settings-audio-reset-message = Os valores DSP guardados não são suportados, por isso voltámos aos predefinidos.
settings-audio-initialize-failed = Não foi possível inicializar as definições DSP
settings-audio-apply-failed = Não foi possível aplicar as definições DSP
settings-audio-not-saved = As definições DSP já estão ativas, mas não foi possível guardá-las

## Host & Devices

settings-host-description = Escolha por onde ouve o áudio e com que dispositivo grava nas faixas de áudio.
settings-host-audio-host = Host de áudio
settings-host-system-default = Predefinição do sistema
settings-host-output-device = Dispositivo de saída
settings-host-system-default-output = Saída predefinida do sistema
settings-host-current-default = { $device } (predefinição atual)
settings-host-audio-input = Entrada de áudio
settings-host-input-enable = Ativar a entrada de áudio
settings-host-input-help = Permite gravar e ouvir o dispositivo de entrada nas faixas de áudio. Liga-se sozinha quando arma uma faixa.
settings-host-input-device = Dispositivo de entrada
settings-host-system-default-input = Entrada predefinida do sistema
settings-host-input-retry = Voltar a procurar entradas
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } canais
settings-host-retry = Voltar a procurar dispositivos
settings-host-fallback-active = { $reason } Por agora, o áudio sai pela saída predefinida do sistema.
settings-host-active-stream = Fluxo do dispositivo ativo
settings-host-active-stream-summary = { $rate } Hz · { $frames } amostras · { $channels } canais
settings-host-output-load-failed = Não foi possível carregar as definições de saída
settings-host-input-load-failed = Não foi possível carregar as definições de entrada
settings-host-discover-hosts-failed = Não foi possível detetar os hosts de áudio
settings-host-saved-host-unavailable = O host de áudio que escolheu não está disponível.
settings-host-saved-output-unavailable = O dispositivo de saída que escolheu não está disponível.
settings-host-output-fallback-title = A saída de áudio mudou
settings-host-output-fallback-message = { $reason } Estamos a usar a saída predefinida do sistema.
settings-host-output-replaced-title = A reproduzir noutro dispositivo
settings-host-output-replaced-message = A saída que escolheu não está disponível, por isso o áudio toca em { $device }.
settings-host-output-replaced-reason = Motivo: { $reason }
settings-host-output-replaced-retry = Tentar de novo a saída escolhida
settings-host-output-replaced-retry-failed = Não foi possível mudar para a saída escolhida
settings-host-input-enabled-not-saved = A entrada de áudio está ligada, mas não foi possível guardar a definição
settings-host-input-fallback-title = A entrada de áudio mudou
settings-host-input-fallback-message = O dispositivo de entrada que escolheu não está disponível, por isso estamos a usar a entrada predefinida do sistema.
settings-host-input-change-failed = Não foi possível alterar a entrada de áudio
settings-host-input-not-saved = A entrada de áudio mudou, mas não foi possível guardar a definição
settings-host-midi = Controladores MIDI
settings-host-midi-help = Os controladores ativados tocam e gravam as faixas MIDI armadas. Se não houver nenhuma, tocam a faixa selecionada.
settings-host-midi-none = Nenhum controlador MIDI encontrado. Ligue um e ele aparece aqui.
settings-host-midi-unavailable = Não foi possível ligar. Talvez outra aplicação o esteja a usar.
settings-host-midi-load-failed = Não foi possível carregar as definições dos controladores MIDI
settings-host-midi-change-failed = Não foi possível alterar o controlador MIDI
settings-host-midi-not-saved = O controlador MIDI mudou, mas não foi possível guardar a definição
settings-host-discover-outputs-failed = Não foi possível detetar os dispositivos de saída
settings-host-output-change-failed = Não foi possível alterar a saída de áudio
settings-host-output-not-saved = A saída de áudio mudou, mas não foi possível guardar a definição

## Project

settings-project-image-open-failed = Não foi possível abrir a imagem
settings-project-cover-save-failed = Não foi possível guardar a capa
settings-project-updated = Informações do projeto atualizadas
settings-project-title = Título
settings-project-title-required = Dê um título ao projeto
settings-project-author = Autor
settings-project-author-help = Se forem vários artistas, separe-os com ;
settings-project-genre = Género
settings-project-version = Versão do projeto
settings-project-description = Descrição
settings-project-created-at = Criado em
settings-project-saving = A guardar…
settings-project-save = Guardar informações do projeto
settings-project-cover = Capa
settings-project-cover-help = Imagem quadrada incluída no áudio exportado
settings-project-cover-choose = Escolher imagem…
settings-project-cover-replace = Substituir…
settings-project-changed-banner = O projeto mudou e ainda tem aqui alterações por guardar.
settings-project-keep-edits = Manter as minhas alterações
settings-project-reload = Recarregar projeto

## Appearance

settings-appearance-color-theme = Tema de cores
settings-appearance-load-theme = Carregar tema JSON
settings-appearance-color-theme-help = Cada tema de cores traz as suas cores e o seu brilho. Escolha Predefinido para usar o modo do tema e a cor de destaque.
settings-appearance-theme-mode = Modo do tema
settings-appearance-mode-system = Sistema
settings-appearance-mode-light = Claro
settings-appearance-mode-dark = Escuro
settings-appearance-accent = Cor de destaque
settings-appearance-background = Fundo da área de trabalho
settings-appearance-background-default = Fundo predefinido
settings-appearance-background-choose = Escolher imagem
settings-appearance-background-crop = Recorte da imagem
settings-appearance-background-crop-preview = Pré-visualização
settings-appearance-background-crop-help = Arraste a moldura para a mover ou um canto para a redimensionar. A pré-visualização tem a forma da sua janela.
settings-appearance-background-crop-reset = Mostrar imagem inteira
settings-appearance-background-fit = Ajuste da imagem
settings-appearance-background-opacity = Opacidade do fundo: { $percent }%
settings-appearance-font = Tipo de letra da aplicação
settings-appearance-font-system = Tipo de letra do sistema
settings-appearance-font-system-named = Tipo de letra do sistema ({ $family })
settings-appearance-font-default = { $family } (predefinido)
settings-appearance-font-file = Ficheiro de tipo de letra: { $file }
settings-appearance-font-search = Pesquisar tipos de letra
settings-appearance-font-choose = Escolher TTF ou OTF
settings-appearance-assets-help = O { -app-name } usa os seus ficheiros no sítio onde estão. Se mover ou eliminar algum, volta o aspeto predefinido.
settings-appearance-theme = Tema
settings-appearance-theme-remove = Remover tema
settings-appearance-theme-remove-title = Remover o tema de cores?
settings-appearance-theme-remove-message = «{ $name }» vai sair do menu de temas.{ $active ->
    [yes] {" "}É o tema que está a usar, por isso o { -app-name } volta ao tema Predefinido.
   *[no] {""}
}

    O ficheiro { $file } não é eliminado. Pode voltar a adicioná-lo com Carregar tema JSON.
settings-appearance-palette-purple = Roxo
settings-appearance-palette-blue = Azul
settings-appearance-palette-teal = Azul-petróleo
settings-appearance-palette-orange = Laranja
settings-appearance-palette-red = Vermelho
settings-appearance-palette-green = Verde
settings-appearance-palette-pink = Rosa
settings-appearance-palette-cyan = Ciano
settings-appearance-palette-indigo = Índigo
settings-appearance-palette-amber = Âmbar
settings-appearance-palette-lime = Lima
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Grafite
settings-appearance-fit-cover = Preencher
settings-appearance-fit-contain = Imagem inteira
settings-appearance-fit-fill = Esticar
settings-appearance-load-failed = Não foi possível carregar as definições de aspeto
settings-appearance-background-unavailable-title = Imagem de fundo não encontrada
settings-appearance-background-unavailable-message = A imagem que escolheu não está disponível, por isso estamos a usar o fundo predefinido.
settings-appearance-font-unavailable-title = Tipo de letra não encontrado
settings-appearance-font-unavailable-default-message = O tipo de letra que escolheu não está disponível, por isso estamos a usar o predefinido.
settings-appearance-theme-unavailable-title = Não é possível usar o tema de cores
settings-appearance-theme-unavailable-message = { $count ->
    [one] Falta um ficheiro de tema de cores ou já não é válido. Retirámo-lo do menu de temas.
   *[other] Faltam { $count } ficheiros de tema de cores ou já não são válidos. Retirámo-los do menu de temas.
}
settings-appearance-theme-apply-failed = Não foi possível aplicar o tema de cores
settings-appearance-theme-choose-failed = Não foi possível escolher o tema de cores
settings-appearance-theme-load-failed = Não foi possível carregar o tema de cores
settings-appearance-theme-remove-failed = Não foi possível remover o tema de cores
settings-appearance-background-choose-failed = Não foi possível escolher a imagem de fundo
settings-appearance-font-choose-failed = Não foi possível escolher o tipo de letra
settings-appearance-font-load-failed = Não foi possível carregar o tipo de letra
settings-appearance-not-saved = O aspeto mudou, mas não foi possível guardar a definição

## Key bindings

settings-keys-search = Procurar comandos
settings-keys-reset-all = Repor tudo
settings-keys-no-match = Nenhum comando encontrado.
settings-keys-capture-hint = { $hint } Prima Esc para cancelar.
settings-keys-reset-all-title = Repor todos os atalhos?
settings-keys-reset-all-message = Todos os comandos voltam ao atalho predefinido.
settings-keys-default = Predefinição: { $chord }
settings-keys-reset = Repor { $command }
settings-keys-change = Alterar
settings-keys-change-title = Alterar { $command }
settings-keys-press = Prima o novo atalho

## Plugins

settings-plugins-description = O { -app-name } lembra-se dos plugins que encontra e só procura outros quando lhe pede. Cada um é testado num processo à parte, para que um plugin defeituoso não deite a aplicação abaixo.
settings-plugins-additional-folders = Outras pastas a analisar
settings-plugins-no-additional-folders = Ainda não adicionou nenhuma pasta.
settings-plugins-add-folder = Adicionar pasta
settings-plugins-system-folders = Pastas do sistema a analisar
settings-plugins-no-system-folders = Este sistema não tem pastas de plugins padrão.
settings-plugins-timeout = Tempo limite por plugin
settings-plugins-scanning = A analisar…
settings-plugins-scan-now = Analisar agora
settings-plugins-cancelling = A cancelar…
settings-plugins-cancel-scan = Cancelar análise
settings-plugins-retry-failed = Tentar de novo os plugins com falha ou bloqueados
settings-plugins-preparing = A preparar a análise…
settings-plugins-progress = { $completed } de { $total } módulos · { $count ->
    [one] { $count } plugin encontrado
   *[other] { $count } plugins encontrados
}
settings-plugins-scan-cancelled = Análise cancelada. Continuam na lista { $count } plugins.
settings-plugins-scan-complete = Análise concluída. Plugins encontrados: { $count }.
settings-plugins-failures = Plugins por analisar devido a erros: { $count }
settings-plugins-external-catalog = Plugins externos
settings-plugins-catalog-summary = { $available } disponíveis, { $unavailable } indisponíveis
settings-plugins-remove-folder = Remover pasta
settings-plugins-folder-choose = Escolher pasta de plugins
settings-plugins-initialize-failed = Não foi possível inicializar as definições de plugins
settings-plugins-folder-choose-failed = Não foi possível escolher a pasta de plugins
settings-plugins-save-failed = Não foi possível guardar as definições de plugins
settings-plugins-scan-failed = Não foi possível analisar os plugins
settings-plugins-cancel-failed = Não foi possível cancelar a análise de plugins

## Logs

settings-logs-description = Registos da aplicação (Flutter) e do motor de áudio (Rust), cada um com a sua origem.
settings-logs-capture-level = Nível de captura
settings-logs-retained = Entradas mantidas
settings-logs-search = Procurar nos registos
settings-logs-display-level = Nível de apresentação
settings-logs-source = Origem
settings-logs-source-all = Todas
settings-logs-resume = Retomar apresentação
settings-logs-pause = Pausar apresentação
settings-logs-copy = Copiar resultados filtrados
settings-logs-export = Exportar resultados filtrados
settings-logs-count = { $shown } mostradas • { $captured }/{ $maximum } capturadas{ $paused ->
    [yes] {" "}• apresentação em pausa
   *[no] {""}
}
settings-logs-empty = Nenhum registo encontrado.
settings-logs-copy-failed = Não foi possível copiar os registos
settings-logs-copied = Registos filtrados copiados
settings-logs-export-failed = Não foi possível exportar os registos
settings-logs-exported = Registos exportados para { $path }
settings-logs-export-dialog = Exportar registos do { -app-name }
settings-logs-clear-title = Limpar os registos?
settings-logs-clear-message = Tudo o que aparece aqui será apagado.
settings-logs-clear-confirm = Limpar registos
settings-logs-load-failed = Não foi possível carregar as definições de registo
settings-logs-not-saved = A definição dos registos já está ativa, mas não foi possível guardá-la

## Info

settings-info-description = O { -app-name } é uma estação de trabalho de áudio digital (DAW) multiplataforma, feita com Flutter e Rust.
settings-info-application = Aplicação
settings-info-version-unavailable = Não foi possível consultar a versão.
settings-info-name = Nome
settings-info-version = Versão
settings-info-distribution = Pacote
settings-info-distribution-debian = Pacote Debian (.deb)
settings-info-distribution-rpm = Pacote RPM
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Arquivo (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Instalador do Windows
settings-info-distribution-windows-portable = Windows portátil (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Compilado a partir do código-fonte
settings-info-cache = Cache
settings-info-cache-size = Tamanho
settings-info-cache-clearable = Pode ser limpo
settings-info-cache-help = Remove o áudio deixado por projetos fechados e renderizações antigas. A lista de plugins, as capas e os ficheiros do projeto aberto ficam como estão.
settings-info-cache-clear = Limpar cache
settings-info-cache-clear-title = Limpar a cache?
settings-info-cache-clear-message = Vai eliminar de vez { $size } de ficheiros que já não são usados. Os seus projetos guardados não mudam.
settings-info-cache-cleared = Cache limpa: recuperou { $size }
settings-info-cache-clear-failed = Não foi possível limpar a cache
settings-info-cache-unavailable = Não foi possível consultar o tamanho da cache.
settings-info-report-bug = Comunicar um erro
settings-info-report-bug-help = Diga-nos a sua versão do { -app-name }, o sistema operativo, como o erro acontece, o que esperava e o que aconteceu. Se tiver registos, junte-os também.
settings-info-copy-url = Copiar ligação para comunicar erros
settings-info-copy-url-failed = Não foi possível copiar a ligação
settings-info-url-copied = Ligação para comunicar erros copiada

## Cover art and file dialogs

settings-cover-crop-title = Recortar capa
settings-cover-crop-help = Arraste para mover; use a roda ou belisque para ampliar
settings-cover-crop-use = Usar imagem
settings-project-cover-dialog = Escolher uma imagem de capa
settings-audio-metronome-dialog = Escolher o som do metrónomo
settings-audio-metronome-setting-load-failed = Não foi possível carregar a definição do som do metrónomo
settings-audio-metronome-unavailable-title = Som do metrónomo não encontrado
settings-audio-metronome-unavailable-message = O som que escolheu não está disponível, por isso estamos a usar o clique predefinido.
settings-audio-metronome-choose-failed = Não foi possível escolher o som do metrónomo
settings-audio-metronome-load-failed = Não foi possível carregar o som do metrónomo
settings-audio-metronome-restore-failed = Não foi possível repor o som predefinido do metrónomo
settings-audio-metronome-not-saved = O som do metrónomo mudou, mas não foi possível guardar a definição
settings-appearance-background-dialog = Escolher o fundo da área de trabalho
settings-appearance-font-dialog = Escolher o tipo de letra da aplicação
settings-appearance-theme-dialog = Escolher tema de cores
settings-appearance-theme-too-large = O ficheiro do tema de cores excede 1 MB

## Color theme files

settings-theme-invalid = Tema de cores inválido:
settings-theme-invalid-json = O ficheiro não é JSON válido: { $reason }
settings-theme-not-object = O tema tem de ser um objeto JSON.
settings-theme-unknown-field = Campo desconhecido "{ $field }".
settings-theme-missing-field = Falta "{ $field }".
settings-theme-colors-not-object = "colors" tem de ser um objeto de funções de cor.
settings-theme-name-not-text = "name" tem de ser texto.
settings-theme-name-empty = "name" não pode estar vazio.
settings-theme-name-too-long = "name" pode ter no máximo { $maximum } carateres.
settings-theme-brightness-invalid = "brightness" tem de ser "light" ou "dark".
settings-theme-missing-color = Falta a cor obrigatória "{ $role }".
settings-theme-color-invalid = A cor "{ $role }" tem de ser escrita como "#RRGGBB" ou "#RRGGBBAA".
settings-theme-unknown-color = Cor desconhecida "{ $role }".
