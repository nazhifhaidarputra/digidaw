## Language

settings-language-title = 언어
settings-language-field = 앱 언어
settings-language-system = 시스템 기본값 ({ $language })
settings-language-help = 메뉴, 대화 상자, 메시지의 언어가 바뀝니다. 플러그인 파라미터 이름은 그대로입니다.
settings-language-change-title = 언어를 바꿀까요?
settings-language-change-warning = 앱 언어를 바꾸려고 합니다. 낯선 언어 속에서 길을 잃지 않도록 이 메뉴가 어디 있는지 기억해 두세요. 정말 바꿀까요?
settings-language-change-confirm = 언어 바꾸기
settings-language-change-failed = 언어를 바꾸지 못했습니다
settings-language-load-failed = 언어 설정을 불러오지 못했습니다

## Settings screen

settings-title = 설정
settings-close = 설정 닫기
settings-page-placeholder = 아직 준비 중인 페이지입니다.
settings-menu-general = 일반
settings-menu-general-description = 실행 취소 기록, 자동 저장, 폴더 등 기본 설정입니다.
settings-menu-host-devices = 호스트 및 장치
settings-menu-host-devices-description = 오디오 호스트, 재생 및 녹음 장치, MIDI 컨트롤러를 선택합니다.
settings-menu-project = 프로젝트
settings-menu-project-description = 이 프로젝트와 함께 저장되는 정보를 편집합니다.
settings-menu-appearance = 모양
settings-menu-appearance-description = 테마, 색상, 배경, 글꼴을 바꿉니다.
settings-menu-audio = 오디오
settings-menu-audio-description = DSP 샘플 레이트와 블록 크기, 메트로놈 소리를 설정합니다.
settings-menu-key-bindings = 단축키
settings-menu-key-bindings-description = 키보드 단축키를 보고 바꿉니다.
settings-menu-plugins = 플러그인
settings-menu-plugins-description = 서드파티 플러그인을 찾고, 검사할 폴더를 정합니다.
settings-menu-logs = 로그
settings-menu-logs-description = 최근 로그를 보고, 무엇을 기록할지 정합니다.
settings-menu-info = 정보
settings-menu-info-description = 앱 버전을 확인하고, 캐시를 지우거나 버그를 제보합니다.

## General

settings-general-history-limit = 실행 취소 기록 한도
settings-general-history-entries = { $count }개
settings-general-history-help = 한도가 낮을수록 메모리를 덜 씁니다. 한도를 줄이면 오래된 기록부터 바로 지워지고, 사용 안 함을 선택하면 실행 취소와 다시 실행 기록이 모두 지워집니다.
settings-general-auto-save = 자동 저장
settings-general-auto-save-enable = 자동 저장 사용
settings-general-auto-save-interval = 자동 저장 간격
settings-general-auto-save-help = 저장하지 않은 변경 사항을 복구용 사본으로 남깁니다. 프로젝트 파일은 절대 덮어쓰지 않습니다. 앱이 비정상 종료되면 다음에 { -app-name } 앱을 열 때 복구할 수 있습니다.
settings-general-interval-seconds = { $count }초
settings-general-interval-minutes = { $count }분
settings-general-folders = 폴더
settings-general-project-folder = 기본 프로젝트 폴더
settings-general-project-folder-unset = 정해진 폴더가 없습니다. 열거나 저장할 때 시스템이 고른 위치에서 시작합니다.
settings-general-project-folder-choose = 기본 프로젝트 폴더 선택
settings-general-export-folder = 기본 내보내기 폴더
settings-general-export-folder-unset = 정해진 폴더가 없습니다. 내보낼 때마다 폴더를 선택합니다.
settings-general-export-folder-choose = 기본 내보내기 폴더 선택
settings-general-folder-missing = 폴더가 없어져서 더 이상 사용하지 않습니다.
settings-general-recent-projects = 최근 프로젝트
settings-general-recent-projects-show = 최근 프로젝트 표시
settings-general-recent-projects-help = 최근에 연 프로젝트를 프로젝트 메뉴의 최근 항목 열기에 보여 줍니다. 숨겨도 목록은 지워지지 않습니다.
settings-general-load-failed = 설정을 불러오지 못했습니다
settings-general-history-apply-failed = 기록 한도를 적용하지 못했습니다
settings-general-history-update-failed = 기록 한도를 업데이트하지 못했습니다
settings-general-history-not-saved = 기록 한도는 바뀌었지만 저장하지 못했습니다
settings-general-auto-save-load-failed = 자동 저장 설정을 불러오지 못했습니다
settings-general-auto-save-apply-failed = 자동 저장 설정을 적용하지 못했습니다
settings-general-auto-save-update-failed = 자동 저장을 업데이트하지 못했습니다
settings-general-auto-save-not-saved = 자동 저장 설정은 바뀌었지만 저장하지 못했습니다
settings-general-folder-choose-failed = 폴더를 선택하지 못했습니다
settings-general-folder-save-failed = 폴더를 저장하지 못했습니다
settings-general-recent-projects-save-failed = 최근 프로젝트 설정을 저장하지 못했습니다

