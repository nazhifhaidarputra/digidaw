## Language

settings-language-title = 语言
settings-language-field = 应用语言
settings-language-system = 跟随系统（{ $language }）
settings-language-help = 更改菜单、对话框和提示的语言。插件参数的名称由插件决定，不会改变。
settings-language-change-title = 要更改语言吗？
settings-language-change-warning = 应用的语言马上就要换了。先记住这个菜单在哪儿，免得换完“迷失在翻译中”。确定要更改吗？
settings-language-change-confirm = 更改语言
settings-language-change-failed = 无法更改语言
settings-language-load-failed = 无法加载语言设置

## Settings screen

settings-title = 设置
settings-close = 关闭设置
settings-page-placeholder = 这个页面还没有做好。
settings-menu-general = 常规
settings-menu-general-description = 撤销记录、自动保存、文件夹等常用设置。
settings-menu-host-devices = 主机与设备
settings-menu-host-devices-description = 选择音频主机、播放和录音设备，以及 MIDI 控制器。
settings-menu-project = 项目
settings-menu-project-description = 编辑随项目一起保存的信息。
settings-menu-appearance = 外观
settings-menu-appearance-description = 更换主题、颜色、背景和字体。
settings-menu-audio = 音频
settings-menu-audio-description = 设置 DSP 采样率、块大小和节拍器声音。
settings-menu-key-bindings = 快捷键
settings-menu-key-bindings-description = 查看和修改键盘快捷键。
settings-menu-plugins = 插件
settings-menu-plugins-description = 查找第三方插件，并设置要扫描的文件夹。
settings-menu-logs = 日志
settings-menu-logs-description = 查看最近的日志，并设置记录哪些内容。
settings-menu-info = 关于
settings-menu-info-description = 查看版本、清除缓存、反馈问题。

## General

settings-general-history-limit = 撤销记录上限
settings-general-history-entries = { $count } 条
settings-general-history-help = 上限越低，占用的内存越少。调低后，最早的撤销和重做记录会立即删除；选择“已禁用”会清空全部记录。
settings-general-auto-save = 自动保存
settings-general-auto-save-enable = 启用自动保存
settings-general-auto-save-interval = 自动保存间隔
settings-general-auto-save-help = 自动保存会把没保存的更改另存一份，不会覆盖你的项目文件。万一崩溃了，下次打开 { -app-name } 时可以恢复。
settings-general-interval-seconds = { $count } 秒
settings-general-interval-minutes = { $count } 分钟
settings-general-folders = 文件夹
settings-general-project-folder = 默认项目文件夹
settings-general-project-folder-unset = 未设置。打开和保存时，从系统选择的位置开始。
settings-general-project-folder-choose = 选择默认项目文件夹
settings-general-export-folder = 默认导出文件夹
settings-general-export-folder-unset = 未设置。每次导出时都要选择文件夹。
settings-general-export-folder-choose = 选择默认导出文件夹
settings-general-folder-missing = 这个文件夹已经不在了，所以不会使用。
settings-general-recent-projects = 最近的项目
settings-general-recent-projects-show = 显示最近的项目
settings-general-recent-projects-help = 在“项目”菜单的“打开最近的项目”中显示。隐藏后，列表仍会保留。
settings-general-load-failed = 无法加载设置
settings-general-history-apply-failed = 无法应用记录上限
settings-general-history-update-failed = 无法更新记录上限
settings-general-history-not-saved = 记录上限已生效，但没能保存
settings-general-auto-save-load-failed = 无法加载自动保存设置
settings-general-auto-save-apply-failed = 无法应用自动保存设置
settings-general-auto-save-update-failed = 无法更新自动保存
settings-general-auto-save-not-saved = 自动保存设置已生效，但没能保存
settings-general-folder-choose-failed = 无法选择文件夹
settings-general-folder-save-failed = 无法保存文件夹
settings-general-recent-projects-save-failed = 无法保存最近项目设置

## Audio

