## Startup

app-settings-reset-title = Definições repostas
app-settings-reset-message = Não foi possível ler as definições de { $file } ({ $reason }), por isso voltámos às predefinidas. O ficheiro antigo continua guardado como { $backup }.

## Crash recovery

app-crash-recovery-unavailable = A recuperação após falha não está disponível
app-crash-discard-failed = Não foi possível descartar o projeto recuperado
app-crash-report-export-failed = Não foi possível exportar o relatório
app-crash-report-saved = Relatório guardado
app-crash-report-exported = Relatório de falha exportado para { $path }
app-crash-report-exported-with-log = Relatório de falha exportado para { $path }, com o registo em { $log }
app-crash-reports-delete-failed = Não foi possível eliminar os relatórios de falha

## Timeline

app-timeline-loop-set-failed = Não foi possível definir a região de loop
app-timeline-loop-clear-failed = Não foi possível limpar a região de loop
app-timeline-punch-set-failed = Não foi possível definir a região de punch
app-timeline-punch-clear-failed = Não foi possível limpar a região de punch
app-timeline-rift-failed = Não foi possível abrir o Time Rift
app-timeline-cue-add-failed = Não foi possível adicionar o marcador
app-timeline-cue-remove-failed = Não foi possível remover o marcador
app-timeline-cue-edit-failed = Não foi possível editar o marcador
app-timeline-bounce-failed = Não foi possível renderizar a região de loop
app-timeline-bounced-title = Loop renderizado
app-timeline-bounced-message = A região de loop já está na lista de fontes.

## Background work

app-job-cancelled = A tarefa em segundo plano { $id } foi cancelada.
app-job-failed = Uma tarefa em segundo plano falhou
app-blocking-timeout-title = Está a demorar mais do que o previsto
app-blocking-timeout-message = «{ $task }» não terminou em { $seconds } s e continua em segundo plano. Entretanto, pode continuar a trabalhar.
app-blocking-cancelled = «{ $task }» foi cancelado antes de começar.
app-blocking-failed = Algo correu mal

## Recording

app-recording-arm-failed = Não foi possível armar a faixa
app-recording-input-on-title = Entrada de áudio ligada
app-recording-input-on-message = A entrada de áudio estava desligada, por isso ligámo-la. Pode mudar de dispositivo nas Definições.
app-recording-nothing-title = Não há nenhuma faixa para gravar
app-recording-nothing-message = Selecione primeiro uma faixa de áudio ou MIDI.
app-recording-past-punch-message = A reprodução começou depois do punch out. Leve a cabeça de leitura para antes desse ponto ou desligue o punch in/out.
app-punch-no-region-title = Ainda não há região de punch
app-punch-no-region-message = Clique com o botão direito na régua da linha temporal para marcar o punch in e o punch out.
app-recording-save-failed = Não foi possível guardar a gravação
app-recordings-save-failed = Não foi possível guardar as gravações

## Project

app-project-recover-failed = Não foi possível recuperar o projeto
app-project-audio-load-failed = Não foi possível carregar o áudio
app-project-source-delete-failed = Não foi possível eliminar a fonte de áudio
app-project-source-replace-failed = Não foi possível substituir a fonte de áudio
app-project-pattern-delete-failed = Não foi possível eliminar o padrão
app-project-midi-import-failed = Não foi possível importar o ficheiro MIDI
app-project-info-update-failed = Não foi possível atualizar as informações do projeto
app-project-undo-failed = Não foi possível anular
app-project-redo-failed = Não foi possível refazer
app-project-refresh-failed = { $action }: não foi possível atualizar o projeto
app-project-instrument-rename-failed = Não foi possível mudar o nome do instrumento
app-project-trim-failed = Não foi possível aparar o áudio
app-project-envelope-edit-failed = Não foi possível editar o envelope da forma de onda
app-project-saved-title = Projeto guardado
app-project-saved-message = Projeto guardado em { $path }

## Automation targets

app-automation-missing-effect = Efeito em falta
app-automation-missing-instrument = Instrumento em falta
app-automation-track = Faixa
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transporte
app-automation-other-group = Outros

## Tracks

