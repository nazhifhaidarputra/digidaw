## Startup

app-settings-reset-title = 설정을 초기화했습니다
app-settings-reset-message = { $file }의 설정을 읽지 못해({ $reason }) 기본값으로 되돌렸습니다. 원래 파일은 { $backup } 이름으로 남겨 두었습니다.

## Crash recovery

app-crash-recovery-unavailable = 비정상 종료 후 복구 기능을 쓸 수 없습니다
app-crash-discard-failed = 복구된 프로젝트를 버리지 못했습니다
app-crash-report-export-failed = 보고서를 내보내지 못했습니다
app-crash-report-saved = 보고서를 저장했습니다
app-crash-report-exported = 충돌 보고서를 { $path }(으)로 내보냈습니다
app-crash-report-exported-with-log = 충돌 보고서를 { $path }(으)로, 로그를 { $log }(으)로 내보냈습니다
app-crash-reports-delete-failed = 충돌 보고서를 삭제하지 못했습니다

## Timeline

app-timeline-loop-set-failed = 루프 구간을 설정하지 못했습니다
app-timeline-loop-clear-failed = 루프 구간을 지우지 못했습니다
app-timeline-punch-set-failed = 펀치 구간을 설정하지 못했습니다
app-timeline-punch-clear-failed = 펀치 구간을 지우지 못했습니다
app-timeline-rift-failed = 타임 리프트를 열지 못했습니다
app-timeline-cue-add-failed = 큐 마커를 추가하지 못했습니다
app-timeline-cue-remove-failed = 큐 마커를 제거하지 못했습니다
app-timeline-cue-edit-failed = 큐 마커를 편집하지 못했습니다
app-timeline-bounce-failed = 루프 구간을 바운스하지 못했습니다
app-timeline-bounced-title = 새 소스로 바운스했습니다
app-timeline-bounced-message = 루프 구간을 바운스한 오디오가 소스 목록에 추가되었습니다.

## Background work

app-job-cancelled = 백그라운드 작업 { $id }을(를) 취소했습니다.
app-job-failed = 백그라운드 작업 중 문제가 생겼습니다
app-blocking-timeout-title = 시간이 걸리고 있습니다
app-blocking-timeout-message = “{ $task }” 작업이 { $seconds }초가 지나도 끝나지 않았습니다. 백그라운드에서 계속 진행되니 다른 작업을 하셔도 됩니다.
app-blocking-cancelled = “{ $task }” 작업은 시작하기 전에 취소되었습니다.
app-blocking-failed = 문제가 생겼습니다

## Recording

app-recording-arm-failed = 트랙을 녹음 대기 상태로 만들지 못했습니다
app-recording-input-on-title = 오디오 입력을 켰습니다
app-recording-input-on-message = 오디오 입력이 꺼져 있어 자동으로 켰습니다. 입력 장치는 설정에서 바꿀 수 있습니다.
app-recording-nothing-title = 녹음할 트랙이 없습니다
app-recording-nothing-message = 먼저 녹음할 오디오 트랙이나 MIDI 트랙을 선택하세요.
app-recording-past-punch-message = 펀치 아웃 지점을 지나서 재생이 시작되었습니다. 재생 헤드를 그 앞으로 옮기거나 펀치 인/아웃을 꺼 주세요.
app-punch-no-region-title = 펀치 구간이 없습니다
app-punch-no-region-message = 타임라인 눈금자를 오른쪽 클릭해 펀치 인과 펀치 아웃 위치를 정하세요.
app-recording-save-failed = 녹음을 저장하지 못했습니다
app-recordings-save-failed = 녹음 파일을 저장하지 못했습니다

## Project

app-project-recover-failed = 프로젝트를 복구하지 못했습니다
app-project-audio-load-failed = 오디오를 불러오지 못했습니다
app-project-source-delete-failed = 오디오 소스를 삭제하지 못했습니다
app-project-source-replace-failed = 오디오 소스를 바꾸지 못했습니다
app-project-pattern-delete-failed = 패턴을 삭제하지 못했습니다
app-project-midi-import-failed = MIDI 파일을 가져오지 못했습니다
app-project-info-update-failed = 프로젝트 정보를 업데이트하지 못했습니다
app-project-undo-failed = 실행 취소하지 못했습니다
app-project-redo-failed = 다시 실행하지 못했습니다
app-project-refresh-failed = { $action }: 프로젝트를 새로 고치지 못했습니다
app-project-instrument-rename-failed = 악기 이름을 바꾸지 못했습니다
app-project-trim-failed = 오디오를 자르지 못했습니다
app-project-envelope-edit-failed = 파형 엔벨로프를 편집하지 못했습니다
app-project-saved-title = 프로젝트를 저장했습니다
app-project-saved-message = 프로젝트를 { $path }에 저장했습니다

