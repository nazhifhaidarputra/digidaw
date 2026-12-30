## Language

settings-language-title = 言語
settings-language-field = アプリの言語
settings-language-system = システムの言語（{ $language }）
settings-language-help = メニュー、ダイアログ、メッセージの言語が変わります。プラグインのパラメーター名は変わりません。
settings-language-change-title = 言語を変更しますか？
settings-language-change-warning = アプリの言語を変更します。言葉の海で迷子にならないように、このメニューの場所を覚えておいてくださいね。変更してもよろしいですか？
settings-language-change-confirm = 言語を変更
settings-language-change-failed = 言語を変更できませんでした
settings-language-load-failed = 言語設定を読み込めませんでした

## Settings screen

settings-title = 設定
settings-close = 設定を閉じる
settings-page-placeholder = このページはまだ用意できていません。
settings-menu-general = 一般
settings-menu-general-description = 取り消し履歴、自動保存、フォルダーなど、アプリ全般の設定です。
settings-menu-host-devices = ホストとデバイス
settings-menu-host-devices-description = オーディオホスト、再生と録音に使うデバイス、MIDI コントローラーを選びます。
settings-menu-project = プロジェクト
settings-menu-project-description = このプロジェクトと一緒に保存される情報を編集します。
settings-menu-appearance = 外観
settings-menu-appearance-description = テーマ、色、背景、フォントを変更します。
settings-menu-audio = オーディオ
settings-menu-audio-description = DSP のサンプルレートとブロックサイズ、メトロノームの音を設定します。
settings-menu-key-bindings = キー割り当て
settings-menu-key-bindings-description = キーボードショートカットを確認、変更します。
settings-menu-plugins = プラグイン
settings-menu-plugins-description = サードパーティ製プラグインを探し、スキャンするフォルダーを決めます。
settings-menu-logs = ログ
settings-menu-logs-description = 最近のログを確認し、記録する内容を決めます。
settings-menu-info = 情報
settings-menu-info-description = バージョンの確認、キャッシュの消去、不具合の報告ができます。

## General

settings-general-history-limit = 取り消し履歴の上限
settings-general-history-entries = { $count } 件
settings-general-history-help = 件数を減らすとメモリを節約できます。上限を下げると、古い履歴からすぐに消えます。「無効」にすると、取り消しとやり直しの履歴がすべて消えます。
settings-general-auto-save = 自動保存
settings-general-auto-save-enable = 自動保存を有効にする
settings-general-auto-save-interval = 自動保存の間隔
settings-general-auto-save-help = 未保存の変更を、復元用のコピーとして保存します。プロジェクトファイルが上書きされることはありません。万一クラッシュしても、次に { -app-name } を起動したときに復元できます。
settings-general-interval-seconds = { $count } 秒
settings-general-interval-minutes = { $count } 分
settings-general-folders = フォルダー
settings-general-project-folder = 標準のプロジェクトフォルダー
settings-general-project-folder-unset = 未設定です。開くときと保存するときは、システムが決めた場所から始まります。
settings-general-project-folder-choose = 標準のプロジェクトフォルダーを選択
settings-general-export-folder = 標準の書き出しフォルダー
settings-general-export-folder-unset = 未設定です。書き出すたびにフォルダーを選びます。
settings-general-export-folder-choose = 標準の書き出しフォルダーを選択
settings-general-folder-missing = このフォルダーは見つからないため、使われません。
settings-general-recent-projects = 最近のプロジェクト
settings-general-recent-projects-show = 最近のプロジェクトを表示
settings-general-recent-projects-help = プロジェクトメニューの「最近使ったプロジェクト」に表示します。非表示にしても、一覧は消えません。
settings-general-load-failed = 設定を読み込めませんでした
settings-general-history-apply-failed = 履歴の上限を適用できませんでした
settings-general-history-update-failed = 履歴の上限を更新できませんでした
settings-general-history-not-saved = 履歴の上限は変わりましたが、設定を保存できませんでした
settings-general-auto-save-load-failed = 自動保存の設定を読み込めませんでした
settings-general-auto-save-apply-failed = 自動保存の設定を適用できませんでした
settings-general-auto-save-update-failed = 自動保存を更新できませんでした
settings-general-auto-save-not-saved = 自動保存の設定は変わりましたが、保存できませんでした
settings-general-folder-choose-failed = フォルダーを選択できませんでした
settings-general-folder-save-failed = フォルダーを保存できませんでした
settings-general-recent-projects-save-failed = 最近のプロジェクトの設定を保存できませんでした

## Audio

