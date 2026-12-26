## Startup

app-settings-reset-title = 설정 재설정됨
app-settings-reset-message = { $file }의 설정을 읽을 수 없습니다({ $reason }). 기본값을 사용하며, 이전 파일은 { $backup }(으)로 보관했습니다.

## Crash recovery

app-crash-recovery-unavailable = 비정상 종료 복구를 사용할 수 없습니다
app-crash-discard-failed = 복구된 프로젝트를 버릴 수 없습니다
app-crash-report-export-failed = 보고서를 내보낼 수 없습니다
app-crash-report-saved = 보고서 저장됨
app-crash-report-exported = 충돌 보고서를 { $path }(으)로 내보냈습니다
app-crash-report-exported-with-log = 충돌 보고서를 { $path }(으)로, 로그를 { $log }(으)로 내보냈습니다
app-crash-reports-delete-failed = 충돌 보고서를 삭제할 수 없습니다

## Timeline

app-timeline-loop-set-failed = 루프 구간을 설정할 수 없습니다
app-timeline-loop-clear-failed = 루프 구간을 지울 수 없습니다
app-timeline-punch-set-failed = 펀치 구간을 설정할 수 없습니다
app-timeline-punch-clear-failed = 펀치 구간을 지울 수 없습니다
app-timeline-rift-failed = 타임 리프트를 열 수 없습니다
app-timeline-cue-add-failed = 큐 마커를 추가할 수 없습니다
app-timeline-cue-remove-failed = 큐 마커를 제거할 수 없습니다
app-timeline-cue-edit-failed = 큐 마커를 편집할 수 없습니다
app-timeline-bounce-failed = 루프 구간을 바운스할 수 없습니다
app-timeline-bounced-title = 새 소스로 바운스됨
app-timeline-bounced-message = 루프 구간이 이제 소스 목록에 있습니다.

## Background work

app-job-cancelled = 백그라운드 작업 { $id }이(가) 취소되었습니다.
app-job-failed = 백그라운드 작업 실패
app-blocking-timeout-title = 작업 시간 초과
app-blocking-timeout-message = “{ $task }” 작업이 { $seconds }초 안에 끝나지 않아 해제되었습니다. 작업은 백그라운드에서 계속됩니다.
app-blocking-cancelled = “{ $task }” 작업이 시작되기 전에 취소되었습니다.
app-blocking-failed = 작업 실패

## Recording

app-recording-arm-failed = 트랙을 녹음 대기 상태로 만들 수 없습니다
app-recording-input-on-title = 오디오 입력 켜짐
app-recording-input-on-message = 오디오 입력이 꺼져 있어서 켰습니다. 입력 장치는 설정에서 바꿀 수 있습니다.
app-recording-nothing-title = 녹음할 대상 없음
app-recording-nothing-message = 녹음할 오디오 또는 MIDI 트랙을 선택하세요.
app-recording-past-punch-message = 펀치 아웃 이후에서 재생이 시작되었습니다. 재생 헤드를 그 앞으로 옮기거나 펀치 인/아웃을 끄세요.
app-punch-no-region-title = 펀치 구간 없음
app-punch-no-region-message = 타임라인 눈금자를 마우스 오른쪽 버튼으로 클릭해 녹음이 시작되고 끝나는 위치를 설정하세요.
app-recording-save-failed = 녹음을 저장할 수 없습니다
app-recordings-save-failed = 녹음들을 저장할 수 없습니다

## Project

app-project-recover-failed = 프로젝트를 복구할 수 없습니다
app-project-audio-load-failed = 오디오를 불러올 수 없습니다
app-project-source-delete-failed = 오디오 소스를 삭제할 수 없습니다
app-project-source-replace-failed = 오디오 소스를 바꿀 수 없습니다
app-project-pattern-delete-failed = 패턴을 삭제할 수 없습니다
app-project-midi-import-failed = MIDI 파일을 가져올 수 없습니다
app-project-info-update-failed = 프로젝트 정보를 업데이트할 수 없습니다
app-project-undo-failed = 실행 취소할 수 없습니다
app-project-redo-failed = 다시 실행할 수 없습니다
app-project-refresh-failed = { $action }: 프로젝트를 새로 고치지 못했습니다
app-project-instrument-rename-failed = 악기 이름을 바꿀 수 없습니다
app-project-trim-failed = 오디오를 자를 수 없습니다
app-project-envelope-edit-failed = 파형 엔벨로프를 편집할 수 없습니다
app-project-saved-title = 프로젝트 저장됨
app-project-saved-message = 프로젝트를 { $path }에 저장했습니다

## Automation targets

app-automation-missing-effect = 없는 이펙트
app-automation-missing-instrument = 없는 악기
app-automation-track = 트랙
app-automation-bus = 버스
app-automation-master = 마스터
app-automation-transport = 트랜스포트
app-automation-other-group = 기타

## Tracks

