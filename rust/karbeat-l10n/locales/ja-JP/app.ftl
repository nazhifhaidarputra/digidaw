## Startup

app-settings-reset-title = 設定をリセットしました
app-settings-reset-message = { $file } の設定を読み込めませんでした（{ $reason }）。既定値を使用します。古いファイルは { $backup } として保存されています。

## Crash recovery

app-crash-recovery-unavailable = クラッシュからの復元を使用できません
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
app-timeline-bounced-message = ループ範囲がソース一覧に追加されました。

## Background work

app-job-cancelled = バックグラウンドジョブ { $id } はキャンセルされました。
app-job-failed = バックグラウンドタスクが失敗しました
app-blocking-timeout-title = 操作がタイムアウトしました
app-blocking-timeout-message = 「{ $task }」は { $seconds } 秒以内に終わらなかったため解除されました。処理はバックグラウンドで続行されます。
app-blocking-cancelled = 「{ $task }」は開始前にキャンセルされました。
app-blocking-failed = 操作に失敗しました

## Recording

app-recording-arm-failed = トラックを録音待機にできませんでした
app-recording-input-on-title = オーディオ入力をオンにしました
app-recording-input-on-message = オーディオ入力がオフだったのでオンにしました。入力デバイスは設定で変更できます。
app-recording-nothing-title = 録音対象がありません
app-recording-nothing-message = 録音するオーディオトラックまたは MIDI トラックを選択してください。
app-recording-past-punch-message = 再生がパンチアウト位置より後から始まりました。再生ヘッドをその前に移動するか、パンチイン／アウトをオフにしてください。
app-punch-no-region-title = パンチ範囲がありません
app-punch-no-region-message = タイムラインのルーラーを右クリックして、録音の開始位置と終了位置を設定してください。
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
app-project-refresh-failed = { $action }：プロジェクトの更新に失敗しました
app-project-instrument-rename-failed = インストゥルメントの名前を変更できませんでした
app-project-trim-failed = オーディオをトリミングできませんでした
app-project-envelope-edit-failed = 波形エンベロープを編集できませんでした
app-project-saved-title = プロジェクトを保存しました
app-project-saved-message = プロジェクトを { $path } に保存しました

## Automation targets

app-automation-missing-effect = 見つからないエフェクト
app-automation-missing-instrument = 見つからないインストゥルメント
app-automation-track = トラック
app-automation-bus = バス
app-automation-master = マスター
app-automation-transport = トランスポート
app-automation-other-group = その他

## Tracks

app-tracks-input-change-failed = トラックの入力を変更できませんでした
app-tracks-samples-audio-only = オーディオサンプルはオーディオトラックにのみドロップできます
app-tracks-move-type-mismatch = { $source ->
    [audio] オーディオ
    [midi] MIDI
   *[automation] オートメーション
}クリップを{ $target ->
    [audio] オーディオ
    [midi] MIDI
   *[automation] オートメーション
}トラックに移動することはできません

## Mixer channel templates

app-mixer-template-save-failed = チャンネルテンプレートを保存できませんでした
app-mixer-template-saved = チャンネルテンプレートを { $path } に保存しました
app-mixer-template-load-failed = チャンネルテンプレートを読み込めませんでした
app-mixer-template-loaded = チャンネルテンプレートを読み込みました
app-mixer-template-skipped = 使用できないプラグインをスキップしました：{ $plugins }
app-track-clone-failed = トラックを複製できませんでした
app-track-cloned = トラックを複製しました
app-track-clone-skipped = 使用できないプラグインをスキップしました：{ $plugins }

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
app-update-notification-message = { -app-name } { $version } が利用できます。上部の「新しいアップデート」をクリックしてインストールしてください。
app-update-dialog-title = { $version } にアップデートしますか？
app-update-dialog-message = { -app-name } { $version } が利用できます (現在のバージョンは { $current })。アップデートをダウンロードしてインストールした後、{ -app-name } が再起動します。
app-update-dialog-install = ダウンロードしてインストール
app-update-dialog-later = 後で
app-update-dialog-release-page = リリースページ
app-update-dialog-installing = アップデートをインストールしています。パスワードの入力を求められることがあります。
app-update-dialog-ready = { -app-name } { $version } の準備ができました。今すぐ再起動してアップデートを完了してください。
app-update-dialog-restart = 今すぐ再起動
app-update-dialog-failed = アップデートに失敗しました: { $reason }
app-update-dialog-unsupported = この { -app-name } は「{ $package }」としてインストールされているため、自身でアップデートできません。インストールしたときと同じ方法でアップデートするか、リリースページから { $version } をダウンロードしてください。
app-update-error-status = アップデートサーバーがステータス { $status } を返しました。
app-update-error-response = アップデートサーバーから読み取れない応答が返されました。
app-update-error-no-package = このリリースには「{ $package }」パッケージがありません。
app-update-error-no-checksum = このリリースには { $file } のチェックサムがありません。
app-update-error-checksum = ダウンロードしたファイルが破損しています: チェックサムが一致しません。
app-update-error-download-size = ファイル全体を受信する前にダウンロードが終了しました。
app-update-error-install = インストーラーが終了コード { $code } で停止しました。
app-update-error-cancelled = ダウンロードはキャンセルされました。
app-update-error-not-ready = アップデートはまだインストールされていません。
app-update-error-restart = 新しいバージョンを起動できませんでした: { $reason }
app-tracks-group-edit-failed = トラックグループを変更できませんでした
app-tracks-clone-other-lanes-title = クリップは元のトラックにのみ配置できます
app-tracks-clone-other-lanes = これらのクリップは複数のトラックからコピーされたため、同じトラックにのみ貼り付けられます。いずれかのトラックをクリックして、もう一度貼り付けてください。