settings-audio-description = アプリ内部の音声処理の設定です。下のデバイスストリームは確認用で、値が違っていても問題ありません。
settings-audio-sample-rate = DSP サンプルレート
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP ブロックサイズ
settings-audio-frames = { $count } フレーム
settings-audio-block-latency = DSP の 1 ブロックは約 { $milliseconds } ms です。小さくするとレイテンシーは減りますが、CPU の負荷は増えます。
settings-audio-applying = 適用中…
settings-audio-revert = 変更を取り消す
settings-audio-metronome = メトロノームの音
settings-audio-metronome-default = 標準のクリック音
settings-audio-metronome-choose = 音を選択
settings-audio-metronome-use-default = 標準の音に戻す
settings-audio-metronome-help = 選んだ音は、小節の頭だけ 1 オクターブ高く、ほかの拍ではそのまま鳴ります。次の拍が来ると、前の音は止まります。
settings-audio-device-stream = デバイスストリーム（読み取り専用）
settings-audio-device-stream-starting = デバイスストリームを準備しています…
settings-audio-device-output = 出力：{ $device }
settings-audio-device-sample-rate = デバイスのサンプルレート：{ $value } Hz
settings-audio-device-buffer = デバイスのコールバックバッファー：{ $count } フレーム
settings-audio-device-channels = チャンネル数：{ $count }
settings-audio-reset-title = DSP 設定をリセットしました
settings-audio-reset-message = 保存されていた DSP の値には対応していないため、初期設定に戻しました。
settings-audio-initialize-failed = DSP 設定を初期化できませんでした
settings-audio-apply-failed = DSP 設定を適用できませんでした
settings-audio-not-saved = DSP の設定は変わりましたが、保存できませんでした

## Host & Devices

settings-host-description = 音を再生するデバイスと、オーディオトラックの録音に使うデバイスを選びます。
settings-host-audio-host = オーディオホスト
settings-host-system-default = システムの標準
settings-host-output-device = 出力デバイス
settings-host-system-default-output = システムの標準の出力
settings-host-current-default = { $device }（現在の標準）
settings-host-audio-input = オーディオ入力
settings-host-input-enable = オーディオ入力を有効にする
settings-host-input-help = オーディオトラックで、入力デバイスの音を録音、モニターできます。トラックを録音待機にすると自動でオンになります。
settings-host-input-device = 入力デバイス
settings-host-system-default-input = システムの標準の入力
settings-host-input-retry = 入力デバイスを探し直す
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } チャンネル
settings-host-retry = デバイスを探し直す
settings-host-fallback-active = { $reason } いまはシステムの標準出力で再生しています。
settings-host-active-stream = 使用中のデバイスストリーム
settings-host-active-stream-summary = { $rate } Hz · { $frames } フレーム · { $channels } チャンネル
settings-host-output-load-failed = 出力の設定を読み込めませんでした
settings-host-input-load-failed = 入力の設定を読み込めませんでした
settings-host-discover-hosts-failed = オーディオホストを検出できませんでした
settings-host-saved-host-unavailable = 選んだオーディオホストが使えません。
settings-host-saved-output-unavailable = 選んだ出力デバイスが使えません。
settings-host-output-fallback-title = 出力を切り替えました
settings-host-output-fallback-message = { $reason } 代わりにシステムの標準出力を使います。
settings-host-output-replaced-title = 別のデバイスで再生しています
settings-host-output-replaced-message = 選んだ出力が使えないため、{ $device } で再生しています。
settings-host-output-replaced-reason = 理由：{ $reason }
settings-host-output-replaced-retry = 選んだ出力をもう一度試す
settings-host-output-replaced-retry-failed = 選んだ出力に切り替えられませんでした
settings-host-input-enabled-not-saved = オーディオ入力はオンになりましたが、設定を保存できませんでした
settings-host-input-fallback-title = 入力を切り替えました
settings-host-input-fallback-message = 選んだ入力デバイスが使えないため、代わりにシステムの標準入力を使います。
settings-host-input-change-failed = オーディオ入力を変更できませんでした
settings-host-input-not-saved = 入力は変わりましたが、設定を保存できませんでした
settings-host-midi = MIDI コントローラー
settings-host-midi-help = オンにしたコントローラーで、録音待機中の MIDI トラックを演奏、録音できます。待機中のトラックがなければ、選択中のトラックが鳴ります。
settings-host-midi-none = MIDI コントローラーが見つかりません。つなぐとここに表示されます。
settings-host-midi-unavailable = 接続できませんでした。ほかのアプリが使っているかもしれません。
settings-host-midi-load-failed = MIDI コントローラーの設定を読み込めませんでした
settings-host-midi-change-failed = MIDI コントローラーを変更できませんでした
settings-host-midi-not-saved = MIDI コントローラーは変わりましたが、設定を保存できませんでした
settings-host-discover-outputs-failed = 出力デバイスを検出できませんでした
settings-host-output-change-failed = オーディオ出力を変更できませんでした
settings-host-output-not-saved = 出力は変わりましたが、設定を保存できませんでした