## Audio

settings-audio-description = 앱 내부의 오디오 처리 설정입니다. 아래의 장치 스트림은 확인용이며, 값이 서로 달라도 괜찮습니다.
settings-audio-sample-rate = DSP 샘플 레이트
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP 블록 크기
settings-audio-frames = { $count } 프레임
settings-audio-block-latency = DSP 블록 하나는 약 { $milliseconds } ms입니다. 블록이 작으면 지연은 줄지만 CPU 부담이 커집니다.
settings-audio-applying = 적용 중…
settings-audio-revert = 되돌리기
settings-audio-metronome = 메트로놈 소리
settings-audio-metronome-default = 기본 클릭
settings-audio-metronome-choose = 소리 선택
settings-audio-metronome-use-default = 기본값 사용
settings-audio-metronome-help = 선택한 소리는 마디의 첫 박에서 한 옥타브 높게, 나머지 박에서는 그대로 납니다. 다음 박이 시작되면 앞의 소리는 멈춥니다.
settings-audio-device-stream = 장치 스트림 (읽기 전용)
settings-audio-device-stream-starting = 장치 스트림을 시작하는 중…
settings-audio-device-output = 출력: { $device }
settings-audio-device-sample-rate = 장치 샘플 레이트: { $value } Hz
settings-audio-device-buffer = 장치 콜백 버퍼: { $count } 프레임
settings-audio-device-channels = 채널: { $count }
settings-audio-reset-title = DSP 설정을 초기화했습니다
settings-audio-reset-message = 저장된 DSP 값을 지원하지 않아 기본값으로 되돌렸습니다.
settings-audio-initialize-failed = DSP 설정을 초기화하지 못했습니다
settings-audio-apply-failed = DSP 설정을 적용하지 못했습니다
settings-audio-not-saved = DSP 설정은 바뀌었지만 저장하지 못했습니다

## Host & Devices