settings-audio-description = 这些设置只影响应用内部的音频处理。下面的设备流仅供查看，数值不一样也没关系。
settings-audio-sample-rate = DSP 采样率
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP 块大小
settings-audio-frames = { $count } 帧
settings-audio-block-latency = 一个 DSP 块约 { $milliseconds } 毫秒。块越小，延迟越低，但 CPU 负担越重。
settings-audio-applying = 正在应用…
settings-audio-revert = 还原
settings-audio-metronome = 节拍器声音
settings-audio-metronome-default = 默认节拍声
settings-audio-metronome-choose = 选择声音
settings-audio-metronome-use-default = 使用默认
settings-audio-metronome-help = 你选的声音在弱拍上按原样播放，在每小节第一拍上高一个八度。下一拍响起时，上一拍的声音会停止。
settings-audio-device-stream = 设备流（仅供查看）
settings-audio-device-stream-starting = 正在启动设备流…
settings-audio-device-output = 输出：{ $device }
settings-audio-device-sample-rate = 设备采样率：{ $value } Hz
settings-audio-device-buffer = 设备回调缓冲区：{ $count } 帧
settings-audio-device-channels = 声道数：{ $count }
settings-audio-reset-title = DSP 设置已重置
settings-audio-reset-message = 之前保存的 DSP 数值不受支持，已恢复为默认值。
settings-audio-initialize-failed = 无法初始化 DSP 设置
settings-audio-apply-failed = 无法应用 DSP 设置
settings-audio-not-saved = DSP 设置已生效，但没能保存

## Host & Devices

settings-host-description = 选择播放声音的设备，以及音频轨道录音用的设备。
settings-host-audio-host = 音频主机
settings-host-system-default = 系统默认
settings-host-output-device = 输出设备
settings-host-system-default-output = 系统默认输出
settings-host-current-default = { $device }（当前默认）
settings-host-audio-input = 音频输入
settings-host-input-enable = 启用音频输入
settings-host-input-help = 让音频轨道可以录制和监听输入设备。把轨道设为录音准备时会自动开启。
settings-host-input-device = 输入设备
settings-host-system-default-input = 系统默认输入
settings-host-input-retry = 重新查找输入设备
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } 声道
settings-host-retry = 重新查找设备
settings-host-fallback-active = { $reason } 目前使用系统默认输出播放。
settings-host-active-stream = 当前设备流
settings-host-active-stream-summary = { $rate } Hz · { $frames } 帧 · { $channels } 声道
settings-host-output-load-failed = 无法加载输出设置
settings-host-input-load-failed = 无法加载输入设置
settings-host-discover-hosts-failed = 找不到音频主机
settings-host-saved-host-unavailable = 你选择的音频主机不可用。
settings-host-saved-output-unavailable = 你选择的输出设备不可用。
settings-host-output-fallback-title = 音频输出已切换
settings-host-output-fallback-message = { $reason } 先改用系统默认输出。
settings-host-output-replaced-title = 正在其他设备上播放
settings-host-output-replaced-message = 你选择的输出不可用，现在用 { $device } 播放。
settings-host-output-replaced-reason = 原因：{ $reason }
settings-host-output-replaced-retry = 再试试我选的输出
settings-host-output-replaced-retry-failed = 还是无法切换到你选择的输出
settings-host-input-enabled-not-saved = 音频输入已开启，但设置没能保存
settings-host-input-fallback-title = 音频输入已切换
settings-host-input-fallback-message = 你选择的输入设备不可用，先改用系统默认输入。
settings-host-input-change-failed = 无法更改音频输入
settings-host-input-not-saved = 音频输入已更改，但没能保存
settings-host-midi = MIDI 控制器
settings-host-midi-help = 开启的控制器可以演奏和录制处于录音准备状态的 MIDI 轨道；没有这样的轨道时，就演奏选中的轨道。
settings-host-midi-none = 没有找到 MIDI 控制器，接上后就会显示在这里。
settings-host-midi-unavailable = 连接不上，可能正被其他应用占用。
settings-host-midi-load-failed = 无法加载 MIDI 控制器设置
settings-host-midi-change-failed = 无法更改 MIDI 控制器
settings-host-midi-not-saved = MIDI 控制器已更改，但没能保存
settings-host-discover-outputs-failed = 找不到输出设备
settings-host-output-change-failed = 无法更改音频输出
settings-host-output-not-saved = 音频输出已更改，但没能保存