## Project

settings-project-image-open-failed = 画像を開けませんでした
settings-project-cover-save-failed = カバーを保存できませんでした
settings-project-updated = プロジェクト情報を更新しました
settings-project-title = タイトル
settings-project-title-required = タイトルを入力してください
settings-project-author = 作者
settings-project-author-help = 複数いるときは ; で区切ってください
settings-project-genre = ジャンル
settings-project-version = プロジェクトのバージョン
settings-project-description = 説明
settings-project-created-at = 作成日時
settings-project-saving = 保存中…
settings-project-save = プロジェクト情報を保存
settings-project-cover = カバーアート
settings-project-cover-help = 書き出したオーディオに入る正方形の画像
settings-project-cover-choose = 画像を選択…
settings-project-cover-replace = 置き換え…
settings-project-changed-banner = 編集を保存しないうちに、プロジェクトの内容が変わりました。
settings-project-keep-edits = 編集内容を残す
settings-project-reload = 編集を捨てて読み直す

## Appearance

settings-appearance-color-theme = カラーテーマ
settings-appearance-load-theme = JSON テーマを読み込む
settings-appearance-color-theme-help = カラーテーマには、それぞれの明るさと色があります。テーマモードとアクセントカラーを使うときは「デフォルト」を選んでください。
settings-appearance-theme-mode = テーマモード
settings-appearance-mode-system = システム
settings-appearance-mode-light = ライト
settings-appearance-mode-dark = ダーク
settings-appearance-accent = アクセントカラー
settings-appearance-background = ワークスペースの背景
settings-appearance-background-default = 標準の背景
settings-appearance-background-choose = 画像を選択
settings-appearance-background-crop = 画像の切り抜き
settings-appearance-background-crop-preview = プレビュー
settings-appearance-background-crop-help = 枠の中をドラッグすると移動、角をドラッグするとサイズを変えられます。プレビューの縦横比はウィンドウと同じです。
settings-appearance-background-crop-reset = 画像全体を表示
settings-appearance-background-fit = 画像の表示方法
settings-appearance-background-opacity = 背景の不透明度：{ $percent }%
settings-appearance-font = アプリのフォント
settings-appearance-font-system = システムフォント
settings-appearance-font-system-named = システムフォント（{ $family }）
settings-appearance-font-default = { $family }（標準）
settings-appearance-font-file = フォントファイル：{ $file }
settings-appearance-font-search = フォントを検索
settings-appearance-font-choose = TTF または OTF を選択
settings-appearance-assets-help = { -app-name } は、選んだファイルを元の場所から読み込みます。移動したり削除したりすると、標準の外観に戻ります。
settings-appearance-theme = テーマ
settings-appearance-theme-remove = テーマを削除
settings-appearance-theme-remove-title = カラーテーマを削除しますか？
settings-appearance-theme-remove-message = 「{ $name }」をテーマメニューから削除します。{ $active ->
    [yes] いま使っているテーマなので、{ -app-name } はデフォルトのテーマに戻ります。
   *[no] {""}
}

    { $file } のファイル自体は残ります。「JSON テーマを読み込む」からいつでも追加し直せます。
settings-appearance-palette-purple = パープル
settings-appearance-palette-blue = ブルー
settings-appearance-palette-teal = ティール
settings-appearance-palette-orange = オレンジ
settings-appearance-palette-red = レッド
settings-appearance-palette-green = グリーン
settings-appearance-palette-pink = ピンク
settings-appearance-palette-cyan = シアン
settings-appearance-palette-indigo = インディゴ
settings-appearance-palette-amber = アンバー
settings-appearance-palette-lime = ライム
settings-appearance-palette-magenta = マゼンタ
settings-appearance-palette-graphite = グラファイト
settings-appearance-fit-cover = 画面いっぱいに表示
settings-appearance-fit-contain = 全体を表示
settings-appearance-fit-fill = 引き伸ばし
settings-appearance-load-failed = 外観の設定を読み込めませんでした
settings-appearance-background-unavailable-title = 背景画像が見つかりません
settings-appearance-background-unavailable-message = 選んだ背景画像が使えないため、標準の背景を表示しています。
settings-appearance-font-unavailable-title = フォントが見つかりません
settings-appearance-font-unavailable-default-message = 選んだフォントが使えないため、標準のフォントで表示しています。
settings-appearance-theme-unavailable-title = 使えないカラーテーマがあります
settings-appearance-theme-unavailable-message = カラーテーマのファイル { $count } 件が見つからないか壊れているため、テーマメニューから外しました。
settings-appearance-theme-apply-failed = カラーテーマを適用できませんでした
settings-appearance-theme-choose-failed = カラーテーマを選択できませんでした
settings-appearance-theme-load-failed = カラーテーマを読み込めませんでした
settings-appearance-theme-remove-failed = カラーテーマを削除できませんでした
settings-appearance-background-choose-failed = 背景画像を選択できませんでした
settings-appearance-font-choose-failed = フォントを選択できませんでした
settings-appearance-font-load-failed = フォントを読み込めませんでした
settings-appearance-not-saved = 外観は変わりましたが、設定を保存できませんでした

