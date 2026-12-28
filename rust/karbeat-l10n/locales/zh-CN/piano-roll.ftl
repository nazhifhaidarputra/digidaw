piano-roll-notes-action-failed = { $action ->
    [quantize] 音符量化失败
    [legato] 连奏处理失败
    [humanize] 人性化处理失败
    [chop] 音符切分失败
    [slice] 音符切割失败
    [transpose] 音符移调失败
    [stretch] 音符拉伸失败
    [shift] 音符移动失败
    [draw] 音符绘制失败
    [duplicate] 音符再制失败
   *[edit] 音符编辑失败
}
piano-roll-choose-generator = 请选择用哪个发生器播放这个样式
piano-roll-transport-failed = { $action ->
    [play] 无法播放样式
    [stop] 无法停止样式
    [seek] 无法移动样式播放头
   *[loop] 无法设置循环区域
}
piano-roll-this-pattern-has-no-notes = 这个样式里还没有音符。
piano-roll-velocity = 力度
piano-roll-pitch = 音高
piano-roll-pan = 声像
piano-roll-pattern-loop = 样式循环
piano-roll-clear-loop-region = 清除循环区域
piano-roll-select-region-tool = 区域选择工具
piano-roll-quantize = 量化
piano-roll-quantize-start-times = 量化起始位置
piano-roll-legato = 连奏
piano-roll-humanize = 人性化
piano-roll-chop-into-steps = 按步切分
piano-roll-stretch = 拉伸
piano-roll-longer-1-25 = 延长到 1.25 倍
piano-roll-longer-1-5 = 延长到 1.5 倍
piano-roll-longer-2 = 延长到 2 倍
piano-roll-shorter-0-75 = 缩短到 0.75 倍
piano-roll-shorter-0-5 = 缩短到 0.5 倍
piano-roll-transpose = 移调
piano-roll-up-a-semitone = 升高一个半音
piano-roll-down-a-semitone = 降低一个半音
piano-roll-up-an-octave = 升高一个八度
piano-roll-down-an-octave = 降低一个八度
piano-roll-shift-in-time = 时间移动
piano-roll-left-one-step = 左移一步
piano-roll-right-one-step = 右移一步
piano-roll-note-properties = 音符属性…
piano-roll-copy = 复制
piano-roll-cut = 剪切
piano-roll-paste = 粘贴
piano-roll-more = 更多…
piano-roll-keyboard = 键盘
piano-roll-note-parameters = 音符参数
piano-roll-stop-and-rewind = 停止并回到开头
piano-roll-switch-pattern = 切换样式
piano-roll-grab-alt-1 = 抓取（Alt+1）
piano-roll-draw-stamps-the-last-selection = 绘制：放置上次选中的音符（Alt+2）
piano-roll-delete-alt-3 = 删除（Alt+3）
piano-roll-select-alt-4 = 选择（Alt+4）
piano-roll-select-region-drag-the-ruler = 区域选择：拖动标尺设置循环（Alt+5）
piano-roll-slice-alt-6 = 切割（Alt+6）
piano-roll-stretch-selected-notes-alt-9 = 拉伸所选音符（Alt+9）
piano-roll-pan-alt-7 = 平移（Alt+7）
piano-roll-zoom-alt-8 = 缩放（Alt+8）
piano-roll-zoom-in = 放大
piano-roll-zoom-out = 缩小
piano-roll-shorter-note-rows-alt-scroll = 降低音符行高（Alt+滚轮）
piano-roll-taller-note-rows-alt-scroll = 增加音符行高（Alt+滚轮）
piano-roll-note-tools-quantize-legato-chop = 音符工具：量化、连奏、切分、移调…
piano-roll-snap-step-for-drawing-and = 绘制和移动音符时的吸附步长
piano-roll-grid = 网格
piano-roll-param-draw-hint = 在通道上拖动即可绘制数值。
piano-roll-param-draw-selection = 只会改变选中的 { $count } 个音符。
piano-roll-mixed = 多个值
piano-roll-note-properties-title = 音符属性
piano-roll-note-properties-count = 音符属性 · { $count } 个音符
piano-roll-all-notes = 所有音符
piano-roll-notes-count = { $count } 个音符
piano-roll-midi-controller = MIDI 控制器
piano-roll-octave-key = 八度 { $octave } · 音 { $key }
piano-roll-octave = 八度
piano-roll-range = 音域
piano-roll-follow-track = 跟随轨道
piano-roll-follow-track-help = 选择琴键演奏什么。“跟随轨道”会演奏处于录音准备状态的 MIDI 轨道，没有的话就演奏选中的轨道。
piano-roll-pitch-wheel = 弯音
piano-roll-mod-wheel = 调制
piano-roll-sustain = 延音
piano-roll-sustain-help = 延音踏板。点击可一直踩住，演奏时也可以按住 Tab。
piano-roll-knob-choose = 选择这个旋钮对应的控制器
piano-roll-keyboard-resize = 拖动以调整大小
piano-roll-key = 音
piano-roll-no-pattern-selected = 未选择样式
piano-roll-no-patterns = 还没有样式
piano-roll-choose-pattern = 选择样式
piano-roll-pattern-not-found = 找不到样式
piano-roll-pause = 暂停（空格）
piano-roll-play = 播放样式（空格）
piano-roll-grid-label = 网格{" "}
piano-roll-step-label = 步长{" "}
piano-roll-generator-label = 发生器：
piano-roll-open-plugin-unavailable = 选择插件发生器后才能打开界面
piano-roll-open-plugin = 打开插件界面
piano-roll-scale-label = 音阶{" "}
piano-roll-scale-key = 主音
piano-roll-scale-choose = 要在网格中突出显示的音阶
piano-roll-scale-show = 在网格中突出显示音阶
piano-roll-scale-hide = 不再突出显示音阶
piano-roll-scale-change-failed = 无法更改音阶
piano-roll-scale-major = 大调
piano-roll-scale-natural-minor = 自然小调
piano-roll-scale-harmonic-minor = 和声小调
piano-roll-scale-melodic-minor = 旋律小调
piano-roll-scale-major-pentatonic = 大调五声音阶
piano-roll-scale-minor-pentatonic = 小调五声音阶
piano-roll-scale-blues = 布鲁斯
piano-roll-scale-dorian = 多利亚
piano-roll-scale-phrygian = 弗里几亚
piano-roll-scale-lydian = 利底亚
piano-roll-scale-mixolydian = 混合利底亚
piano-roll-scale-locrian = 洛克里亚
piano-roll-scale-phrygian-dominant = 弗里几亚属音阶
piano-roll-scale-arabian = 阿拉伯（双和声）
piano-roll-scale-persian = 波斯
piano-roll-scale-hungarian-minor = 匈牙利小调
piano-roll-scale-indian-todi = 印度（Todi）
piano-roll-scale-indian-purvi = 印度（Purvi）
piano-roll-scale-hirajoshi = 平调子
piano-roll-scale-in-sen = 阴旋法
piano-roll-scale-whole-tone = 全音阶
piano-roll-scale-diminished = 减音阶
piano-roll-scale-chromatic = 半音阶