app-tracks-input-change-failed = Não foi possível alterar a entrada da faixa
app-tracks-samples-audio-only = Só pode largar samples em faixas de áudio
app-tracks-move-type-mismatch = Não é possível mover { $count ->
    [one] um clip
   *[other] clips
} de { $source ->
    [audio] áudio
    [midi] MIDI
   *[automation] automação
} para uma faixa de { $target ->
    [audio] áudio
    [midi] MIDI
   *[automation] automação
}

## Mixer channel templates

app-mixer-template-save-failed = Não foi possível guardar o modelo de canal
app-mixer-template-saved = Modelo de canal guardado em { $path }
app-mixer-template-load-failed = Não foi possível carregar o modelo de canal
app-mixer-template-loaded = Modelo de canal carregado
app-mixer-template-skipped = Alguns plugins não estão disponíveis e foram ignorados: { $plugins }
app-track-clone-failed = Não foi possível duplicar a faixa
app-track-cloned = Faixa duplicada
app-track-clone-skipped = Alguns plugins não estão disponíveis e foram ignorados: { $plugins }

## Menu bar

app-menu-project = Projeto
app-menu-new-project = Novo projeto
app-menu-open-project = Abrir projeto
app-menu-open-recent = Abrir recente
app-menu-save-project = Guardar projeto
app-menu-save-as = Guardar como...
app-menu-import = Importar…
app-menu-import-audio = Importar áudio
app-menu-import-midi = Importar MIDI
app-menu-export-project = Exportar projeto
app-menu-settings = Definições
app-menu-quit = Sair do { -app-name }
app-menu-edit = Editar
app-menu-undo = Anular
app-menu-redo = Refazer
app-menu-view = Ver
app-menu-zoom-in = Ampliar
app-menu-zoom-out = Reduzir

## Updates

app-update-available = Nova atualização { $version }
app-update-downloading = A transferir a atualização… { $percent }%
app-update-installing = A instalar a atualização…
app-update-ready = Reiniciar para atualizar
app-update-notification-title = Atualização disponível
app-update-notification-message = O { -app-name } { $version } já chegou. Clique em «Nova atualização», no topo, para o instalar.
app-update-dialog-title = Atualizar para { $version }?
app-update-dialog-message = O { -app-name } { $version } já está disponível e está a usar a versão { $current }. Depois de transferir e instalar a atualização, o { -app-name } reinicia.
app-update-dialog-install = Transferir e instalar
app-update-dialog-later = Mais tarde
app-update-dialog-release-page = Página da versão
app-update-dialog-installing = A instalar a atualização. O sistema pode pedir-lhe a palavra-passe.
app-update-dialog-ready = O { -app-name } { $version } está pronto. Reinicie para concluir a atualização.
app-update-dialog-restart = Reiniciar agora
app-update-dialog-failed = Não foi possível atualizar: { $reason }
app-update-dialog-unsupported = Este { -app-name } foi instalado como «{ $package }» e não consegue atualizar-se sozinho. Atualize-o da mesma forma que o instalou ou transfira a { $version } na página da versão.
app-update-error-status = O servidor de atualizações respondeu com o estado { $status }.
app-update-error-response = Não foi possível ler a resposta do servidor de atualizações.
app-update-error-no-package = Esta versão não tem um pacote «{ $package }».
app-update-error-no-checksum = Esta versão não traz a soma de verificação de { $file }.
app-update-error-checksum = A soma de verificação não bate certo: o ficheiro transferido está danificado.
app-update-error-download-size = A transferência parou antes de chegar ao fim.
app-update-error-install = O instalador parou com o código { $code }.
app-update-error-cancelled = Cancelou a transferência.
app-update-error-not-ready = A atualização ainda não foi instalada.
app-update-error-restart = Não foi possível iniciar a nova versão: { $reason }
app-tracks-group-edit-failed = Não foi possível alterar o grupo de faixas
app-tracks-clone-other-lanes-title = Estes clips só cabem nas suas faixas
app-tracks-clone-other-lanes = Copiou estes clips de várias faixas, por isso só os pode colar nessas mesmas faixas. Clique numa delas e cole de novo.
