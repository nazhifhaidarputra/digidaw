## Export ranges

workspace-export-range-whole-song = 整首歌曲
workspace-export-range-loop = 循环区域

## Crash recovery

workspace-recovery-unclean-title = { -app-name } 上次没有正常关闭
workspace-recovery-forced-title = { -app-name } 上次被强制关闭
workspace-recovery-reports-title = 崩溃报告
workspace-recovery-reports-help = 崩溃报告只保存在这台电脑上。反馈问题时，可以导出一份发给我们。
workspace-recovery-nothing = 没有其他可以恢复的内容了。
workspace-recovery-delete-reports = 删除报告
workspace-recovery-auto-saved = 你没保存的工作还在
workspace-recovery-saved-from = “{ $name }”，{ $time }
workspace-recovery-discard = 丢弃
workspace-recovery-recover = 恢复
workspace-recovery-export-report = 导出报告
workspace-recovery-export-dialog = 导出崩溃报告

## Recent projects

workspace-recent-read-failed = 无法读取最近的项目
workspace-recent-empty = 最近没有打开过项目
workspace-recent-clear = 清空最近记录
workspace-recent-clear-failed = 无法清空最近记录
workspace-recent-missing-title = 找不到项目
workspace-recent-missing-message = “{ $name }”已经不在了。要从“打开最近的项目”中移除吗？
workspace-recent-remove-failed = 无法从列表中移除项目

## Unsaved changes

workspace-unsaved-title = 有未保存的更改
workspace-unsaved-message = 关闭前要保存“{ $name }”的更改吗？不保存的话，更改会丢失。
workspace-unsaved-discard = 不保存

## Export panel

workspace-export-title = 导出项目
workspace-export-choose-directory = 请先选择导出到哪个文件夹。
workspace-export-failed = 导出失败
workspace-export-file-name = 文件名
workspace-export-location = 导出位置
workspace-export-select-directory = 选择文件夹...
workspace-export-format = 格式
workspace-export-sample-rate = 采样率
workspace-export-bit-depth = 位深度 / 比特率
workspace-export-tail = 结尾余音
workspace-export-tail-cut = 直接切断
workspace-export-tail-leave = 完整保留
workspace-export-tail-wrap = 接到开头
workspace-export-range = 范围
workspace-export-range-help = 循环区域从歌曲中间开始导出，在它之前开始的音符不会发声。
workspace-export-range-help-midi = 从循环起点开始导出，超出循环区域的音符会在边界处截断。
workspace-export-midi-help = 保存 MIDI 轨道的音符、踏板、弯音、CC 和速度，不包括音频轨道。
workspace-export-open-folder = 导出后打开文件夹
workspace-export-rendering = 正在渲染：{ $percent }%
workspace-export-cancel = 取消导出
workspace-export-start = 导出音频

## Files

workspace-file-type-project = Digidaw 项目 (.dgdaw)
workspace-file-type-karbeat-project = Karbeat 项目 (.karbeat)
workspace-file-type-channel-template = 通道模板 (.effch)
workspace-file-type-audio = { $format } 音频 (.{ $extension })
workspace-file-export = 导出
workspace-file-open-project = 打开项目
workspace-file-save-project = 保存项目
workspace-file-save-template = 保存通道模板
workspace-file-open-template = 加载通道模板
workspace-saving-project = 正在保存项目...
workspace-loading-project = 正在加载项目...
workspace-creating-project = 正在创建项目...
workspace-untitled = 未命名
workspace-sample-folder-dialog = 添加采样文件夹
workspace-mixer-telemetry-unavailable = 混音器电平表不可用
workspace-master-scope-unavailable = 主输出示波器不可用
workspace-master-scope-waveform = 主输出波形，点击切换到频谱。
workspace-master-scope-spectrum = 主输出频谱，点击切换到波形。
workspace-loudness-unavailable = 响度表不可用
workspace-loudness-tooltip = 最终混音的响度和峰值。M：最近 400 毫秒；S：最近 3 秒；I：上次重置以来。点击可重置 I 和峰值。
workspace-loudness-peak = 峰值

## Control panel

workspace-view-tracks = 轨道
workspace-view-piano-roll = 钢琴卷帘
workspace-view-mixer = 混音器
workspace-view-source = 素材
workspace-transport-play = 播放
workspace-transport-pause = 暂停
workspace-transport-stop = 停止
workspace-transport-loop = 循环
workspace-snap-to-grid = 吸附到网格
workspace-follow-playhead = 跟随播放头
workspace-metronome = 节拍器
workspace-count-in = { $bars ->
    [0] 录音前预备拍：关
   *[other] 录音前预备拍：{ $bars } 小节
}
workspace-punch = 插入录音：只在插入区域内录音
workspace-midi-keyboard = MIDI 键盘
workspace-tool-pan-select = 平移/选择
workspace-tool-slice = 切割
workspace-tool-cut = 剪切
workspace-tool-draw = 绘制
workspace-tool-move = 移动
workspace-tool-delete = 删除
workspace-tool-range-select = 范围选择
workspace-tool-select = 选择
workspace-tool-resize = 调整大小
workspace-tool-time-rift = 时间裂隙
workspace-readout-signature = 拍号
workspace-readout-bar = 小节
workspace-readout-beat = 拍
workspace-readout-time = 时间
workspace-readout-count-in = 预备拍
workspace-dock-switch-view = 切换视图
workspace-dock-pick-tool = 选择工具
workspace-dock-more = 更多控件

## Tempo

workspace-tempo = 速度
workspace-tempo-automated-hint = 速度正由自动化控制。这里改的是项目速度，自动化关闭时才会使用。
