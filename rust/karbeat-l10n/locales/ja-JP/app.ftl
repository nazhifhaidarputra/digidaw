## Startup

app-settings-reset-title = 設定をリセットしました
app-settings-reset-message = { $file } の設定を読み込めなかったため（{ $reason }）、初期設定に戻しました。元のファイルは { $backup } として残してあります。

## Crash recovery

app-crash-recovery-unavailable = クラッシュ後の復元は利用できません
app-crash-discard-failed = 復元したプロジェクトを破棄できませんでした
app-crash-report-export-failed = レポートを書き出せませんでした
app-crash-report-saved = レポートを保存しました
app-crash-report-exported = クラッシュレポートを { $path } に書き出しました
app-crash-report-exported-with-log = クラッシュレポートを { $path } に、ログを { $log } に書き出しました
app-crash-reports-delete-failed = クラッシュレポートを削除できませんでした

## Timeline

app-timeline-loop-set-failed = ループ範囲を設定できませんでした
app-timeline-loop-clear-failed = ループ範囲を解除できませんでした
app-timeline-punch-set-failed = パンチ範囲を設定できませんでした
app-timeline-punch-clear-failed = パンチ範囲を解除できませんでした
app-timeline-rift-failed = タイムリフトを開けませんでした
app-timeline-cue-add-failed = キューマーカーを追加できませんでした
app-timeline-cue-remove-failed = キューマーカーを削除できませんでした
app-timeline-cue-edit-failed = キューマーカーを編集できませんでした
app-timeline-bounce-failed = ループ範囲をバウンスできませんでした
app-timeline-bounced-title = 新しいソースにバウンスしました
app-timeline-bounced-message = ループ範囲をバウンスした音声が、ソース一覧に入りました。

## Background work

app-job-cancelled = バックグラウンドタスク { $id } をキャンセルしました。
app-job-failed = バックグラウンドタスクでエラーが発生しました
app-blocking-timeout-title = 時間がかかっています
app-blocking-timeout-message = 「{ $task }」が { $seconds } 秒たっても終わりません。このままバックグラウンドで続けますので、作業に戻っていただけます。
app-blocking-cancelled = 「{ $task }」は始まる前にキャンセルされました。
app-blocking-failed = 処理できませんでした

## Recording

app-recording-arm-failed = トラックを録音待機にできませんでした
app-recording-input-on-title = オーディオ入力をオンにしました
app-recording-input-on-message = オーディオ入力がオフになっていたので、オンにしました。入力デバイスは設定で変更できます。
app-recording-nothing-title = 録音するトラックがありません
app-recording-nothing-message = 録音したいオーディオトラックか MIDI トラックを選んでください。
app-recording-past-punch-message = パンチアウト位置を過ぎたところから再生が始まりました。再生ヘッドを手前に戻すか、パンチイン／アウトをオフにしてください。
app-punch-no-region-title = パンチ範囲が未設定です
app-punch-no-region-message = タイムラインのルーラーを右クリックして、パンチインとパンチアウトの位置を決めてください。
app-recording-save-failed = 録音を保存できませんでした
app-recordings-save-failed = 録音を保存できませんでした
app-project-recover-failed = プロジェクトを復元できませんでした
app-project-audio-load-failed = オーディオを読み込めませんでした
app-project-source-delete-failed = オーディオソースを削除できませんでした
app-project-source-replace-failed = オーディオソースを置き換えられませんでした
app-project-pattern-delete-failed = パターンを削除できませんでした
app-project-midi-import-failed = MIDI ファイルを読み込めませんでした
app-project-info-update-failed = プロジェクト情報を更新できませんでした
app-project-undo-failed = 元に戻せませんでした
app-project-redo-failed = やり直せませんでした
app-project-refresh-failed = { $action }：プロジェクトの表示を更新できませんでした
app-project-instrument-rename-failed = インストゥルメントの名前を変更できませんでした
app-project-trim-failed = オーディオをトリミングできませんでした
app-project-envelope-edit-failed = 波形エンベロープを編集できませんでした
app-project-saved-title = プロジェクトを保存しました
app-project-saved-message = プロジェクトを { $path } に保存しました

## Automation targets

app-automation-missing-effect = エフェクトが見つかりません
app-automation-missing-instrument = インストゥルメントが見つかりません
app-automation-track = トラック
app-automation-bus = バス
app-automation-master = マスター
app-automation-transport = トランスポート
app-automation-other-group = その他