## Key bindings

settings-keys-search = コマンドを検索
settings-keys-reset-all = すべてリセット
settings-keys-no-match = 該当するコマンドはありません。
settings-keys-capture-hint = { $hint } やめるときは Escape を押してください。
settings-keys-reset-all-title = すべてのショートカットをリセットしますか？
settings-keys-reset-all-message = すべてのコマンドが、最初のショートカットに戻ります。
settings-keys-default = 標準：{ $chord }
settings-keys-reset = { $command } をリセット
settings-keys-change = 変更
settings-keys-change-title = { $command } を変更
settings-keys-press = 新しいショートカットを押してください

## Plugins

settings-plugins-description = { -app-name } は見つけたプラグインを覚えておき、必要なときだけスキャンします。プラグインは 1 つずつ別のプロセスで確認するので、問題があってもアプリは落ちません。
settings-plugins-additional-folders = 追加でスキャンするフォルダー
settings-plugins-no-additional-folders = 追加したフォルダーはありません。
settings-plugins-add-folder = フォルダーを追加
settings-plugins-system-folders = スキャンするシステムフォルダー
settings-plugins-no-system-folders = このシステムには、標準のプラグインフォルダーがありません。
settings-plugins-timeout = プラグイン 1 つあたりの制限時間
settings-plugins-scanning = スキャン中…
settings-plugins-scan-now = 今すぐスキャン
settings-plugins-cancelling = キャンセル中…
settings-plugins-cancel-scan = スキャンをキャンセル
settings-plugins-retry-failed = 失敗またはブロックされたプラグインを再試行
settings-plugins-preparing = スキャンを準備中…
settings-plugins-progress = { $total } 個中 { $completed } 個のモジュール · { $count } 個のプラグインを検出
settings-plugins-scan-cancelled = スキャンをキャンセルしました。一覧には { $count } 個のプラグインが残っています。
settings-plugins-scan-complete = スキャンが終わりました。{ $count } 個のプラグインが見つかりました。
settings-plugins-failures = スキャンできなかったもの：{ $count } 件
settings-plugins-external-catalog = 外部プラグイン
settings-plugins-catalog-summary = 使用可能 { $available } 個、使用不可 { $unavailable } 個
settings-plugins-remove-folder = フォルダーを削除
settings-plugins-folder-choose = プラグインフォルダーを選択
settings-plugins-initialize-failed = プラグインの設定を初期化できませんでした
settings-plugins-folder-choose-failed = プラグインフォルダーを選択できませんでした
settings-plugins-save-failed = プラグインの設定を保存できませんでした
settings-plugins-scan-failed = プラグインのスキャンに失敗しました
settings-plugins-cancel-failed = プラグインのスキャンをキャンセルできませんでした

## Logs

settings-logs-description = アプリ（Flutter）とオーディオエンジン（Rust）のログを、出力元つきで表示します。
settings-logs-capture-level = 記録レベル
settings-logs-retained = 残しておく件数
settings-logs-search = ログを検索
settings-logs-display-level = 表示レベル
settings-logs-source = 出力元
settings-logs-source-all = すべて
settings-logs-resume = 表示を再開
settings-logs-pause = 表示を一時停止
settings-logs-copy = 絞り込み結果をコピー
settings-logs-export = 絞り込み結果を書き出し
settings-logs-count = { $shown } 件を表示 • { $captured }/{ $maximum } 件を記録{ $paused ->
    [yes] {" "}• 表示を一時停止中
   *[no] {""}
}
settings-logs-empty = 該当するログはありません。
settings-logs-copy-failed = ログをコピーできませんでした
settings-logs-copied = 絞り込んだログをコピーしました
settings-logs-export-failed = ログを書き出せませんでした
settings-logs-exported = ログを { $path } に書き出しました
settings-logs-export-dialog = { -app-name } のログを書き出す
settings-logs-clear-title = ログを消去しますか？
settings-logs-clear-message = ここに表示されているログがすべて消えます。
settings-logs-clear-confirm = ログを消去
settings-logs-load-failed = ログの設定を読み込めませんでした
settings-logs-not-saved = ログの設定は変わりましたが、保存できませんでした