## Automation targets

app-automation-missing-effect = 이펙트를 찾을 수 없음
app-automation-missing-instrument = 악기를 찾을 수 없음
app-automation-track = 트랙
app-automation-bus = 버스
app-automation-master = 마스터
app-automation-transport = 트랜스포트
app-automation-other-group = 기타

## Tracks

app-tracks-input-change-failed = 트랙 입력을 바꾸지 못했습니다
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

app-mixer-template-save-failed = 채널 템플릿을 저장하지 못했습니다
app-mixer-template-saved = 채널 템플릿을 { $path }에 저장했습니다
app-mixer-template-load-failed = 채널 템플릿을 불러오지 못했습니다
app-mixer-template-loaded = 채널 템플릿을 불러왔습니다
app-mixer-template-skipped = 쓸 수 없는 플러그인은 제외했습니다: { $plugins }
app-track-clone-failed = 트랙을 복제하지 못했습니다
app-track-cloned = 트랙을 복제했습니다
app-track-clone-skipped = 쓸 수 없는 플러그인은 제외했습니다: { $plugins }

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
app-update-ready = 다시 시작해서 업데이트
app-update-notification-title = 새 버전이 나왔습니다
app-update-notification-message = { -app-name } { $version } 버전이 나왔습니다. 위쪽의 "새 업데이트"를 눌러 설치하세요.
app-update-dialog-title = { $version } 버전으로 업데이트할까요?
app-update-dialog-message = { -app-name } { $version } 버전이 나왔습니다. 지금 쓰는 버전은 { $current }입니다. 업데이트를 내려받아 설치한 뒤 { -app-name } 앱을 다시 시작합니다.
app-update-dialog-install = 다운로드 및 설치
app-update-dialog-later = 나중에
app-update-dialog-release-page = 릴리스 페이지
app-update-dialog-installing = 업데이트를 설치하고 있습니다. 시스템에서 암호를 물어볼 수 있습니다.
app-update-dialog-ready = { -app-name } { $version } 버전이 준비되었습니다. 다시 시작하면 업데이트가 끝납니다.
app-update-dialog-restart = 지금 다시 시작
app-update-dialog-failed = 업데이트하지 못했습니다: { $reason }
app-update-dialog-unsupported = 이 { -app-name } 앱은 "{ $package }" 방식으로 설치되어 직접 업데이트할 수 없습니다. 설치했던 방법으로 업데이트하거나 릴리스 페이지에서 { $version } 버전을 내려받으세요.
app-update-error-status = 업데이트 서버가 상태 코드 { $status }을(를) 보냈습니다.
app-update-error-response = 업데이트 서버의 응답을 읽지 못했습니다.
app-update-error-no-package = 이 릴리스에는 "{ $package }" 패키지가 없습니다.
app-update-error-no-checksum = 이 릴리스에는 { $file }의 체크섬이 없습니다.
app-update-error-checksum = 체크섬이 맞지 않습니다. 내려받은 파일이 손상된 것 같습니다.
app-update-error-download-size = 다운로드가 중간에 끊겼습니다.
app-update-error-install = 설치 프로그램이 코드 { $code }을(를) 내고 종료되었습니다.
app-update-error-cancelled = 다운로드를 취소했습니다.
app-update-error-not-ready = 업데이트가 아직 설치되지 않았습니다.
app-update-error-restart = 새 버전을 시작할 수 없습니다: { $reason }
app-tracks-group-edit-failed = 트랙 그룹을 변경하지 못했습니다
app-tracks-clone-other-lanes-title = 클립은 원래 트랙에만 붙여넣을 수 있습니다
app-tracks-clone-other-lanes = 여러 트랙에서 복사한 클립은 같은 트랙에만 붙여넣을 수 있습니다. 그중 하나를 클릭한 뒤 다시 붙여넣으세요.