## Project

settings-project-image-open-failed = 无法打开图片
settings-project-cover-save-failed = 无法保存封面
settings-project-updated = 项目信息已更新
settings-project-title = 标题
settings-project-title-required = 请填写标题
settings-project-author = 作者
settings-project-author-help = 有多位作者时，用 ; 隔开
settings-project-genre = 流派
settings-project-version = 项目版本
settings-project-description = 描述
settings-project-created-at = 创建时间
settings-project-saving = 正在保存…
settings-project-save = 保存项目信息
settings-project-cover = 封面图片
settings-project-cover-help = 随导出的音频一起保存的正方形图片
settings-project-cover-choose = 选择图片…
settings-project-cover-replace = 替换…
settings-project-changed-banner = 你的修改还没保存，但项目已经有了变动。
settings-project-keep-edits = 保留我的修改
settings-project-reload = 重新加载项目

## Appearance

settings-appearance-color-theme = 配色主题
settings-appearance-load-theme = 加载 JSON 主题
settings-appearance-color-theme-help = 每个配色主题都有自己的亮度和颜色。想使用主题模式和强调色，请选择“默认”。
settings-appearance-theme-mode = 主题模式
settings-appearance-mode-system = 跟随系统
settings-appearance-mode-light = 浅色
settings-appearance-mode-dark = 深色
settings-appearance-accent = 强调色
settings-appearance-background = 工作区背景
settings-appearance-background-default = 默认背景
settings-appearance-background-choose = 选择图片
settings-appearance-background-crop = 图片裁剪
settings-appearance-background-crop-preview = 预览
settings-appearance-background-crop-help = 在框内拖动可以移动，拖动四角可以调整大小。预览的比例和窗口一致。
settings-appearance-background-crop-reset = 显示整张图片
settings-appearance-background-fit = 图片显示方式
settings-appearance-background-opacity = 背景不透明度：{ $percent }%
settings-appearance-font = 应用字体
settings-appearance-font-system = 系统字体
settings-appearance-font-system-named = 系统字体（{ $family }）
settings-appearance-font-default = { $family }（默认）
settings-appearance-font-file = 字体文件：{ $file }
settings-appearance-font-search = 搜索字体
settings-appearance-font-choose = 选择 TTF 或 OTF
settings-appearance-assets-help = { -app-name } 会直接从原位置读取你的文件。如果文件被移动或删除，就会恢复默认外观。
settings-appearance-theme = 主题
settings-appearance-theme-remove = 移除主题
settings-appearance-theme-remove-title = 要移除这个配色主题吗？
settings-appearance-theme-remove-message = “{ $name }”会从主题菜单中移除。{ $active ->
    [yes] 你正在使用这个主题，所以 { -app-name } 会换回默认主题。
   *[no] {""}
}

    文件 { $file } 不会被删除，以后可以用“加载 JSON 主题”重新添加。
settings-appearance-palette-purple = 紫色
settings-appearance-palette-blue = 蓝色
settings-appearance-palette-teal = 蓝绿色
settings-appearance-palette-orange = 橙色
settings-appearance-palette-red = 红色
settings-appearance-palette-green = 绿色
settings-appearance-palette-pink = 粉色
settings-appearance-palette-cyan = 青色
settings-appearance-palette-indigo = 靛蓝
settings-appearance-palette-amber = 琥珀色
settings-appearance-palette-lime = 青柠色
settings-appearance-palette-magenta = 品红
settings-appearance-palette-graphite = 石墨色
settings-appearance-fit-cover = 铺满
settings-appearance-fit-contain = 完整显示
settings-appearance-fit-fill = 拉伸
settings-appearance-load-failed = 无法加载外观设置
settings-appearance-background-unavailable-title = 找不到背景图片
settings-appearance-background-unavailable-message = 你选择的背景图片不可用，已改用默认背景。
settings-appearance-font-unavailable-title = 找不到字体
settings-appearance-font-unavailable-default-message = 你选择的字体不可用，已改用默认字体。
settings-appearance-theme-unavailable-title = 有配色主题无法使用
settings-appearance-theme-unavailable-message = { $count } 个配色主题文件丢失或已失效，已从主题菜单中移除。
settings-appearance-theme-apply-failed = 无法应用配色主题
settings-appearance-theme-choose-failed = 无法选择配色主题
settings-appearance-theme-load-failed = 无法加载配色主题
settings-appearance-theme-remove-failed = 无法移除配色主题
settings-appearance-background-choose-failed = 无法选择背景图片
settings-appearance-font-choose-failed = 无法选择字体
settings-appearance-font-load-failed = 无法加载字体
settings-appearance-not-saved = 外观已更改，但没能保存