## Controller lanes: sustain pedal, pitch bend, and MIDI control changes

piano-roll-controllers = 控制器
piano-roll-controller-choose = 选择要绘制的控制器
piano-roll-controller-pitch-bend = 弯音
piano-roll-controller-modulation = 调制
piano-roll-controller-volume = 音量
piano-roll-controller-expression = 表情
piano-roll-controller-sustain = 延音踏板
piano-roll-controller-sostenuto = 持音踏板
piano-roll-controller-soft = 柔音踏板
piano-roll-controller-brightness = 明亮度
piano-roll-controller-number = CC { $number }
piano-roll-controller-named = { $name } · CC { $number }
piano-roll-controller-other = 其他控制器…
piano-roll-controller-ramp = 数值平滑变化，点击切换为阶梯变化。
piano-roll-controller-hold = 数值阶梯变化，点击切换为平滑变化。
piano-roll-controller-draw-hint = 拖动绘制，右键拖动擦除，按住 Shift 可画直线。
piano-roll-controller-pedal-hint = 拖动踩下踏板，右键拖动松开。
piano-roll-controller-clear = 清空此通道
piano-roll-controller-number-title = 选择 MIDI 控制器
piano-roll-controller-number-label = 控制器编号（0–{ $max }）
piano-roll-controller-edit-failed = 无法编辑控制器通道
