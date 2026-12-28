## Export ranges

workspace-export-range-whole-song = Música inteira
workspace-export-range-loop = Região de loop

## Crash recovery

workspace-recovery-unclean-title = O { -app-name } não foi fechado corretamente
workspace-recovery-forced-title = O { -app-name } foi fechado à força
workspace-recovery-reports-title = Relatórios de falha
workspace-recovery-reports-help = Os relatórios de falha não saem deste computador. Para comunicar um erro, exporte um e junte-o.
workspace-recovery-nothing = Não há mais nada para recuperar.
workspace-recovery-delete-reports = Eliminar relatórios
workspace-recovery-auto-saved = O seu trabalho por guardar continua aqui
workspace-recovery-saved-from = «{ $name }», { $time }
workspace-recovery-discard = Não recuperar
workspace-recovery-recover = Recuperar
workspace-recovery-export-report = Exportar relatório
workspace-recovery-export-dialog = Exportar relatório de falha

## Recent projects

workspace-recent-read-failed = Não foi possível ler os projetos recentes
workspace-recent-empty = Não há projetos recentes
workspace-recent-clear = Limpar a lista
workspace-recent-clear-failed = Não foi possível limpar a lista
workspace-recent-missing-title = Projeto não encontrado
workspace-recent-missing-message = «{ $name }» já não existe. Quer retirá-lo dos recentes?
workspace-recent-remove-failed = Não foi possível retirar o projeto da lista

## Unsaved changes

workspace-unsaved-title = Alterações por guardar
workspace-unsaved-message = Quer guardar as alterações de «{ $name }» antes de fechar? Se não, perdem-se.
workspace-unsaved-discard = Não guardar

## Export panel

workspace-export-title = Exportar projeto
workspace-export-choose-directory = Escolha primeiro a pasta para onde exportar.
workspace-export-failed = Não foi possível exportar
workspace-export-file-name = Nome do ficheiro
workspace-export-location = Localização da exportação
workspace-export-select-directory = Selecionar pasta...
workspace-export-format = Formato
workspace-export-sample-rate = Frequência de amostragem
workspace-export-bit-depth = Profundidade de bits / Taxa de bits
workspace-export-tail = Som depois do fim
workspace-export-tail-cut = Cortar
workspace-export-tail-leave = Deixar soar
workspace-export-tail-wrap = Passar para o início
workspace-export-range = Intervalo
workspace-export-range-help = A exportação começa a meio da música, por isso não se ouvem as notas que começaram antes do loop.
workspace-export-range-help-midi = A exportação começa no início do loop. As notas que saem do loop são cortadas no limite.
workspace-export-midi-help = Guarda as notas, o pedal, o pitch bend, os CC e o andamento das faixas MIDI, mas não as faixas de áudio.
workspace-export-open-folder = Abrir a pasta após exportar
workspace-export-rendering = A renderizar: { $percent }%
workspace-export-cancel = Cancelar exportação
workspace-export-start = Exportar áudio

## Files

workspace-file-type-project = Projeto Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Projeto Karbeat (.karbeat)
workspace-file-type-channel-template = Modelo de canal (.effch)
workspace-file-type-audio = Áudio { $format } (.{ $extension })
workspace-file-export = Exportar
workspace-file-open-project = Abrir projeto
workspace-file-save-project = Guardar projeto
workspace-file-save-template = Guardar modelo de canal
workspace-file-open-template = Carregar modelo de canal
workspace-saving-project = A guardar o projeto...
workspace-loading-project = A carregar o projeto...
workspace-creating-project = A criar o projeto...
workspace-untitled = Sem título
workspace-sample-folder-dialog = Adicionar pasta de samples
workspace-mixer-telemetry-unavailable = Os níveis da mesa de mistura não estão disponíveis
workspace-master-scope-unavailable = O visor da saída master não está disponível
workspace-master-scope-waveform = Forma de onda da saída master. Clique para ver o espetro.
workspace-master-scope-spectrum = Espetro da saída master. Clique para ver a forma de onda.
workspace-loudness-unavailable = O medidor de loudness não está disponível
workspace-loudness-tooltip = Loudness e pico da mistura final. M: os últimos 400 ms, S: os últimos 3 segundos, I: desde a última reposição. Clique para repor I e o pico.
workspace-loudness-peak = Pico

## Control panel

workspace-view-tracks = Faixas
workspace-view-piano-roll = Piano roll
workspace-view-mixer = Mesa de mistura
workspace-view-source = Fontes
workspace-transport-play = Reproduzir
workspace-transport-pause = Pausa
workspace-transport-stop = Parar
workspace-transport-loop = Loop
workspace-snap-to-grid = Ajustar à grelha
workspace-follow-playhead = Seguir a cabeça de leitura
workspace-metronome = Metrónomo
workspace-count-in = { $bars ->
    [0] Contagem antes de gravar: desligada
    [one] Contagem antes de gravar: { $bars } compasso
   *[other] Contagem antes de gravar: { $bars } compassos
}
workspace-punch = Punch in/out: grava só dentro da região de punch
workspace-midi-keyboard = Teclado MIDI
workspace-tool-pan-select = Mão/Selecionar
workspace-tool-slice = Cortar
workspace-tool-cut = Cortar
workspace-tool-draw = Desenhar
workspace-tool-move = Mover
workspace-tool-delete = Apagar
workspace-tool-range-select = Selecionar intervalo
workspace-tool-select = Selecionar
workspace-tool-resize = Redimensionar
workspace-tool-time-rift = Time Rift
workspace-readout-signature = SIG
workspace-readout-bar = COMP
workspace-readout-beat = TEMPO
workspace-readout-time = DURAÇÃO
workspace-readout-count-in = CONTAGEM
workspace-dock-switch-view = Mudar de vista
workspace-dock-pick-tool = Escolher ferramenta
workspace-dock-more = Mais controlos

## Tempo

workspace-tempo = Andamento
workspace-tempo-automated-hint = O andamento está a seguir a sua automação. Aqui altera o andamento do projeto, usado quando a automação está desligada.
