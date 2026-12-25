## Export ranges

workspace-export-range-whole-song = 곡 전체
workspace-export-range-loop = 루프 구간

## Crash recovery

workspace-recovery-unclean-title = { -app-name }이(가) 제대로 종료되지 않았습니다
workspace-recovery-forced-title = { -app-name }이(가) 강제 종료되었습니다
workspace-recovery-reports-title = 충돌 보고서
workspace-recovery-reports-help = 충돌 보고서는 이 컴퓨터에만 저장됩니다. 버그를 신고할 때 보고서를 내보내 공유하세요.
workspace-recovery-nothing = 더 이상 복구할 것이 없습니다.
workspace-recovery-delete-reports = 보고서 삭제
workspace-recovery-auto-saved = 저장하지 않은 작업이 자동 저장되었습니다
workspace-recovery-saved-from = { $time }의 “{ $name }”
workspace-recovery-discard = 버리기
workspace-recovery-recover = 복구
workspace-recovery-export-report = 보고서 내보내기
workspace-recovery-export-dialog = 충돌 보고서 내보내기

## Recent projects

workspace-recent-read-failed = 최근 프로젝트를 읽을 수 없습니다
workspace-recent-empty = 최근 프로젝트 없음
workspace-recent-clear = 최근 항목 지우기
workspace-recent-clear-failed = 최근 프로젝트를 지울 수 없습니다
workspace-recent-missing-title = 프로젝트를 찾을 수 없음
workspace-recent-missing-message = “{ $name }”이(가) 더 이상 없습니다. 최근 항목에서 제거하시겠습니까?
workspace-recent-remove-failed = 최근 프로젝트에서 제거할 수 없습니다

## Unsaved changes

workspace-unsaved-title = 저장하지 않은 변경 사항
workspace-unsaved-message = 닫기 전에 “{ $name }”의 변경 사항을 저장하시겠습니까? 저장하지 않은 변경 사항은 사라집니다.
workspace-unsaved-discard = 저장 안 함

## Export panel

workspace-export-title = 프로젝트 내보내기
workspace-export-choose-directory = 먼저 내보낼 폴더를 선택하세요.
workspace-export-failed = 내보내기 실패
workspace-export-file-name = 파일 이름
workspace-export-location = 내보낼 위치
workspace-export-select-directory = 폴더 선택...
workspace-export-format = 형식
workspace-export-sample-rate = 샘플 레이트
workspace-export-bit-depth = 비트 심도 / 비트레이트
workspace-export-tail = 끝부분 처리
workspace-export-tail-cut = 나머지 자르기
workspace-export-tail-leave = 나머지 유지
workspace-export-tail-wrap = 나머지를 앞으로 감기
workspace-export-range = 범위
workspace-export-range-help = 루프 구간 내보내기는 곡 중간에서 시작합니다. 구간 전에 시작한 노트는 소리가 나지 않습니다.
workspace-export-range-help-midi = 루프 구간 내보내기는 루프 시작에서 시작합니다. 구간 경계를 넘는 노트는 경계에서 잘립니다.
workspace-export-midi-help = MIDI 트랙의 노트, 페달, 피치 벤드, CC, 템포를 저장합니다. 오디오 트랙은 제외됩니다.
workspace-export-open-folder = 내보낸 후 폴더 열기
workspace-export-rendering = 렌더링 중: { $percent }%
workspace-export-cancel = 내보내기 취소
workspace-export-start = 오디오 내보내기

## Files

workspace-file-type-project = Digidaw 프로젝트 (.dgdaw)
workspace-file-type-karbeat-project = Karbeat 프로젝트 (.karbeat)
workspace-file-type-channel-template = 채널 템플릿 (.effch)
workspace-file-type-audio = { $format } 오디오 (.{ $extension })
workspace-file-export = 내보내기
workspace-file-open-project = 프로젝트 열기
workspace-file-save-project = 프로젝트 저장
workspace-file-save-template = 채널 템플릿 저장
workspace-file-open-template = 채널 템플릿 불러오기
workspace-saving-project = 프로젝트 저장 중...
workspace-loading-project = 프로젝트 불러오는 중...
workspace-creating-project = 프로젝트 만드는 중...
workspace-untitled = 제목 없음
workspace-sample-folder-dialog = 샘플 폴더 추가
workspace-mixer-telemetry-unavailable = 믹서 측정 데이터를 사용할 수 없습니다
workspace-master-scope-unavailable = 마스터 출력 스코프를 사용할 수 없습니다
workspace-master-scope-waveform = 마스터 출력 파형입니다. 클릭하면 스펙트럼을 표시합니다.
workspace-master-scope-spectrum = 마스터 출력 스펙트럼입니다. 클릭하면 파형을 표시합니다.
workspace-loudness-unavailable = 라우드니스 미터를 사용할 수 없습니다
workspace-loudness-tooltip = 최종 믹스의 라우드니스와 피크입니다. M: 최근 400 ms, S: 최근 3초, I: 마지막 초기화 이후. 클릭하면 I와 피크를 초기화합니다.
workspace-loudness-peak = 피크

## Control panel

workspace-view-tracks = 트랙
workspace-view-piano-roll = 피아노 롤
workspace-view-mixer = 믹서
workspace-view-source = 소스
workspace-transport-play = 재생
workspace-transport-pause = 일시 정지
workspace-transport-stop = 정지
workspace-transport-loop = 루프
workspace-snap-to-grid = 그리드에 맞추기
workspace-follow-playhead = 재생 위치 따라가기
workspace-metronome = 메트로놈
workspace-count-in = { $bars ->
    [0] 녹음 전 카운트인: 끔
   *[other] 녹음 전 카운트인: { $bars }마디
}
workspace-punch = 펀치 인/아웃: 펀치 구간 안에서만 녹음
workspace-midi-keyboard = MIDI 건반
workspace-tool-pan-select = 이동/선택
workspace-tool-slice = 자르기
workspace-tool-cut = 잘라내기
workspace-tool-draw = 그리기
workspace-tool-move = 옮기기
workspace-tool-delete = 지우기
workspace-tool-range-select = 범위 선택
workspace-tool-select = 선택
workspace-tool-resize = 크기 조절
workspace-tool-time-rift = 타임 리프트
workspace-readout-signature = 박자
workspace-readout-bar = 마디
workspace-readout-beat = 박
workspace-readout-time = 시간
workspace-readout-count-in = 카운트인
workspace-dock-switch-view = 보기 전환
workspace-dock-pick-tool = 도구 선택
workspace-dock-more = 추가 컨트롤

## Tempo

workspace-tempo = 템포
workspace-tempo-automated-hint = 템포 오토메이션이 템포를 제어합니다. 변경하면 프로젝트 템포가 설정되며, 오토메이션이 꺼져 있는 동안 이 템포로 재생됩니다.