settings-host-description = 소리를 재생할 장치와 오디오 트랙을 녹음할 장치를 선택합니다.
settings-host-audio-host = 오디오 호스트
settings-host-system-default = 시스템 기본값
settings-host-output-device = 출력 장치
settings-host-system-default-output = 시스템 기본 출력
settings-host-current-default = { $device } (현재 기본값)
settings-host-audio-input = 오디오 입력
settings-host-input-enable = 오디오 입력 사용
settings-host-input-help = 오디오 트랙에서 입력 장치의 소리를 녹음하고 모니터링할 수 있습니다. 트랙을 녹음 대기로 바꾸면 자동으로 켜집니다.
settings-host-input-device = 입력 장치
settings-host-system-default-input = 시스템 기본 입력
settings-host-input-retry = 입력 장치 다시 찾기
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels }채널
settings-host-retry = 장치 다시 찾기
settings-host-fallback-active = { $reason } 지금은 시스템 기본 출력으로 재생합니다.
settings-host-active-stream = 사용 중인 장치 스트림
settings-host-active-stream-summary = { $rate } Hz · { $frames } 프레임 · { $channels }채널
settings-host-output-load-failed = 출력 설정을 불러오지 못했습니다
settings-host-input-load-failed = 입력 설정을 불러오지 못했습니다
settings-host-discover-hosts-failed = 오디오 호스트를 찾지 못했습니다
settings-host-saved-host-unavailable = 선택한 오디오 호스트를 쓸 수 없습니다.
settings-host-saved-output-unavailable = 선택한 출력 장치를 쓸 수 없습니다.
settings-host-output-fallback-title = 오디오 출력을 바꿨습니다
settings-host-output-fallback-message = { $reason } 대신 시스템 기본 출력을 사용합니다.
settings-host-output-replaced-title = 다른 장치에서 재생 중
settings-host-output-replaced-message = 선택한 출력을 쓸 수 없어 { $device }에서 재생하고 있습니다.
settings-host-output-replaced-reason = 이유: { $reason }
settings-host-output-replaced-retry = 선택한 출력 다시 시도
settings-host-output-replaced-retry-failed = 선택한 출력으로 바꾸지 못했습니다
settings-host-input-enabled-not-saved = 오디오 입력은 켜졌지만 설정을 저장하지 못했습니다
settings-host-input-fallback-title = 오디오 입력을 바꿨습니다
settings-host-input-fallback-message = 선택한 입력 장치를 쓸 수 없어 시스템 기본 입력을 사용합니다.
settings-host-input-change-failed = 오디오 입력을 변경하지 못했습니다
settings-host-input-not-saved = 오디오 입력은 바뀌었지만 저장하지 못했습니다
settings-host-midi = MIDI 컨트롤러
settings-host-midi-help = 켜 둔 컨트롤러로 녹음 대기 중인 MIDI 트랙을 연주하고 녹음합니다. 대기 중인 트랙이 없으면 선택한 트랙이 연주됩니다.
settings-host-midi-none = MIDI 컨트롤러가 없습니다. 연결하면 여기에 나타납니다.
settings-host-midi-unavailable = 연결하지 못했습니다. 다른 앱에서 쓰고 있을 수 있습니다.
settings-host-midi-load-failed = MIDI 컨트롤러 설정을 불러오지 못했습니다
settings-host-midi-change-failed = MIDI 컨트롤러를 변경하지 못했습니다
settings-host-midi-not-saved = MIDI 컨트롤러는 바뀌었지만 저장하지 못했습니다
settings-host-discover-outputs-failed = 출력 장치를 찾지 못했습니다
settings-host-output-change-failed = 오디오 출력을 변경하지 못했습니다
settings-host-output-not-saved = 오디오 출력은 바뀌었지만 저장하지 못했습니다

## Project

settings-project-image-open-failed = 이미지를 열지 못했습니다
settings-project-cover-save-failed = 커버를 저장하지 못했습니다
settings-project-updated = 프로젝트 정보를 업데이트했습니다
settings-project-title = 제목
settings-project-title-required = 제목을 입력하세요
settings-project-author = 작성자
settings-project-author-help = 아티스트가 여럿이면 ;로 구분하세요
settings-project-genre = 장르
settings-project-version = 프로젝트 버전
settings-project-description = 설명
settings-project-created-at = 생성 일시
settings-project-saving = 저장 중…
settings-project-save = 프로젝트 정보 저장
settings-project-cover = 커버 아트
settings-project-cover-help = 내보낸 오디오에 들어가는 정사각형 이미지
settings-project-cover-choose = 이미지 선택…
settings-project-cover-replace = 바꾸기…
settings-project-changed-banner = 수정한 내용을 저장하기 전에 프로젝트가 바뀌었습니다.
settings-project-keep-edits = 수정한 내용 유지
settings-project-reload = 프로젝트 다시 불러오기

## Appearance

