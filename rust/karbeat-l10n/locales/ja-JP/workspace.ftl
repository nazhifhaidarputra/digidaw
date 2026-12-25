## Export ranges

workspace-export-range-whole-song = 曲全体
workspace-export-range-loop = ループ範囲

## Crash recovery

workspace-recovery-unclean-title = { -app-name } は正しく終了しませんでした
workspace-recovery-forced-title = { -app-name } は強制終了されました
workspace-recovery-reports-title = クラッシュレポート
workspace-recovery-reports-help = クラッシュレポートはこのコンピューター内に保存されます。不具合を報告するときは書き出して共有してください。
workspace-recovery-nothing = 復元するものはもうありません。
workspace-recovery-delete-reports = レポートを削除
workspace-recovery-auto-saved = 未保存の作業が自動保存されています
workspace-recovery-saved-from = { $time } の「{ $name }」
workspace-recovery-discard = 破棄
workspace-recovery-recover = 復元
workspace-recovery-export-report = レポートを書き出す
workspace-recovery-export-dialog = クラッシュレポートを書き出す

## Recent projects

workspace-recent-read-failed = 最近のプロジェクトを読み込めませんでした
workspace-recent-empty = 最近のプロジェクトはありません
workspace-recent-clear = 履歴を消去
workspace-recent-clear-failed = 最近のプロジェクトを消去できませんでした
workspace-recent-missing-title = プロジェクトが見つかりません
workspace-recent-missing-message = 「{ $name }」は存在しません。「最近使ったプロジェクト」から削除しますか？
workspace-recent-remove-failed = 最近のプロジェクトから削除できませんでした

## Unsaved changes

workspace-unsaved-title = 未保存の変更
workspace-unsaved-message = 閉じる前に「{ $name }」の変更を保存しますか？保存しない変更は失われます。
workspace-unsaved-discard = 保存しない

## Export panel

workspace-export-title = プロジェクトを書き出す
workspace-export-choose-directory = 先に書き出し先のフォルダーを選択してください。
workspace-export-failed = 書き出しに失敗しました
workspace-export-file-name = ファイル名
workspace-export-location = 書き出し先
workspace-export-select-directory = フォルダーを選択...
workspace-export-format = 形式
workspace-export-sample-rate = サンプルレート
workspace-export-bit-depth = ビット深度 / ビットレート
workspace-export-tail = 末尾の扱い
workspace-export-tail-cut = 残りをカット
workspace-export-tail-leave = 残りを残す
workspace-export-tail-wrap = 残りを先頭へ回す
workspace-export-range = 範囲
workspace-export-range-help = ループ範囲の書き出しは曲の途中から始まります。範囲より前に始まったノートは鳴りません。
workspace-export-range-help-midi = ループ範囲の書き出しはループの先頭から始まります。範囲の端を越えるノートはそこで切られます。
workspace-export-midi-help = MIDIトラックのノート、ペダル、ピッチベンド、CC、テンポを保存します。オーディオトラックは含まれません。
workspace-export-open-folder = 書き出し後にフォルダーを開く
workspace-export-rendering = レンダリング中：{ $percent }%
workspace-export-cancel = 書き出しをキャンセル
workspace-export-start = オーディオを書き出す

## Files

workspace-file-type-project = Digidaw プロジェクト (.dgdaw)
workspace-file-type-karbeat-project = Karbeat プロジェクト (.karbeat)
workspace-file-type-channel-template = チャンネルテンプレート (.effch)
workspace-file-type-audio = { $format } オーディオ (.{ $extension })
workspace-file-export = 書き出し
workspace-file-open-project = プロジェクトを開く
workspace-file-save-project = プロジェクトを保存
workspace-file-save-template = チャンネルテンプレートを保存
workspace-file-open-template = チャンネルテンプレートを読み込む
workspace-saving-project = プロジェクトを保存中...
workspace-loading-project = プロジェクトを読み込み中...
workspace-creating-project = プロジェクトを作成中...
workspace-untitled = 無題
workspace-sample-folder-dialog = サンプルフォルダーを追加
workspace-mixer-telemetry-unavailable = ミキサーの計測データを取得できません
workspace-master-scope-unavailable = マスター出力スコープを利用できません
workspace-master-scope-waveform = マスター出力の波形。クリックでスペクトルを表示します。
workspace-master-scope-spectrum = マスター出力のスペクトル。クリックで波形を表示します。
workspace-loudness-unavailable = ラウドネスメーターを利用できません
workspace-loudness-tooltip = 最終ミックスのラウドネスとピーク。M：直近400 ms、S：直近3秒、I：前回のリセット以降。クリックでIとピークをリセットします。
workspace-loudness-peak = ピーク

## Control panel

workspace-view-tracks = トラック
workspace-view-piano-roll = ピアノロール
workspace-view-mixer = ミキサー
workspace-view-source = ソース
workspace-transport-play = 再生
workspace-transport-pause = 一時停止
workspace-transport-stop = 停止
workspace-transport-loop = ループ
workspace-snap-to-grid = グリッドにスナップ
workspace-follow-playhead = 再生位置に追従
workspace-metronome = メトロノーム
workspace-count-in = { $bars ->
    [0] 録音前のカウントイン：オフ
   *[other] 録音前のカウントイン：{ $bars } 小節
}
workspace-punch = パンチイン／アウト：パンチ範囲内だけを録音
workspace-midi-keyboard = MIDI 鍵盤
workspace-tool-pan-select = 移動/選択
workspace-tool-slice = 分割
workspace-tool-cut = カット
workspace-tool-draw = 描画
workspace-tool-move = 移動
workspace-tool-delete = 削除
workspace-tool-range-select = 範囲選択
workspace-tool-select = 選択
workspace-tool-resize = サイズ変更
workspace-tool-time-rift = タイムリフト
workspace-readout-signature = 拍子
workspace-readout-bar = 小節
workspace-readout-beat = 拍
workspace-readout-time = 時間
workspace-readout-count-in = カウント
workspace-dock-switch-view = 表示を切り替え
workspace-dock-pick-tool = ツールを選択
workspace-dock-more = その他のコントロール

## Tempo

workspace-tempo = テンポ
workspace-tempo-automated-hint = テンポはテンポオートメーションが制御しています。変更するとプロジェクトのテンポが設定され、オートメーションがオフの間はそのテンポで再生されます。