## Key bindings

settings-keys-search = 搜索命令
settings-keys-reset-all = 全部重置
settings-keys-no-match = 没有找到相关命令。
settings-keys-capture-hint = { $hint } 按 Esc 取消。
settings-keys-reset-all-title = 要重置所有快捷键吗？
settings-keys-reset-all-message = 所有命令都会恢复默认快捷键。
settings-keys-default = 默认：{ $chord }
settings-keys-reset = 重置 { $command }
settings-keys-change = 更改
settings-keys-change-title = 更改 { $command }
settings-keys-press = 请按下新的快捷键

## Plugins

settings-plugins-description = { -app-name } 会记住找到的插件，只在你需要时才扫描。每个插件都在单独的进程中检查，就算插件出错也不会让应用崩溃。
settings-plugins-additional-folders = 另外扫描的文件夹
settings-plugins-no-additional-folders = 还没有添加文件夹。
settings-plugins-add-folder = 添加文件夹
settings-plugins-system-folders = 扫描的系统文件夹
settings-plugins-no-system-folders = 当前系统没有标准的插件文件夹。
settings-plugins-timeout = 每个插件的时限
settings-plugins-scanning = 正在扫描…
settings-plugins-scan-now = 立即扫描
settings-plugins-cancelling = 正在取消…
settings-plugins-cancel-scan = 取消扫描
settings-plugins-retry-failed = 重试失败或被屏蔽的插件
settings-plugins-preparing = 正在准备扫描…
settings-plugins-progress = 已检查 { $completed }/{ $total } 个模块 · 找到 { $count } 个插件
settings-plugins-scan-cancelled = 扫描已取消，列表中保留了 { $count } 个插件。
settings-plugins-scan-complete = 扫描完成，找到 { $count } 个插件。
settings-plugins-failures = { $count } 个插件扫描失败
settings-plugins-external-catalog = 外部插件
settings-plugins-catalog-summary = { $available } 个可用，{ $unavailable } 个不可用
settings-plugins-remove-folder = 移除文件夹
settings-plugins-folder-choose = 选择插件文件夹
settings-plugins-initialize-failed = 无法初始化插件设置
settings-plugins-folder-choose-failed = 无法选择插件文件夹
settings-plugins-save-failed = 无法保存插件设置
settings-plugins-scan-failed = 插件扫描失败
settings-plugins-cancel-failed = 无法取消插件扫描

## Logs

settings-logs-description = 这里显示应用（Flutter）和音频引擎（Rust）的日志，每条都标明了来源。
settings-logs-capture-level = 记录级别
settings-logs-retained = 保留条数
settings-logs-search = 搜索日志
settings-logs-display-level = 显示级别
settings-logs-source = 来源
settings-logs-source-all = 全部
settings-logs-resume = 恢复显示
settings-logs-pause = 暂停显示
settings-logs-copy = 复制筛选结果
settings-logs-export = 导出筛选结果
settings-logs-count = 显示 { $shown } 条 • 已记录 { $captured }/{ $maximum } 条{ $paused ->
    [yes] {" "}• 显示已暂停
   *[no] {""}
}
settings-logs-empty = 没有符合条件的日志。
settings-logs-copy-failed = 无法复制日志
settings-logs-copied = 已复制筛选后的日志
settings-logs-export-failed = 无法导出日志
settings-logs-exported = 日志已导出到 { $path }
settings-logs-export-dialog = 导出 { -app-name } 日志
settings-logs-clear-title = 要清除日志吗？
settings-logs-clear-message = 这里显示的日志会全部清除。
settings-logs-clear-confirm = 清除日志
settings-logs-load-failed = 无法加载日志设置
settings-logs-not-saved = 日志设置已生效，但没能保存

