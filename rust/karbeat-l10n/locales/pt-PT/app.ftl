## Startup

app-settings-reset-title = Definições repostas
app-settings-reset-message = Não foi possível ler as definições em { $file } ({ $reason }). São usados os valores predefinidos; o ficheiro antigo foi mantido como { $backup }.

## Crash recovery

app-crash-recovery-unavailable = A recuperação após falha não está disponível
app-crash-discard-failed = Não foi possível descartar o projeto recuperado
app-crash-report-export-failed = Não foi possível exportar o relatório
app-crash-report-saved = Relatório guardado
app-crash-report-exported = Relatório de falha exportado para { $path }
app-crash-report-exported-with-log = Relatório de falha exportado para { $path }, com o registo em { $log }
app-crash-reports-delete-failed = Não foi possível eliminar os relatórios de falha

## Timeline

app-timeline-loop-set-failed = Não foi possível definir a região de ciclo
app-timeline-loop-clear-failed = Não foi possível limpar a região de ciclo
app-timeline-punch-set-failed = Não foi possível definir a região de punch
app-timeline-punch-clear-failed = Não foi possível limpar a região de punch
app-timeline-rift-failed = Não foi possível abrir a fenda temporal
app-timeline-cue-add-failed = Não foi possível adicionar o marcador
app-timeline-cue-remove-failed = Não foi possível remover o marcador
app-timeline-cue-edit-failed = Não foi possível editar o marcador
app-timeline-bounce-failed = Não foi possível renderizar a região de ciclo
app-timeline-bounced-title = Renderizado para uma nova fonte
app-timeline-bounced-message = A região de ciclo está agora na lista de fontes.

## Background work

app-job-cancelled = A tarefa em segundo plano { $id } foi cancelada.
app-job-failed = A tarefa em segundo plano falhou
app-blocking-timeout-title = A operação excedeu o tempo limite
app-blocking-timeout-message = «{ $task }» não terminou em { $seconds } s e foi libertado; continua em segundo plano.
app-blocking-cancelled = «{ $task }» foi cancelado antes de começar.
app-blocking-failed = A operação falhou

## Recording

app-recording-arm-failed = Não foi possível armar a faixa
app-recording-input-on-title = Entrada de áudio ligada
app-recording-input-on-message = A entrada de áudio estava desligada, por isso foi ligada. Altere o dispositivo de entrada nas Definições.
app-recording-nothing-title = Nada para gravar
app-recording-nothing-message = Selecione uma faixa de áudio ou MIDI onde gravar.
app-recording-past-punch-message = A reprodução começou depois do punch out. Mova o cursor de reprodução para antes desse ponto ou desligue o punch in/out.
app-punch-no-region-title = Sem região de punch
app-punch-no-region-message = Clique com o botão direito na régua da linha temporal para definir onde a gravação começa e termina.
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
app-project-refresh-failed = { $action }: falha ao atualizar o projeto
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
app-tracks-samples-audio-only = As amostras de áudio só podem ser largadas em faixas de áudio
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
app-mixer-template-skipped = Plugins indisponíveis ignorados: { $plugins }
app-track-clone-failed = Não foi possível clonar a faixa
app-track-cloned = Faixa clonada
app-track-clone-skipped = Plugins indisponíveis ignorados: { $plugins }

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
app-update-notification-message = O { -app-name } { $version } está disponível. Clique em «Nova atualização» no topo para a instalar.
app-update-dialog-title = Atualizar para { $version }?
app-update-dialog-message = O { -app-name } { $version } está disponível; esta cópia é a versão { $current }. A atualização é transferida e instalada e depois o { -app-name } reinicia.
app-update-dialog-install = Transferir e instalar
app-update-dialog-later = Mais tarde
app-update-dialog-release-page = Página da versão
app-update-dialog-installing = A instalar a atualização. O sistema pode pedir a sua palavra-passe.
app-update-dialog-ready = O { -app-name } { $version } está pronto. Reinicie agora para concluir a atualização.
app-update-dialog-restart = Reiniciar agora
app-update-dialog-failed = A atualização falhou: { $reason }
app-update-dialog-unsupported = Esta cópia do { -app-name } foi instalada como «{ $package }» e não se consegue atualizar sozinha. Atualize-a da mesma forma que a instalou ou transfira a { $version } a partir da página da versão.
app-update-error-status = O servidor de atualizações respondeu com o estado { $status }.
app-update-error-response = O servidor de atualizações enviou uma resposta que não foi possível ler.
app-update-error-no-package = A versão não tem um pacote «{ $package }».
app-update-error-no-checksum = A versão não tem soma de verificação para { $file }.
app-update-error-checksum = O ficheiro transferido está danificado: a soma de verificação não corresponde.
app-update-error-download-size = A transferência terminou antes de o ficheiro completo chegar.
app-update-error-install = O instalador parou com o código de saída { $code }.
app-update-error-cancelled = A transferência foi cancelada.
app-update-error-not-ready = A atualização ainda não está instalada.
app-update-error-restart = Não foi possível iniciar a nova versão: { $reason }
app-tracks-group-edit-failed = Não foi possível alterar o grupo de faixas
app-tracks-clone-other-lanes-title = Os clips ficam nas suas próprias faixas
app-tracks-clone-other-lanes = Estes clips foram copiados de várias faixas, por isso só podem ser colados nessas mesmas faixas. Clique numa delas e cole novamente.
