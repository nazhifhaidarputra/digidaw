source-could-not-select-audio = Não foi possível selecionar o áudio
source-loading-audio = A carregar áudio...
source-could-not-select-midi = Não foi possível selecionar um ficheiro MIDI
source-importing-midi = A importar MIDI...
source-midi-imported-title = Ficheiro MIDI importado
source-midi-imported = { $tracks ->
    [one] Adicionada 1 faixa de sampler
   *[other] Adicionadas { $tracks } faixas de sampler
} com { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}.
source-midi-imported-with-tempo = { $tracks ->
    [one] Adicionada 1 faixa de sampler
   *[other] Adicionadas { $tracks } faixas de sampler
} com { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}. O ficheiro está a { $bpm } BPM, mas o andamento do seu projeto não mudou.
source-rename = Mudar o nome de { $plugin }
source-instrument-name = Nome do instrumento
source-empty-shows = Deixe vazio para mostrar { $plugin }
source-rename-pattern = Mudar o nome do padrão
source-new-pattern-name = Novo nome do padrão
source-delete-audio-source = Eliminar a fonte de áudio?
source-delete-pattern = Eliminar o padrão?
source-error = Erro: { $error }
source-preview = Ouvir
source-stop = Parar
source-trim-start-s = Corte inicial (s)
source-trim-end-s = Corte final (s)
source-reset-trim = Repor corte
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain }%
source-release = Release { $time }
source-loop-crossfade = Crossfade do loop { $time }
source-points = Pontos { $count }
source-audio-edit = Edição de áudio
source-pitch = Tom
source-fine = Ajuste fino
source-keep-the-voice-character-when = Manter a voz natural ao mudar o tom
source-tempo = Andamento
source-detect-tempo = Detetar andamento
source-tempo-range-hint = Escolha em que intervalo de BPM procurar.
source-set-tempo = Definir andamento
source-set-tempo-hint = Escreva o andamento da gravação. Substitui o andamento e os tempos detetados.
source-tempo-invalid = Escreva um andamento entre 20 e 400 BPM
source-replace-audio = Substituir áudio
source-fit-to-tempo = Ajustar ao andamento
source-beat-by-beat = Tempo a tempo
source-put-in-timeline = Colocar na linha temporal
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Duração
source-duration-value = { $seconds } s
source-path = Localização
source-trim-start = Cortar início
source-trim-end = Cortar fim
source-plays-seconds = Reproduz { $seconds } s
source-mode-resampled = Reamostrado
source-mode-stretch = Esticado
source-mode-default-hint = Toca à velocidade original
source-mode-resampled-hint = Segue o andamento e o tom também muda
source-mode-stretch-hint = Segue o andamento sem mudar o tom
source-normalize = Normalizar
source-invert = Inverter fase
source-reverse = Tocar ao contrário
source-realtime = Tempo real
source-realtime-on-hint = O tom e o andamento mudam durante a reprodução. Desligue para os renderizar antes, com a qualidade máxima.
source-realtime-off-hint = O tom e o andamento são renderizados antes, com a qualidade máxima. Ligue para os mudar durante a reprodução.
source-formants = Formantes
source-tempo-detected = { $bpm } BPM · { $steady }% estável
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Andamento desconhecido
source-rendering = A renderizar…
source-fitted-beats = Ajustado tempo a tempo
source-fitted-tempo = Ajustado ao andamento do projeto
source-follows-tempo-live = Segue o andamento do projeto em tempo real
source-warp-needs-tempo = Detete primeiro o andamento
source-warp-needs-offline = Desligue Tempo real para ajustar tempo a tempo
source-warp-hint = Estica o áudio para que cada tempo caia na grelha
source-delete-clip-count = { $count ->
    [0] Nenhum clip da linha temporal o usa.
    [one] 1 clip que o usa também sai da linha temporal.
   *[other] { $count } clips que o usam também saem da linha temporal.
}
source-delete-removed = «{ $name }» será removido do projeto. { $clips }
source-delete-audio-kept = O ficheiro de áudio continua no disco e pode anular esta ação.
source-delete-undo = Pode anular esta ação.
source-instruments-generators = Instrumentos / Geradores
source-instruments = Instrumentos
source-no-instruments = Ainda não há instrumentos.
source-audio-clips = Clips de áudio
source-no-audio-files = Ainda não há ficheiros de áudio.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Não foi possível carregar as fontes de áudio: { $error }
source-patterns = Padrões
source-no-patterns = Ainda não há padrões.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Escolher um ficheiro de áudio
source-choose-midi = Escolher um ficheiro MIDI