## Info

settings-info-description = { -app-name } 是一款基于 Flutter 和 Rust 的跨平台数字音频工作站。
settings-info-application = 应用
settings-info-version-unavailable = 无法获取版本信息。
settings-info-name = 名称
settings-info-version = 版本
settings-info-distribution = 软件包
settings-info-distribution-debian = Debian 软件包 (.deb)
settings-info-distribution-rpm = RPM 软件包
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = 压缩包 (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows 安装程序
settings-info-distribution-windows-portable = Windows 便携版 (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = 从源代码构建
settings-info-cache = 缓存
settings-info-cache-size = 大小
settings-info-cache-clearable = 可清除
settings-info-cache-help = 会删除已关闭项目留下的音频和以前渲染的内容。插件列表、项目封面，以及当前项目正在用的文件都会保留。
settings-info-cache-clear = 清除缓存
settings-info-cache-clear-title = 要清除缓存吗？
settings-info-cache-clear-message = 将永久删除 { $size } 的残留文件，已保存的项目不受影响。
settings-info-cache-cleared = 缓存已清除，腾出了 { $size } 空间
settings-info-cache-clear-failed = 无法清除缓存
settings-info-cache-unavailable = 无法读取缓存大小。
settings-info-report-bug = 反馈问题
settings-info-report-bug-help = 请写明 { -app-name } 版本、操作系统、复现步骤、预期的结果和实际发生的情况，有日志的话也请一并附上。
settings-info-copy-url = 复制反馈链接
settings-info-copy-url-failed = 无法复制链接
settings-info-url-copied = 反馈链接已复制

## Cover art and file dialogs

settings-cover-crop-title = 裁剪封面
settings-cover-crop-help = 拖动可移动，滚动或双指捏合可缩放
settings-cover-crop-use = 使用这张图片
settings-project-cover-dialog = 选择封面图片
settings-audio-metronome-dialog = 选择节拍器声音
settings-audio-metronome-setting-load-failed = 无法加载节拍器声音设置
settings-audio-metronome-unavailable-title = 找不到节拍器声音
settings-audio-metronome-unavailable-message = 你选择的节拍器声音不可用，已改用默认节拍声。
settings-audio-metronome-choose-failed = 无法选择节拍器声音
settings-audio-metronome-load-failed = 无法加载节拍器声音
settings-audio-metronome-restore-failed = 无法恢复默认节拍器声音
settings-audio-metronome-not-saved = 节拍器声音已更改，但没能保存
settings-appearance-background-dialog = 选择工作区背景
settings-appearance-font-dialog = 选择应用字体
settings-appearance-theme-dialog = 选择配色主题
settings-appearance-theme-too-large = 配色主题文件超过 1 MB

## Color theme files

settings-theme-invalid = 无效的配色主题：
settings-theme-invalid-json = 该文件不是有效的 JSON：{ $reason }
settings-theme-not-object = 主题必须是一个 JSON 对象。
settings-theme-unknown-field = 未知字段“{ $field }”。
settings-theme-missing-field = 缺少“{ $field }”。
settings-theme-colors-not-object = “colors”必须是由颜色角色组成的对象。
settings-theme-name-not-text = “name”必须是文本。
settings-theme-name-empty = “name”不能为空。
settings-theme-name-too-long = “name”最多 { $maximum } 个字符。
settings-theme-brightness-invalid = “brightness”必须是“light”或“dark”。
settings-theme-missing-color = 缺少必需的颜色“{ $role }”。
settings-theme-color-invalid = 颜色“{ $role }”必须写成“#RRGGBB”或“#RRGGBBAA”。
settings-theme-unknown-color = 未知颜色“{ $role }”。