app-tracks-input-change-failed = 트랙 입력을 바꿀 수 없습니다
app-tracks-samples-audio-only = 오디오 샘플은 오디오 트랙에만 놓을 수 있습니다
app-tracks-move-type-mismatch = { $source ->
    [audio] 오디오
    [midi] MIDI
   *[automation] 오토메이션
} 클립은 { $target ->
    [audio] 오디오
    [midi] MIDI
   *[automation] 오토메이션
} 트랙으로 옮길 수 없습니다

## Mixer channel templates

app-mixer-template-save-failed = 채널 템플릿을 저장할 수 없습니다
app-mixer-template-saved = 채널 템플릿을 { $path }에 저장했습니다
app-mixer-template-load-failed = 채널 템플릿을 불러올 수 없습니다
app-mixer-template-loaded = 채널 템플릿을 불러왔습니다
app-mixer-template-skipped = 사용할 수 없는 플러그인을 건너뛰었습니다: { $plugins }
app-track-clone-failed = 트랙을 복제할 수 없습니다
app-track-cloned = 트랙을 복제했습니다
app-track-clone-skipped = 사용할 수 없는 플러그인을 건너뛰었습니다: { $plugins }

## Menu bar

app-menu-project = 프로젝트
app-menu-new-project = 새 프로젝트
app-menu-open-project = 프로젝트 열기
app-menu-open-recent = 최근 항목 열기
app-menu-save-project = 프로젝트 저장
app-menu-save-as = 다른 이름으로 저장...
app-menu-import = 가져오기…
app-menu-import-audio = 오디오 가져오기
app-menu-import-midi = MIDI 가져오기
app-menu-export-project = 프로젝트 내보내기
app-menu-settings = 설정
app-menu-quit = { -app-name } 종료
app-menu-edit = 편집
app-menu-undo = 실행 취소
app-menu-redo = 다시 실행
app-menu-view = 보기
app-menu-zoom-in = 확대
app-menu-zoom-out = 축소

## Updates

app-update-available = 새 업데이트 { $version }
app-update-downloading = 업데이트 다운로드 중… { $percent }%
app-update-installing = 업데이트 설치 중…
app-update-ready = 다시 시작하여 업데이트
app-update-notification-title = 업데이트 사용 가능
app-update-notification-message = { -app-name } { $version }을(를) 사용할 수 있습니다. 위쪽의 "새 업데이트"를 클릭하여 설치하세요.
app-update-dialog-title = { $version }(으)로 업데이트할까요?
app-update-dialog-message = { -app-name } { $version }을(를) 사용할 수 있습니다. 현재 버전은 { $current }입니다. 업데이트를 다운로드하여 설치한 다음 { -app-name }이(가) 다시 시작됩니다.
app-update-dialog-install = 다운로드 및 설치
app-update-dialog-later = 나중에
app-update-dialog-release-page = 릴리스 페이지
app-update-dialog-installing = 업데이트를 설치하는 중입니다. 시스템에서 암호를 물을 수 있습니다.
app-update-dialog-ready = { -app-name } { $version } 준비가 끝났습니다. 지금 다시 시작하여 업데이트를 완료하세요.
app-update-dialog-restart = 지금 다시 시작
app-update-dialog-failed = 업데이트 실패: { $reason }
app-update-dialog-unsupported = 이 { -app-name }은(는) "{ $package }"(으)로 설치되어 스스로 업데이트할 수 없습니다. 설치한 방법과 같은 방법으로 업데이트하거나 릴리스 페이지에서 { $version }을(를) 다운로드하세요.
app-update-error-status = 업데이트 서버가 상태 { $status }(으)로 응답했습니다.
app-update-error-response = 업데이트 서버가 읽을 수 없는 응답을 보냈습니다.
app-update-error-no-package = 이 릴리스에는 "{ $package }" 패키지가 없습니다.
app-update-error-no-checksum = 이 릴리스에는 { $file }의 체크섬이 없습니다.
app-update-error-checksum = 다운로드한 파일이 손상되었습니다. 체크섬이 일치하지 않습니다.
app-update-error-download-size = 전체 파일을 받기 전에 다운로드가 끝났습니다.
app-update-error-install = 설치 프로그램이 종료 코드 { $code }(으)로 중지되었습니다.
app-update-error-cancelled = 다운로드가 취소되었습니다.
app-update-error-not-ready = 업데이트가 아직 설치되지 않았습니다.
app-update-error-restart = 새 버전을 시작할 수 없습니다: { $reason }
app-tracks-group-edit-failed = 트랙 그룹을 변경할 수 없습니다
app-tracks-clone-other-lanes-title = 클립은 원래 트랙에만 놓을 수 있습니다
app-tracks-clone-other-lanes = 이 클립들은 여러 트랙에서 복사되어 같은 트랙에만 붙여넣을 수 있습니다. 그중 한 트랙을 클릭한 후 다시 붙여넣으세요.
