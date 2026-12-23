source-could-not-select-audio = Não foi possível selecionar o áudio
source-loading-audio = A carregar áudio...
source-could-not-select-midi = Não foi possível selecionar um ficheiro MIDI
source-importing-midi = A importar MIDI...
source-midi-imported-title = Ficheiro MIDI importado
source-midi-imported = { $tracks ->
    [one] Adicionada 1 pista de sampler
   *[other] Adicionadas { $tracks } pistas de sampler
} com { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}.
source-midi-imported-with-tempo = { $tracks ->
    [one] Adicionada 1 pista de sampler
   *[other] Adicionadas { $tracks } pistas de sampler
} com { $notes ->
    [one] 1 nota
   *[other] { $notes } notas
}. O ficheiro está a { $bpm } BPM; o tempo do projeto não é alterado.
source-rename = Mudar o nome de { $plugin }
source-instrument-name = Nome do instrumento
source-empty-shows = Se vazio, mostra { $plugin }
source-rename-pattern = Mudar o nome do padrão
source-new-pattern-name = Novo nome do padrão
source-delete-audio-source = Eliminar a fonte de áudio?
source-delete-pattern = Eliminar o padrão?
source-error = Erro: { $error }
source-preview = Pré-ouvir
source-stop = Parar
source-trim-start-s = Corte inicial (s)
source-trim-end-s = Corte final (s)
source-reset-trim = Repor corte
source-attack = Ataque { $time }
source-decay = Decaimento { $time }
source-sustain = Sustentação { $sustain }%
source-release = Libertação { $time }
source-loop-crossfade = Crossfade do ciclo { $time }
source-points = Pontos { $count }
source-audio-edit = Edição de áudio
source-pitch = Tom
source-fine = Fino
source-keep-the-voice-character-when = Manter o carácter da voz ao alterar o tom
source-tempo = Andamento
source-detect-tempo = Detetar andamento
source-tempo-range-hint = Escolhe o intervalo de BPM a procurar.
source-set-tempo = Definir andamento
source-set-tempo-hint = Escreva o andamento a que o áudio foi gravado. Substitui o andamento e as batidas detetados.
source-tempo-invalid = Introduza um andamento de 20 a 400 BPM
source-replace-audio = Substituir áudio
source-fit-to-tempo = Ajustar ao andamento
source-beat-by-beat = Tempo a tempo
source-put-in-timeline = Colocar na linha temporal
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Duração
source-duration-value = { $seconds } s
source-path = Caminho
source-trim-start = Cortar início
source-trim-end = Cortar fim
source-plays-seconds = Reproduz { $seconds } s
source-mode-resampled = Reamostrado
source-mode-stretch = Esticado
source-mode-default-hint = Toca à sua própria velocidade
source-mode-resampled-hint = Segue o andamento e o tom muda com ele
source-mode-stretch-hint = Segue o andamento e mantém o tom
source-normalize = Normalizar
source-invert = Inverter fase
source-reverse = Inverter
source-realtime = Tempo real
source-realtime-on-hint = O tom e o andamento passam por um esticador em tempo real; desligue para os renderizar offline com qualidade máxima
source-realtime-off-hint = O tom e o andamento são renderizados offline; ligue para os esticar durante a reprodução
source-formants = Formantes
source-tempo-detected = { $bpm } BPM · { $steady }% estável
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Andamento desconhecido
source-rendering = A renderizar…
source-fitted-beats = Ajustado tempo a tempo
source-fitted-tempo = Ajustado ao andamento do projeto
source-follows-tempo-live = Segue o andamento do projeto em tempo real
source-warp-needs-tempo = Detete primeiro o andamento
source-warp-needs-offline = O ajuste tempo a tempo requer esticamento offline
source-warp-hint = Esticar tempo a tempo para que cada tempo caia na grelha
source-delete-clip-count = { $count ->
    [0] Nenhum clip da linha temporal o utiliza.
    [one] 1 clip que o reproduz será removido da linha temporal.
   *[other] { $count } clips que o reproduzem serão removidos da linha temporal.
}
source-delete-removed = «{ $name }» será removido do projeto. { $clips }
source-delete-audio-kept = O ficheiro de áudio no disco não é eliminado e pode anular esta ação.
source-delete-undo = Pode anular esta ação.
source-instruments-generators = Instrumentos / Geradores
source-instruments = Instrumentos
source-no-instruments = Não há instrumentos.
source-audio-clips = Clips de áudio
source-no-audio-files = Não há ficheiros de áudio.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Erro ao carregar as fontes de áudio: { $error }
source-patterns = Padrões
source-no-patterns = Não há padrões.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Escolher um ficheiro de áudio
source-choose-midi = Escolher um ficheiro MIDI