settings-appearance-color-theme = 색상 테마
settings-appearance-load-theme = JSON 테마 불러오기
settings-appearance-color-theme-help = 색상 테마에는 고유한 밝기와 색상이 있습니다. 테마 모드와 강조 색상을 쓰려면 기본값을 선택하세요.
settings-appearance-theme-mode = 테마 모드
settings-appearance-mode-system = 시스템
settings-appearance-mode-light = 밝게
settings-appearance-mode-dark = 어둡게
settings-appearance-accent = 강조 색상
settings-appearance-background = 작업 공간 배경
settings-appearance-background-default = 기본 배경
settings-appearance-background-choose = 이미지 선택
settings-appearance-background-crop = 이미지 자르기
settings-appearance-background-crop-preview = 미리보기
settings-appearance-background-crop-help = 틀 안쪽을 드래그하면 이동하고, 모서리를 드래그하면 크기가 바뀝니다. 미리보기는 창과 비율이 같습니다.
settings-appearance-background-crop-reset = 전체 이미지 표시
settings-appearance-background-fit = 이미지 표시 방식
settings-appearance-background-opacity = 배경 불투명도: { $percent }%
settings-appearance-font = 앱 글꼴
settings-appearance-font-system = 시스템 글꼴
settings-appearance-font-system-named = 시스템 글꼴 ({ $family })
settings-appearance-font-default = { $family } (기본)
settings-appearance-font-file = 글꼴 파일: { $file }
settings-appearance-font-search = 글꼴 검색
settings-appearance-font-choose = TTF 또는 OTF 선택
settings-appearance-assets-help = { -app-name } 앱은 선택한 파일을 원래 위치에서 불러옵니다. 파일을 옮기거나 지우면 기본 모양으로 돌아갑니다.
settings-appearance-theme = 테마
settings-appearance-theme-remove = 테마 제거
settings-appearance-theme-remove-title = 색상 테마를 제거할까요?
settings-appearance-theme-remove-message = “{ $name }” 테마가 테마 메뉴에서 사라집니다.{ $active ->
    [yes] {" "}지금 쓰고 있는 테마라서 { -app-name } 앱이 기본 테마로 돌아갑니다.
   *[no] {""}
}

    { $file } 파일은 지워지지 않으니, JSON 테마 불러오기로 언제든 다시 추가할 수 있습니다.
settings-appearance-palette-purple = 보라
settings-appearance-palette-blue = 파랑
settings-appearance-palette-teal = 청록
settings-appearance-palette-orange = 주황
settings-appearance-palette-red = 빨강
settings-appearance-palette-green = 초록
settings-appearance-palette-pink = 분홍
settings-appearance-palette-cyan = 시안
settings-appearance-palette-indigo = 남색
settings-appearance-palette-amber = 호박색
settings-appearance-palette-lime = 라임
settings-appearance-palette-magenta = 마젠타
settings-appearance-palette-graphite = 그래파이트
settings-appearance-fit-cover = 채우기(잘림)
settings-appearance-fit-contain = 맞추기
settings-appearance-fit-fill = 늘이기
settings-appearance-load-failed = 모양 설정을 불러오지 못했습니다
settings-appearance-background-unavailable-title = 배경 이미지를 찾을 수 없습니다
settings-appearance-background-unavailable-message = 선택한 배경 이미지를 쓸 수 없어 기본 배경을 표시합니다.
settings-appearance-font-unavailable-title = 글꼴을 찾을 수 없습니다
settings-appearance-font-unavailable-default-message = 선택한 글꼴을 쓸 수 없어 기본 글꼴로 표시합니다.
settings-appearance-theme-unavailable-title = 쓸 수 없는 색상 테마가 있습니다
settings-appearance-theme-unavailable-message = 색상 테마 파일 { $count }개가 없거나 올바르지 않아 테마 메뉴에서 뺐습니다.
settings-appearance-theme-apply-failed = 색상 테마를 적용하지 못했습니다
settings-appearance-theme-choose-failed = 색상 테마를 선택하지 못했습니다
settings-appearance-theme-load-failed = 색상 테마를 불러오지 못했습니다
settings-appearance-theme-remove-failed = 색상 테마를 제거하지 못했습니다
settings-appearance-background-choose-failed = 배경 이미지를 선택하지 못했습니다
settings-appearance-font-choose-failed = 글꼴을 선택하지 못했습니다
settings-appearance-font-load-failed = 글꼴을 불러오지 못했습니다
settings-appearance-not-saved = 모양은 바뀌었지만 저장하지 못했습니다

## Key bindings

settings-keys-search = 명령 검색
settings-keys-reset-all = 모두 재설정
settings-keys-no-match = 찾는 명령이 없습니다.
settings-keys-capture-hint = { $hint } 취소하려면 Esc를 누르세요.
settings-keys-reset-all-title = 단축키를 모두 초기화할까요?
settings-keys-reset-all-message = 모든 명령이 기본 단축키로 돌아갑니다.
settings-keys-default = 기본값: { $chord }
settings-keys-reset = { $command } 재설정
settings-keys-change = 변경
settings-keys-change-title = { $command } 변경
settings-keys-press = 새 단축키를 누르세요