## Info

settings-info-description = { -app-name } は Flutter と Rust で作られた、クロスプラットフォームの DAW（デジタルオーディオワークステーション）です。
settings-info-application = アプリ
settings-info-version-unavailable = バージョン情報を確認できません。
settings-info-name = 名前
settings-info-version = バージョン
settings-info-distribution = パッケージ
settings-info-distribution-debian = Debian パッケージ (.deb)
settings-info-distribution-rpm = RPM パッケージ
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = アーカイブ (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows インストーラー
settings-info-distribution-windows-portable = Windows ポータブル (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = ソースからビルド
settings-info-cache = キャッシュ
settings-info-cache-size = サイズ
settings-info-cache-clearable = 消去可能
settings-info-cache-help = 閉じたプロジェクトの音声や、以前のバウンスが消えます。プラグイン一覧、プロジェクトのカバー、いま開いているプロジェクトのファイルは残ります。
settings-info-cache-clear = キャッシュを消去
settings-info-cache-clear-title = キャッシュを消去しますか？
settings-info-cache-clear-message = 不要になったファイル（{ $size }）を完全に削除します。保存済みのプロジェクトには影響しません。
settings-info-cache-cleared = キャッシュを消去して、{ $size } 空けました
settings-info-cache-clear-failed = キャッシュを消去できませんでした
settings-info-cache-unavailable = キャッシュのサイズを読み取れませんでした。
settings-info-report-bug = 不具合を報告
settings-info-report-bug-help = { -app-name } のバージョン、OS、再現手順、本来の動作、実際に起きたことを書いてください。ログがあれば、あわせてお送りください。
settings-info-copy-url = 不具合報告の URL をコピー
settings-info-copy-url-failed = URL をコピーできませんでした
settings-info-url-copied = 不具合報告の URL をコピーしました

## Cover art and file dialogs

settings-cover-crop-title = カバーを切り抜く
settings-cover-crop-help = ドラッグで移動、スクロールまたはピンチで拡大縮小
settings-cover-crop-use = この画像を使う
settings-project-cover-dialog = カバー画像を選択
settings-audio-metronome-dialog = メトロノームの音を選択
settings-audio-metronome-setting-load-failed = メトロノームの音の設定を読み込めませんでした
settings-audio-metronome-unavailable-title = メトロノームの音が見つかりません
settings-audio-metronome-unavailable-message = 選んだメトロノームの音が使えないため、標準のクリック音を鳴らします。
settings-audio-metronome-choose-failed = メトロノームの音を選択できませんでした
settings-audio-metronome-load-failed = メトロノームの音を読み込めませんでした
settings-audio-metronome-restore-failed = 標準のメトロノームの音に戻せませんでした
settings-audio-metronome-not-saved = メトロノームの音は変わりましたが、設定を保存できませんでした
settings-appearance-background-dialog = ワークスペースの背景を選択
settings-appearance-font-dialog = アプリのフォントを選択
settings-appearance-theme-dialog = カラーテーマを選択
settings-appearance-theme-too-large = カラーテーマのファイルは 1 MB までです

## Color theme files

settings-theme-invalid = 無効なカラーテーマ：
settings-theme-invalid-json = このファイルは有効な JSON ではありません：{ $reason }
settings-theme-not-object = テーマは JSON オブジェクトである必要があります。
settings-theme-unknown-field = 不明なフィールド "{ $field }" があります。
settings-theme-missing-field = "{ $field }" がありません。
settings-theme-colors-not-object = "colors" はカラーロールのオブジェクトである必要があります。
settings-theme-name-not-text = "name" はテキストである必要があります。
settings-theme-name-empty = "name" を空にすることはできません。
settings-theme-name-too-long = "name" は { $maximum } 文字以内にしてください。
settings-theme-brightness-invalid = "brightness" は "light" または "dark" である必要があります。
settings-theme-missing-color = 必須の色 "{ $role }" がありません。
settings-theme-color-invalid = 色 "{ $role }" は "#RRGGBB" または "#RRGGBBAA" の形式で書いてください。
settings-theme-unknown-color = 不明な色 "{ $role }" があります。
