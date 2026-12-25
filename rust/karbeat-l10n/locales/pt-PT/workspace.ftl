## Export ranges

workspace-export-range-whole-song = Música inteira
workspace-export-range-loop = Região de ciclo

## Crash recovery

workspace-recovery-unclean-title = O { -app-name } não foi fechado corretamente
workspace-recovery-forced-title = O { -app-name } foi fechado à força
workspace-recovery-reports-title = Relatórios de falha
workspace-recovery-reports-help = Os relatórios de falha ficam neste computador. Exporte um para o partilhar ao comunicar um erro.
workspace-recovery-nothing = Não há mais nada para recuperar.
workspace-recovery-delete-reports = Eliminar relatórios
workspace-recovery-auto-saved = O trabalho não guardado foi gravado automaticamente
workspace-recovery-saved-from = «{ $name }» de { $time }
workspace-recovery-discard = Descartar
workspace-recovery-recover = Recuperar
workspace-recovery-export-report = Exportar relatório
workspace-recovery-export-dialog = Exportar relatório de falha

## Recent projects

workspace-recent-read-failed = Não foi possível ler os projetos recentes
workspace-recent-empty = Não há projetos recentes
workspace-recent-clear = Limpar recentes
workspace-recent-clear-failed = Não foi possível limpar os projetos recentes
workspace-recent-missing-title = Projeto não encontrado
workspace-recent-missing-message = «{ $name }» já não existe. Removê-lo de Abrir recente?
workspace-recent-remove-failed = Não foi possível remover o projeto recente

## Unsaved changes

workspace-unsaved-title = Alterações não guardadas
workspace-unsaved-message = Guardar as alterações em «{ $name }» antes de o fechar? As alterações não guardadas serão perdidas.
workspace-unsaved-discard = Não guardar

## Export panel

workspace-export-title = Exportar projeto
workspace-export-choose-directory = Escolha primeiro uma pasta de exportação.
workspace-export-failed = A exportação falhou
workspace-export-file-name = Nome do ficheiro
workspace-export-location = Localização da exportação
workspace-export-select-directory = Selecionar pasta...
workspace-export-format = Formato
workspace-export-sample-rate = Frequência de amostragem
workspace-export-bit-depth = Profundidade de bits / Taxa de bits
workspace-export-tail = Tratamento do final
workspace-export-tail-cut = Cortar o resto
workspace-export-tail-leave = Manter o resto
workspace-export-tail-wrap = Dar a volta ao resto
workspace-export-range = Intervalo
workspace-export-range-help = A exportação da região de ciclo começa a meio da música: as notas que começaram antes ficam em silêncio.
workspace-export-range-help-midi = A exportação da região de ciclo começa no início do ciclo. As notas que ultrapassam os limites são cortadas aí.
workspace-export-midi-help = Guarda as notas, o pedal, o pitch bend, os CC e o tempo das faixas MIDI. As faixas de áudio não são incluídas.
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
workspace-sample-folder-dialog = Adicionar pasta de amostras
workspace-mixer-telemetry-unavailable = A telemetria da mesa de mistura não está disponível
workspace-master-scope-unavailable = Visor de saída do master indisponível
workspace-master-scope-waveform = Forma de onda da saída do master. Clica para mostrar o espetro.
workspace-master-scope-spectrum = Espetro da saída do master. Clica para mostrar a forma de onda.
workspace-loudness-unavailable = Medidor de sonoridade indisponível
workspace-loudness-tooltip = Sonoridade e pico da mistura final. M: os últimos 400 ms, S: os últimos 3 segundos, I: desde a última reposição. Clique para repor I e o pico.
workspace-loudness-peak = Pico

## Control panel

workspace-view-tracks = Faixas
workspace-view-piano-roll = Piano roll
workspace-view-mixer = Mesa de mistura
workspace-view-source = Fontes
workspace-transport-play = Reproduzir
workspace-transport-pause = Pausa
workspace-transport-stop = Parar
workspace-transport-loop = Ciclo
workspace-snap-to-grid = Ajustar à grelha
workspace-follow-playhead = Seguir a cabeça de leitura
workspace-metronome = Metrónomo
workspace-count-in = { $bars ->
    [0] Contagem antes de gravar: desligada
    [one] Contagem antes de gravar: { $bars } compasso
   *[other] Contagem antes de gravar: { $bars } compassos
}
workspace-punch = Punch in/out: gravar apenas dentro da região de punch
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
workspace-tool-time-rift = Fenda temporal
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
workspace-tempo-automated-hint = A automação de andamento controla o andamento. As alterações definem o andamento do projeto, usado enquanto a automação está desligada.