## Plugins

settings-plugins-description = { -app-name } 앱은 찾은 플러그인을 기억해 두고, 요청할 때만 검사합니다. 플러그인을 하나씩 별도 프로세스에서 확인하므로, 문제가 있는 플러그인 때문에 앱이 꺼지지 않습니다.
settings-plugins-additional-folders = 추가로 검사할 폴더
settings-plugins-no-additional-folders = 추가한 폴더가 없습니다.
settings-plugins-add-folder = 폴더 추가
settings-plugins-system-folders = 검사할 시스템 폴더
settings-plugins-no-system-folders = 이 시스템에는 표준 플러그인 폴더가 없습니다.
settings-plugins-timeout = 플러그인별 제한 시간
settings-plugins-scanning = 검사 중…
settings-plugins-scan-now = 지금 검사
settings-plugins-cancelling = 취소 중…
settings-plugins-cancel-scan = 검사 취소
settings-plugins-retry-failed = 실패하거나 차단된 플러그인 다시 시도
settings-plugins-preparing = 검사 준비 중…
settings-plugins-progress = 모듈 { $total }개 중 { $completed }개 확인 · 플러그인 { $count }개 찾음
settings-plugins-scan-cancelled = 검사를 취소했습니다. 플러그인 { $count }개는 목록에 남아 있습니다.
settings-plugins-scan-complete = 검사가 끝났습니다. 플러그인 { $count }개를 찾았습니다.
settings-plugins-failures = 검사하지 못한 플러그인 { $count }개
settings-plugins-external-catalog = 외부 플러그인
settings-plugins-catalog-summary = 사용 가능 { $available }개, 사용 불가 { $unavailable }개
settings-plugins-remove-folder = 폴더 제거
settings-plugins-folder-choose = 플러그인 폴더 선택
settings-plugins-initialize-failed = 플러그인 설정을 초기화하지 못했습니다
settings-plugins-folder-choose-failed = 플러그인 폴더를 선택하지 못했습니다
settings-plugins-save-failed = 플러그인 설정을 저장하지 못했습니다
settings-plugins-scan-failed = 플러그인을 검사하지 못했습니다
settings-plugins-cancel-failed = 플러그인 검사를 취소하지 못했습니다

## Logs

settings-logs-description = 앱(Flutter)과 오디오 엔진(Rust)의 로그입니다. 항목마다 출처가 표시됩니다.
settings-logs-capture-level = 기록 수준
settings-logs-retained = 보관 항목 수
settings-logs-search = 로그 검색
settings-logs-display-level = 표시 수준
settings-logs-source = 출처
settings-logs-source-all = 전체
settings-logs-resume = 표시 다시 시작
settings-logs-pause = 표시 일시 중지
settings-logs-copy = 필터 결과 복사
settings-logs-export = 필터 결과 내보내기
settings-logs-count = { $shown }개 표시 • { $captured }/{ $maximum }개 기록{ $paused ->
    [yes] {" "}• 표시 일시 중지됨
   *[no] {""}
}
settings-logs-empty = 찾는 로그가 없습니다.
settings-logs-copy-failed = 로그를 복사하지 못했습니다
settings-logs-copied = 필터링된 로그를 복사했습니다
settings-logs-export-failed = 로그를 내보내지 못했습니다
settings-logs-exported = 로그를 { $path }(으)로 내보냈습니다
settings-logs-export-dialog = { -app-name } 로그 내보내기
settings-logs-clear-title = 로그를 모두 지울까요?
settings-logs-clear-message = 여기에 표시된 로그가 모두 지워집니다.
settings-logs-clear-confirm = 로그 지우기
settings-logs-load-failed = 로그 설정을 불러오지 못했습니다
settings-logs-not-saved = 로그 설정은 바뀌었지만 저장하지 못했습니다

## Info