## Tracks

app-tracks-input-change-failed = トラックの入力を変更できませんでした
app-tracks-samples-audio-only = オーディオサンプルを置けるのはオーディオトラックだけです
app-tracks-move-type-mismatch = { $source ->
    [audio] オーディオ
    [midi] MIDI
   *[automation] オートメーション
}クリップは{ $target ->
    [audio] オーディオ
    [midi] MIDI
   *[automation] オートメーション
}トラックに移動できません

## Mixer channel templates

app-mixer-template-save-failed = チャンネルテンプレートを保存できませんでした
app-mixer-template-saved = チャンネルテンプレートを { $path } に保存しました
app-mixer-template-load-failed = チャンネルテンプレートを読み込めませんでした
app-mixer-template-loaded = チャンネルテンプレートを読み込みました
app-mixer-template-skipped = 見つからないプラグインは読み込みませんでした：{ $plugins }
app-track-clone-failed = トラックを複製できませんでした
app-track-cloned = トラックを複製しました
app-track-clone-skipped = 見つからないプラグインは複製しませんでした：{ $plugins }

## Menu bar

app-menu-project = プロジェクト
app-menu-new-project = 新規プロジェクト
app-menu-open-project = プロジェクトを開く
app-menu-open-recent = 最近使ったプロジェクト
app-menu-save-project = プロジェクトを保存
app-menu-save-as = 名前を付けて保存...
app-menu-import = 読み込む…
app-menu-import-audio = オーディオを読み込む
app-menu-import-midi = MIDI を読み込む
app-menu-export-project = プロジェクトを書き出す
app-menu-settings = 設定
app-menu-quit = { -app-name } を終了
app-menu-edit = 編集
app-menu-undo = 元に戻す
app-menu-redo = やり直す
app-menu-view = 表示
app-menu-zoom-in = 拡大
app-menu-zoom-out = 縮小

## Updates

app-update-available = 新しいアップデート { $version }
app-update-downloading = アップデートをダウンロード中… { $percent }%
app-update-installing = アップデートをインストール中…
app-update-ready = 再起動してアップデート
app-update-notification-title = アップデートがあります
app-update-notification-message = { -app-name } { $version } が公開されました。画面上部の「新しいアップデート」からインストールできます。
app-update-dialog-title = { $version } にアップデートしますか？
app-update-dialog-message = { -app-name } { $version } が公開されました（お使いのバージョンは { $current } です）。ダウンロードとインストールが終わると、{ -app-name } が再起動します。
app-update-dialog-install = ダウンロードしてインストール
app-update-dialog-later = あとで
app-update-dialog-release-page = リリースページ
app-update-dialog-installing = アップデートをインストールしています。途中でパスワードを求められることがあります。
app-update-dialog-ready = { -app-name } { $version } の準備ができました。再起動するとアップデートが完了します。
app-update-dialog-restart = 今すぐ再起動
app-update-dialog-failed = アップデートできませんでした：{ $reason }
app-update-dialog-unsupported = この { -app-name } は「{ $package }」でインストールされているため、アプリからはアップデートできません。インストールしたときと同じ方法でアップデートするか、リリースページから { $version } をダウンロードしてください。
app-update-error-status = アップデートサーバーからステータス { $status } が返されました。
app-update-error-response = アップデートサーバーの応答を読み取れませんでした。
app-update-error-no-package = このリリースには「{ $package }」のパッケージがありません。
app-update-error-no-checksum = このリリースには { $file } のチェックサムがありません。
app-update-error-checksum = チェックサムが一致しません。ダウンロードしたファイルが壊れているようです。
app-update-error-download-size = ダウンロードが途中で切れました。
app-update-error-install = インストーラーがコード { $code } で終了しました。
app-update-error-cancelled = ダウンロードをキャンセルしました。
app-update-error-not-ready = アップデートはまだインストールされていません。
app-update-error-restart = 新しいバージョンを起動できませんでした：{ $reason }
app-tracks-group-edit-failed = トラックグループを変更できませんでした
app-tracks-clone-other-lanes-title = クリップは元のトラックにしか貼り付けられません
app-tracks-clone-other-lanes = 複数のトラックからコピーしたクリップは、同じトラックにだけ貼り付けられます。どれか 1 つをクリックして、もう一度貼り付けてください。