settings-info-description = { -app-name }은(는) Flutter와 Rust로 만든 크로스 플랫폼 디지털 오디오 워크스테이션입니다.
settings-info-application = 앱
settings-info-version-unavailable = 버전 정보를 확인할 수 없습니다.
settings-info-name = 이름
settings-info-version = 버전
settings-info-distribution = 패키지
settings-info-distribution-debian = Debian 패키지 (.deb)
settings-info-distribution-rpm = RPM 패키지
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = 압축 파일 (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows 설치 프로그램
settings-info-distribution-windows-portable = Windows 포터블 (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = 소스에서 빌드
settings-info-cache = 캐시
settings-info-cache-size = 크기
settings-info-cache-clearable = 지울 수 있음
settings-info-cache-help = 닫은 프로젝트의 남은 오디오와 예전 바운스가 지워집니다. 플러그인 목록, 프로젝트 커버, 지금 열려 있는 프로젝트의 파일은 그대로 남습니다.
settings-info-cache-clear = 캐시 지우기
settings-info-cache-clear-title = 캐시를 지울까요?
settings-info-cache-clear-message = 남은 파일 { $size } 분량이 완전히 삭제됩니다. 저장한 프로젝트에는 영향이 없습니다.
settings-info-cache-cleared = 캐시를 지워 { $size } 공간을 확보했습니다
settings-info-cache-clear-failed = 캐시를 지우지 못했습니다
settings-info-cache-unavailable = 캐시 크기를 확인하지 못했습니다.
settings-info-report-bug = 버그 제보
settings-info-report-bug-help = { -app-name } 버전, 운영 체제, 버그가 생기는 과정, 원래 기대한 결과와 실제 결과를 적어 주세요. 로그가 있으면 함께 보내 주세요.
settings-info-copy-url = 버그 제보 URL 복사
settings-info-copy-url-failed = URL을 복사하지 못했습니다
settings-info-url-copied = 버그 제보 URL을 복사했습니다

## Cover art and file dialogs

settings-cover-crop-title = 커버 자르기
settings-cover-crop-help = 드래그하면 이동하고, 스크롤하거나 두 손가락으로 벌리고 오므리면 확대/축소됩니다
settings-cover-crop-use = 이미지 사용
settings-project-cover-dialog = 커버 이미지 선택
settings-audio-metronome-dialog = 메트로놈 소리 선택
settings-audio-metronome-setting-load-failed = 메트로놈 소리 설정을 불러오지 못했습니다
settings-audio-metronome-unavailable-title = 메트로놈 소리를 찾을 수 없습니다
settings-audio-metronome-unavailable-message = 선택한 메트로놈 소리를 쓸 수 없어 기본 클릭 소리를 사용합니다.
settings-audio-metronome-choose-failed = 메트로놈 소리를 선택하지 못했습니다
settings-audio-metronome-load-failed = 메트로놈 소리를 불러오지 못했습니다
settings-audio-metronome-restore-failed = 기본 메트로놈 소리로 되돌리지 못했습니다
settings-audio-metronome-not-saved = 메트로놈 소리는 바뀌었지만 저장하지 못했습니다
settings-appearance-background-dialog = 작업 공간 배경 선택
settings-appearance-font-dialog = 앱 글꼴 선택
settings-appearance-theme-dialog = 색상 테마 선택
settings-appearance-theme-too-large = 색상 테마 파일은 1 MB까지만 쓸 수 있습니다

## Color theme files

settings-theme-invalid = 잘못된 색상 테마:
settings-theme-invalid-json = 이 파일은 올바른 JSON이 아닙니다: { $reason }
settings-theme-not-object = 테마는 JSON 객체여야 합니다.
settings-theme-unknown-field = 알 수 없는 필드 "{ $field }"입니다.
settings-theme-missing-field = "{ $field }"이(가) 없습니다.
settings-theme-colors-not-object = "colors"는 색상 역할 객체여야 합니다.
settings-theme-name-not-text = "name"은 텍스트여야 합니다.
settings-theme-name-empty = "name"은 비워 둘 수 없습니다.
settings-theme-name-too-long = "name"은 최대 { $maximum }자까지 가능합니다.
settings-theme-brightness-invalid = "brightness"는 "light" 또는 "dark"여야 합니다.
settings-theme-missing-color = 필수 색상 "{ $role }"이(가) 없습니다.
settings-theme-color-invalid = 색상 "{ $role }"은(는) "#RRGGBB" 또는 "#RRGGBBAA" 형식으로 작성해야 합니다.
settings-theme-unknown-color = 알 수 없는 색상 "{ $role }"입니다.
