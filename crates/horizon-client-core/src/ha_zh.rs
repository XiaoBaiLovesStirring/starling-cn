//! Simplified Chinese for the in-app launcher's hardcoded English strings (shared
//! by horizon-client and horizon-client-lib, which both draw through ui_theme).
//!
//! ha_launcher's interface text is literal English at its draw sites (unlike the
//! rest of the client, which goes through the lang files). This table maps the
//! exact drawn strings to Chinese; [`translate`] is applied in `ui_theme`'s
//! layout choke point when the game's language is Chinese, so measures and
//! draws stay consistent. A string the table lacks draws as it is, so player
//! content (world and profile names, mod summaries) is never touched and
//! English builds are unaffected.

/// The exact-string table. Entries the launcher formats before drawing
/// (`{}` holes filled) cannot match; [`pattern`] covers the visible ones.
fn table(text: &str) -> Option<&'static str> {
    match text {
        // -- Navigation & common buttons ------------------------------------
        "Play" => Some("开始游戏"),
        "Mods" => Some("模组"),
        "Packs" => Some("资源包"),
        "Resource Pack" => Some("资源包"),
        "Resource Packs" => Some("资源包"),
        "Resource packs" => Some("资源包"),
        "Shaders" => Some("光影"),
        "Shader packs" => Some("光影包"),
        "Shader Packs" => Some("光影包"),
        "Installed" => Some("已安装"),
        "Install" => Some("安装"),
        "Settings" => Some("设置"),
        "Skins" => Some("皮肤"),
        "GitHub" => Some("GitHub"),
        "Back" => Some("返回"),
        "Next" => Some("下一个"),
        "Previous" => Some("上一个"),
        "Close" => Some("关闭"),
        "Cancel" => Some("取消"),
        "Delete" => Some("删除"),
        "Rename" => Some("重命名"),
        "Export" => Some("导出"),
        "Import" => Some("导入"),
        "Import file" => Some("导入文件"),
        "Import .hmod" => Some("导入 .hmod"),
        "Import Mod" => Some("导入模组"),
        "Import Pack" => Some("导入资源包"),
        "Open folder" => Some("打开文件夹"),
        "Open Files" => Some("打开文件管理"),
        "Open Reports" => Some("打开报告"),
        "Open browser" => Some("打开浏览器"),
        "Search" => Some("搜索"),
        "Clear" => Some("清空"),
        "Copy" => Some("复制"),
        "Copied" => Some("已复制"),
        "Cut" => Some("剪切"),
        "Paste" => Some("粘贴"),
        "Pasted" => Some("已粘贴"),
        "Apply" => Some("应用"),
        "Save Name" => Some("存档名称"),
        "Verify" => Some("验证"),
        "Resolve" => Some("处理"),
        "Remove" => Some("移除"),
        "Replace" => Some("替换"),
        "Keep both" => Some("两个都保留"),
        "Retry" => Some("重试"),
        "Try again" => Some("重试"),
        "Done" => Some("完成"),
        "Done editing" => Some("完成编辑"),
        "Ready" => Some("就绪"),
        "Ready to play" => Some("可以开始游戏"),
        "Extract" => Some("解压"),
        "Details" => Some("详情"),
        "Download" => Some("下载"),
        "Downloaded" => Some("已下载"),
        "Download cancelled" => Some("下载已取消"),
        "Download cancelled." => Some("下载已取消。"),
        "Paused" => Some("已暂停"),
        "Exit" => Some("退出"),
        "Exit Starling?" => Some("退出 Starling？"),
        "Reset Default" => Some("恢复默认"),
        "View Summary" => Some("查看摘要"),
        "Refresh Cloud Profile" => Some("刷新云端档案"),
        "Off" => Some("关"),
        "On" => Some("开"),
        "Enabled" => Some("已启用"),
        "Optional" => Some("可选"),
        "Unknown" => Some("未知"),
        "All" => Some("全部"),
        "None — last session exited cleanly with zero unhandled errors." => {
            Some("无——上次会话正常退出，没有任何未处理的错误。")
        }

        // -- Home & setup ----------------------------------------------------
        "Your Java worlds" => Some("你的 Java 版世界"),
        "Your Java worlds, on Android" => Some("你的 Java 版世界，就在安卓上"),
        "Set up Starling" => Some("设置 Starling"),
        "Play Minecraft 26.3" => Some("启动 Minecraft 26.3"),
        "Starting Starling…" => Some("正在启动 Starling…"),
        "Opening setup…" => Some("正在打开设置向导…"),
        "What should open after setup?" => Some("设置完成后打开什么？"),
        "Open directly in the game" => Some("直接进入游戏"),
        "Starling opens in the launcher." => Some("Starling 将在启动器中打开。"),
        "Change this later in Settings > Launcher." => Some("之后可以在“设置 > 启动器”里修改。"),
        "Getting your game ready" => Some("正在为你的游戏做准备"),
        "Game preparation cancelled." => Some("游戏准备已取消。"),
        "Preparing worlds and registries" => Some("正在准备世界与注册表"),
        "Unpacking verified files" => Some("正在解压已校验的文件"),
        "Downloading game resources and sound" => Some("正在下载游戏资源与声音"),
        "Checking Minecraft version" => Some("正在检查 Minecraft 版本"),
        "Downloading Java Edition 26.3 client.jar" => Some("正在下载 Java 版 26.3 的 client.jar"),
        "Downloading touch controls" => Some("正在下载触控布局"),
        "Finishing installation" => Some("即将完成安装"),
        "Singleplayer / Tap to set" => Some("单机游戏 / 点击设置"),
        "Quick-join server address" => Some("快速加入服务器地址"),
        "Optional server IP:port to connect immediately on Play" => {
            Some("可选的服务器 IP:端口，点击开始游戏时直接连接")
        }
        "SERVER IP" => Some("服务器 IP"),
        "Each profile isolates its own worlds, mods and options" => {
            Some("每个档案的世界、模组和设置彼此独立")
        }
        "Isolated game profiles, CPU worker threads, RAM cache & direct server launch" => {
            Some("独立游戏档案、CPU 工作线程、内存缓存与服务器直连")
        }
        "Each profile keeps its own game settings and saves." => Some("每个档案都有独立的游戏设置和存档。"),
        "Separate saves, mods and packs" => Some("存档、模组和资源包相互独立"),
        "Create profile" => Some("创建档案"),
        "Create Profile {}" => Some("创建档案 {}"),
        "Choose profile" => Some("选择档案"),
        "Default profile" => Some("默认档案"),
        "Default profile (Never changed)" => Some("默认档案（从不更换）"),
        "Active game profile" => Some("当前游戏档案"),
        "Delete profile?" => Some("删除档案？"),
        "Deletes its worlds, mods, packs and settings. This cannot be undone." => {
            Some("将删除其中的世界、模组、资源包和设置，且无法恢复。")
        }
        "Profile File Manager" => Some("档案文件管理器"),
        "Profile Root" => Some("档案根目录"),
        "World backup & file manager" => Some("世界备份与文件管理"),
        "World Files" => Some("世界文件"),
        "World Data" => Some("世界数据"),
        "Worlds" => Some("世界"),
        "Screenshots" => Some("截图"),
        "Screenshot gallery" => Some("截图相册"),
        "Shots" => Some("截图"),
        "Pictures" => Some("图片"),
        "Reports" => Some("报告"),
        "Library" => Some("库"),
        "Configuration" => Some("配置"),
        "Manifest" => Some("清单"),
        "Metadata" => Some("元数据"),
        "Root" => Some("根目录"),
        "File" => Some("文件"),
        "Folder" => Some("文件夹"),
        "New Folder" => Some("新建文件夹"),
        "Create Folder" => Some("新建文件夹"),
        "Create New Folder" => Some("新建文件夹"),
        "FOLDER NAME" => Some("文件夹名称"),
        "NEW NAME" => Some("新名称"),
        "Enter folder name" => Some("输入文件夹名称"),
        "Enter new filename" => Some("输入新的文件名"),
        "Enter a name" => Some("输入名称"),
        "Rename File or Folder" => Some("重命名文件或文件夹"),
        "Confirm Delete" => Some("确认删除"),
        "Delete selected item?" => Some("删除所选项目？"),
        "This folder is empty" => Some("此文件夹为空"),
        "This name is reserved by the Horizon launcher." => Some("该名称被 Horizon 启动器保留。"),
        "Hidden or system names starting with '.' are not allowed." => {
            Some("不允许以“.”开头的隐藏名或系统名。")
        }
        "Name cannot be empty." => Some("名称不能为空。"),
        "Name is too long." => Some("名称过长。"),
        "Name cannot contain slashes or special path characters." => {
            Some("名称不能包含斜杠或特殊路径字符。")
        }
        "An item named '{}' already exists." => Some("已存在同名项目“{}”。"),
        "Select one or more files or folders first." => Some("请先选择一个或多个文件或文件夹。"),
        "Select a single file or folder to rename." => Some("重命名一次只能选择一个文件或文件夹。"),
        "Select a file to export." => Some("请选择要导出的文件。"),
        "Select one or more items to delete." => Some("请选择要删除的项目。"),
        "No items selected to delete." => Some("没有选中要删除的项目。"),
        "Built-in profile root folders cannot be renamed." => Some("内置档案根文件夹无法重命名。"),
        "Built-in profile root folders cannot be deleted." => Some("内置档案根文件夹无法删除。"),
        "Protected" => Some("受保护"),
        "File exists" => Some("文件已存在"),
        "File already exists: choose Keep both, Replace or Cancel" => {
            Some("文件已存在：请选择“两个都保留”“替换”或“取消”")
        }
        "Binary file (text preview is enabled for .txt, .toml, and .json files)." => {
            Some("二进制文件（.txt、.toml 和 .json 文件可预览文本）。")
        }
        "Fits more rows on screen" => Some("一屏显示更多行"),
        "Sort: Name" => Some("排序：名称"),
        "Sort: Size" => Some("排序：大小"),
        "Sort: Type" => Some("排序：类型"),
        "Sort: Status" => Some("排序：状态"),
        "Calculating..." => Some("正在计算…"),
        "Checking archive..." => Some("正在检查压缩包…"),

        // -- Accounts & sign-in ----------------------------------------------
        "Accounts" => Some("账户"),
        "Your accounts" => Some("你的账户"),
        "Account" => Some("账户"),
        "Add account" => Some("添加账户"),
        "Add-on operation failed: {e}" => Some("插件操作失败：{e}"),
        "Choose how you want to play" => Some("选择你的登录方式"),
        "Choose an account or play offline" => Some("选择账户或离线游玩"),
        "Microsoft" => Some("Microsoft"),
        "Microsoft account" => Some("Microsoft 账户"),
        "Microsoft and Xbox sign-in" => Some("Microsoft 与 Xbox 登录"),
        "Xbox and Minecraft" => Some("Xbox 与 Minecraft"),
        "Xbox and Minecraft profile" => Some("Xbox 与 Minecraft 档案"),
        "Ely.by account" => Some("Ely.by 账户"),
        "Alternative auth" => Some("第三方验证"),
        "Offline" => Some("离线"),
        "Offline profile" => Some("离线档案"),
        "Offline player" => Some("离线玩家"),
        "Offline / Sign in" => Some("离线 / 登录"),
        "Play without signing in" => Some("不登录直接游玩"),
        "Saved accounts" => Some("已保存的账户"),
        "Switch account" => Some("切换账户"),
        "Switch Microsoft account" => Some("切换 Microsoft 账户"),
        "Sign out" => Some("退出登录"),
        "Signed out" => Some("已退出登录"),
        "Signed out. Offline play is available." => Some("已退出登录，可以离线游玩。"),
        "Sign in to Ely.by" => Some("登录 Ely.by"),
        "Sign in with browser" => Some("通过浏览器登录"),
        "Restart browser sign-in" => Some("重新开始浏览器登录"),
        "Signing in..." => Some("正在登录…"),
        "Requesting a sign-in code..." => Some("正在请求登录代码…"),
        "Contacting account service..." => Some("正在连接账户服务…"),
        "Synchronizing with account service..." => Some("正在与账户服务同步…"),
        "SIGN-IN CODE" => Some("登录代码"),
        "Device code" => Some("设备代码"),
        "Copy code" => Some("复制代码"),
        "Copy code and open browser" => Some("复制代码并打开浏览器"),
        "Code copied. Paste it on the Microsoft page." => Some("代码已复制，请粘贴到 Microsoft 页面。"),
        "You sign in inside Microsoft's browser; this app never sees your password." => {
            Some("你在 Microsoft 的浏览器里登录，本应用不会接触你的密码。")
        }
        "Credentials go only to authserver.ely.by" => Some("凭据只会发送到 authserver.ely.by"),
        "Register our Microsoft public client application first, then enter its client ID." => {
            Some("请先注册我们的 Microsoft 公共客户端应用，然后输入它的客户端 ID。")
        }
        "Unexpected Microsoft sign-in URL." => Some("Microsoft 登录地址异常。"),
        "Request Minecraft API approval" => Some("请求 Minecraft API 授权"),
        "Password" => Some("密码"),
        "Username or email" => Some("用户名或邮箱"),
        "Two-factor code" => Some("两步验证码"),
        "Player name" => Some("玩家名称"),
        "A local name for single-player and LAN" => Some("用于单机和局域网的本地名称"),
        "Use offline account" => Some("使用离线账户"),
        "This name is local; it is not an online identity." => Some("此名称仅限本地，不是在线身份。"),
        "Your account is saved on this device. Sessions renew automatically." => {
            Some("账户保存在本设备上，会话会自动续期。")
        }
        "Back to accounts" => Some("返回账户"),
        "Back to the profiles" => Some("返回档案列表"),
        "Sign in required for {name}" => Some("{name} 需要重新登录"),
        "Sign-in required for {name}" => Some("{name} 需要重新登录"),
        "Sign in to use {name}" => Some("登录后才能使用 {name}"),

        // -- Mods / catalog / browser ----------------------------------------
        "Search mods or paste .hmod HTTPS link..." => Some("搜索模组或粘贴 .hmod 链接…"),
        "Search installed mods, packs & shaders..." => Some("搜索已安装的模组、资源包和光影…"),
        "Search catalog..." => Some("搜索内容库…"),
        "Searching... You can switch tabs while results load." => {
            Some("搜索中…结果加载时可以切换标签页。")
        }
        "The mod registry answered 404." => Some("模组仓库返回了 404。"),
        "Modrinth" => Some("Modrinth"),
        "CurseForge" => Some("CurseForge"),
        "CurseForge support is coming soon." => Some("CurseForge 支持即将上线。"),
        "Horizon" => Some("Horizon"),
        "Horizon Built-in" => Some("Horizon 内置"),
        "About Project" => Some("关于项目"),
        "Available Versions" => Some("可用版本"),
        "Latest" => Some("最新"),
        "Modpacks" => Some("整合包"),
        "Data packs" => Some("数据包"),
        "Works" => Some("可移植"),
        "Partly" => Some("部分可移植"),
        "Doesn't run" => Some("无法运行"),
        "Unsupported" => Some("不支持"),
        "Not checked yet: the launcher reads its jar to say what of it ports." => {
            Some("尚未检查：启动器会读取它的 jar 判断可移植范围。")
        }
        "Lists no Minecraft version." => Some("未标注 Minecraft 版本。"),
        "Lists no Minecraft version. " => Some("未标注 Minecraft 版本。"),
        "Not a Fabric, NeoForge or Forge mod." => Some("不是 Fabric、NeoForge 或 Forge 模组。"),
        "Native .hnmod temporarily unsupported on Android" => Some("安卓暂不支持原生 .hnmod"),
        "Native .hnmod temporarily unsupported on Android; built-in mods are available." => {
            Some("安卓暂不支持原生 .hnmod，内置模组可用。")
        }
        "Horizon runs the mods it can port, from your own downloads." => {
            Some("Horizon 会移植它能移植的模组，来源是你自己的下载。")
        }
        "A mod ID cannot be installed twice; choose Replace to update it" => {
            Some("同一个模组 ID 不能重复安装；选择“替换”即可更新")
        }
        "Press Import .hmod to download this HTTPS link" => Some("点击“导入 .hmod”下载此链接"),
        "Downloading sandboxed .hmod over HTTPS..." => Some("正在通过 HTTPS 下载沙盒 .hmod…"),
        "Downloading and porting Modrinth mod..." => Some("正在下载并移植 Modrinth 模组…"),
        "Downloading Horizon mod package..." => Some("正在下载 Horizon 模组包…"),
        "Downloading shader pack ZIP..." => Some("正在下载光影包 ZIP…"),
        "Downloading add-on..." => Some("正在下载插件…"),
        "Downloading {} {}" => Some("正在下载 {} {}"),
        "Installing {}" => Some("正在安装 {}"),
        "Import completed. Enable it in Installed or game settings." => {
            Some("导入完成，可在“已安装”或游戏设置中启用。")
        }
        "Import cancelled" => Some("导入已取消"),
        "Import interrupted. Choose the file again." => Some("导入被中断，请重新选择文件。"),
        "Content import" => Some("内容导入"),
        "Content Library" => Some("内容库"),
        "Content files changed. Reload packs to apply." => Some("内容文件已变更，重新加载资源包后生效。"),
        "No installed add-ons match your filter" => Some("没有符合筛选条件的已安装插件"),
        "No local add-ons installed yet" => Some("还没有安装任何本地插件"),
        "No downloadable shader ZIP is available" => Some("没有可下载的光影 ZIP"),
        "Expected a Modrinth shader pack" => Some("这不是 Modrinth 光影包"),
        "Not one of Horizon's own shader packs." => Some("不是 Horizon 自带的光影包。"),
        "Fixture shader" => Some("内置测试光影"),
        "Unsupported download source" => Some("不支持的下载来源"),
        "Syncing Modrinth details..." => Some("正在同步 Modrinth 详情…"),
        "Syncing Cloud..." => Some("正在同步云端…"),
        "Invalid content filename" => Some("内容文件名无效"),
        "Invalid content folder" => Some("内容文件夹无效"),
        "Invalid Horizon mod: {e}" => Some("Horizon 模组无效：{e}"),
        "Invalid shader pack: {e:?}" => Some("光影包无效：{e:?}"),
        "Invalid Horizon document" => Some("Horizon 文档无效"),
        "Invalid filename" => Some("文件名无效"),
        "Invalid screenshot name" => Some("截图名称无效"),
        "Unsafe shader file name" => Some("光影文件名不安全"),
        "Shader file is missing" => Some("缺少光影文件"),
        "Shader folder cannot be a symbolic link" => Some("光影文件夹不能是符号链接"),
        "Shader ZIP exceeds 256 MiB" => Some("光影 ZIP 超过 256 MiB"),
        "Horizon mod exceeds 32 MiB" => Some("Horizon 模组超过 32 MiB"),
        "Import exceeds 256 MiB" => Some("导入内容超过 256 MiB"),
        "Archive contains an unsafe or duplicate path" => Some("压缩包包含不安全或重复的路径"),
        "Archive contains too many files" => Some("压缩包文件过多"),
        "Archive size mismatch" => Some("压缩包大小不符"),
        "Archive size overflow" => Some("压缩包大小溢出"),
        "Expanded archive exceeds 512 MiB" => Some("解压后超过 512 MiB"),
        "Incomplete archive entry" => Some("压缩包条目不完整"),
        "Package has an invalid ID or filename" => Some("安装包的 ID 或文件名无效"),
        "Pack metadata is too large" => Some("资源包元数据过大"),
        "Resource pack metadata has no pack object" => Some("资源包元数据缺少 pack 对象"),
        "The source supplies no checksum" => Some("来源没有提供校验和"),
        "Too many filename conflicts" => Some("文件名冲突过多"),
        "Too many duplicate filenames in destination folder." => Some("目标文件夹中重名文件过多。"),
        "Too many files in one folder to list safely" => Some("单个文件夹文件过多，无法安全列出"),
        "Selected file has the wrong extension for this folder" => Some("所选文件扩展名与此文件夹不符"),
        "Only an explicitly selected regular add-on file can be removed" => {
            Some("只能移除明确选中的常规插件文件")
        }
        "Only regular files can be exported." => Some("只能导出常规文件。"),
        "Finish or cancel the current import first" => Some("请先完成或取消当前导入"),
        "Choose a file to import into this folder" => Some("选择要导入此文件夹的文件"),
        "Choose a {} file" => Some("选择 {} 文件"),
        "Waiting for Android file picker..." => Some("等待安卓文件选择器…"),
        "Android document picker is unavailable" => Some("安卓文档选择器不可用"),
        "Android system keyboard is unavailable" => Some("安卓系统键盘不可用"),
        "Android activity unavailable" => Some("安卓 Activity 不可用"),
        "Android could not open file export" => Some("安卓无法打开文件导出"),
        "Android could not start Starling. Try again." => Some("安卓无法启动 Starling，请重试。"),
        "Could not access Android's import cache" => Some("无法访问安卓导入缓存"),
        "Could not access the Android import cache" => Some("无法访问安卓导入缓存"),
        "Could not read the selected document" => Some("无法读取所选文档"),
        "Document provider returned an invalid descriptor" => Some("文档提供方返回了无效描述符"),
        "Document provider returned no file" => Some("文档提供方没有返回文件"),
        "Unsupported document URI" => Some("不支持的文档 URI"),
        "MediaStore did not create an image" => Some("MediaStore 未创建图片"),
        "MediaStore did not provide a writable file" => Some("MediaStore 未提供可写文件"),
        "Access to internal engine storage (.local) is restricted." => {
            Some("引擎内部存储（.local）的访问受限。")
        }
        "Path escapes the Horizon home directory." => Some("路径逃逸出了 Horizon 主目录。"),
        "Path traversal ('..') is not allowed." => Some("不允许路径穿越（“..”）。"),
        "Path traversal outside profile directory is forbidden." => {
            Some("禁止穿越到档案目录之外。")
        }
        "Destination is not a valid folder." => Some("目标不是有效文件夹。"),
        "Target path is not a valid directory." => Some("目标路径不是有效目录。"),
        "Refusing a redirected content directory" => Some("拒绝被重定向的内容目录"),
        "Refusing a redirected content path" => Some("拒绝被重定向的内容路径"),
        "Refusing a redirected destination folder" => Some("拒绝被重定向的目标文件夹"),
        "Refusing a redirected import cache" => Some("拒绝被重定向的导入缓存"),
        "Refusing to copy or move symbolic links." => Some("拒绝复制或移动符号链接。"),
        "Refusing to copy symbolic link." => Some("拒绝复制符号链接。"),
        "Refusing to delete a symbolic link." => Some("拒绝删除符号链接。"),
        "Refusing to inspect symbolic link." => Some("拒绝检查符号链接。"),
        "Refusing to operate on symbolic links." => Some("拒绝操作符号链接。"),
        "Directory contains a symbolic link." => Some("目录中包含符号链接。"),
        "Symbolic links are not permitted in Horizon directories." => {
            Some("Horizon 目录中不允许符号链接。")
        }
        "Cannot replace a folder or symbolic link" => Some("无法替换文件夹或符号链接"),
        "Allow storage access to export this file; the original remains in Horizon" => {
            Some("导出此文件需要存储权限；原文件仍保留在 Horizon 中")
        }
        "Manage saves, resource packs and mods in Android Files" => {
            Some("在安卓文件管理中管理存档、资源包和模组")
        }
        "Game files opened. Worlds, mods, packs, shaders and reports are available here." => {
            Some("游戏文件已打开：世界、模组、资源包、光影和报告都在这里。")
        }
        "Open worlds folder in system Files to back up or copy saves" => {
            Some("在系统文件管理中打开世界文件夹，备份或复制存档")
        }
        "Opened in Files. Return here after copying files." => Some("已在文件管理中打开，复制完文件后回到这里。"),
        "Opened Reports folder in system Files." => Some("已在系统文件管理中打开报告文件夹。"),
        "Opened '{file_name}' in Android Files for sharing/export." => {
            Some("已在安卓文件管理中打开“{file_name}”，可分享或导出。")
        }
        "Exporting '{file_name}' to Pictures/HorizonAndroid..." => {
            Some("正在把“{file_name}”导出到 Pictures/HorizonAndroid…")
        }
        "Ready to export '{file_name}' via system Files > Starling." => {
            Some("可以通过“系统文件管理 > Starling”导出“{file_name}”了。")
        }
        "Return to the launcher before accessing worlds or configuration" => {
            Some("访问世界或配置前请先回到启动器")
        }

        // -- Skins & capes ----------------------------------------------------
        "Skins & Capes Studio" => Some("皮肤与披风工坊"),
        "Choose a skin or cape PNG" => Some("选择皮肤或披风 PNG"),
        "Choose a PNG skin or cape" => Some("选择皮肤或披风 PNG"),
        "Choose a PNG image in Android Files." => Some("在安卓文件管理中选择 PNG 图片。"),
        "That isn't a PNG picture." => Some("这不是 PNG 图片。"),
        "The PNG must be at most 1 MiB." => Some("PNG 不能超过 1 MiB。"),
        "A skin is 64×64 (or the older 64×32) pixels; this one is {w}×{h}." => {
            Some("皮肤应为 64×64（旧版 64×32）像素；这张是 {w}×{h}。")
        }
        "A cape is 64×32 (or the older 22×17) pixels; this one is {w}×{h}." => {
            Some("披风应为 64×32（旧版 22×17）像素；这张是 {w}×{h}。")
        }
        "Import a 64×64 PNG skin or select below" => Some("导入 64×64 的 PNG 皮肤，或在下方选择"),
        "Import a 64×32 PNG cape or select below" => Some("导入 64×32 的 PNG 披风，或在下方选择"),
        "Tap '+ Import Skin PNG' above to add a 64×64 skin texture from your device." => {
            Some("点击上方“+ 导入皮肤 PNG”，从设备添加 64×64 皮肤贴图。")
        }
        "Tap '+ Import Cape PNG' above to add a 64×32 cape texture from your device." => {
            Some("点击上方“+ 导入披风 PNG”，从设备添加 64×32 披风贴图。")
        }
        "No custom skins in your gallery yet" => Some("相册里还没有自定义皮肤"),
        "No custom capes in your gallery yet" => Some("相册里还没有自定义披风"),
        "Local Skin PNG · Tap to equip" => Some("本地皮肤 PNG · 点击装备"),
        "Local Cape PNG · Tap to equip" => Some("本地披风 PNG · 点击装备"),
        "Local Gallery · Currently applied" => Some("本地相册 · 当前使用"),
        "PNG added to the local gallery. Select it to apply locally." => {
            Some("PNG 已加入本地相册，选中即可在本地应用。")
        }
        "Select a skin first." => Some("请先选择一张皮肤。"),
        "Select a local skin before uploading to your Microsoft profile." => {
            Some("上传到 Microsoft 档案前请先选择本地皮肤。")
        }
        "Upload Selected Skin to Microsoft Profile" => Some("把所选皮肤上传到 Microsoft 档案"),
        "Default skin unavailable: {error}" => Some("默认皮肤不可用：{error}"),
        "Default skin unavailable offline" => Some("离线状态下默认皮肤不可用"),
        "Loading default skin..." => Some("正在加载默认皮肤…"),
        "Local override cleared. Using the default appearance." => Some("本地覆盖已清除，使用默认外观。"),
        "Reset to Default Appearance Locally" => Some("在本地恢复默认外观"),
        "Use Cloud Appearance" => Some("使用云端外观"),
        "Cloud Profile ({})" => Some("云端档案（{}）"),
        "Cloud profile synchronized. Local overrides are kept separate." => {
            Some("云端档案已同步，本地覆盖单独保存。")
        }
        "Applied locally. The account's cloud profile is unchanged." => {
            Some("已在本地应用，账户的云端档案不变。")
        }
        "Using the account's cloud appearance. No cloud changes were made." => {
            Some("使用账户的云端外观，云端未做任何更改。")
        }
        "Sign in before synchronizing your cloud appearance." => Some("同步云端外观前请先登录。"),
        "The selected account changed. Open the gallery again." => Some("账户已切换，请重新打开相册。"),
        "The wardrobe's skin has no name." => Some("工坊中的皮肤没有名称。"),
        "Ely.by cloud skins are managed at ely.by. Custom capes can be applied locally." => {
            Some("Ely.by 云端皮肤在 ely.by 管理，自定义披风可在本地应用。")
        }
        "Manage Ely.by Cloud Skin on Website" => Some("在网站上管理 Ely.by 云端皮肤"),
        "Account Cloud Cape" => Some("账户云端披风"),
        "Active Cloud Cape: {}" => Some("当前云端披风：{}"),
        "Cloud Cape · Equipped on profile" => Some("云端披风 · 已在档案装备"),
        "Cloud Cape · Tap to activate" => Some("云端披风 · 点击启用"),
        "Cape Hidden" => Some("披风已隐藏"),
        "Cape Hidden Locally" => Some("披风已在本地隐藏"),
        "No Cape Equipped" => Some("未装备披风"),
        "Cape Visibility: Hidden (Tap to Show)" => Some("披风可见性：隐藏（点击显示）"),
        "Cape Visibility: Shown (Tap to Hide)" => Some("披风可见性：显示（点击隐藏）"),
        "Clear Local Cape Override" => Some("清除本地披风覆盖"),
        "Offline appearance is local to this installation." => Some("离线外观仅在本安装内生效。"),
        "Default Appearance (Steve / Classic)" => Some("默认外观（Steve / 经典）"),
        "Arm Model: Steve / Classic (4px)" => Some("手臂模型：Steve / 经典（4px）"),
        "Arm Model: Alex / Slim (3px)" => Some("手臂模型：Alex / 纤细（3px）"),
        "Classic (4px Arms)" => Some("经典（4px 手臂）"),
        "Slim (3px Arms)" => Some("纤细（3px 手臂）"),
        "Preview 3D capes, manage local cape overrides, or activate cloud account capes." => {
            Some("预览 3D 披风、管理本地披风覆盖，或启用账户云端披风。")
        }

        // -- Accounts dialog details ------------------------------------------
        "Microsoft · Connected" => Some("Microsoft · 已连接"),
        "Microsoft · Not connected" => Some("Microsoft · 未连接"),
        "Already signed in as {name}" => Some("已以 {name} 身份登录"),
        "Playing offline as {name}" => Some("以 {name} 离线游玩"),
        "Offline: {offline_name}" => Some("离线：{offline_name}"),

        // -- Settings ----------------------------------------------------------
        "Video Settings" => Some("视频设置"),
        "Launcher Settings" => Some("启动器设置"),
        "Theme Customization" => Some("主题自定义"),
        "Controls & HUD Layout" => Some("控件与 HUD 布局"),
        "Experimental Stuff" => Some("实验性功能"),
        "Unstable features. We put the weird shit here." => Some("不稳定功能，奇怪的东西都放这里。"),
        "Diagnostics & Logs" => Some("诊断与日志"),
        "Diagnostics" => Some("诊断"),
        "Display" => Some("显示"),
        "Theme" => Some("主题"),
        "Launcher" => Some("启动器"),
        "Game" => Some("游戏"),
        "Controls" => Some("控件"),
        "Engine Tuning" => Some("引擎调优"),
        "Minecraft Video" => Some("Minecraft 视频"),
        "Telemetry & Saves" => Some("遥测与存档"),
        "Inspect logs & device summary" => Some("查看日志与设备摘要"),
        "Logs, device info and troubleshooting" => Some("日志、设备信息与故障排查"),
        "Rendering, resolution and performance" => Some("渲染、分辨率与性能"),
        "Hardware GPU backend, 3D resolution scale, refresh rate & display geometry" => {
            Some("硬件 GPU 后端、3D 渲染分辨率、刷新率与显示几何")
        }
        "Adapts launcher cards, text and buttons to your screen DPI" => {
            Some("让启动器的卡片、文字和按钮适配屏幕 DPI")
        }
        "Automatically matches your display's DPI density" => Some("自动匹配屏幕的 DPI 密度"),
        "Auto (Phone DPI)" => Some("自动（手机 DPI）"),
        "Standard phone DPI scaling" => Some("标准手机 DPI 缩放"),
        "Launcher UI scale" => Some("启动器界面缩放"),
        "Launcher UI scale (Phone DPI)" => Some("启动器界面缩放（手机 DPI）"),
        "Larger buttons, cards and text" => Some("更大的按钮、卡片和文字"),
        "Small screens retain a usable menu size." => Some("小屏幕也能保持可用的菜单尺寸。"),
        "Maximum touch comfort on high-DPI phones" => Some("高 DPI 手机上的最佳触控体验"),
        "Display refresh rate" => Some("屏幕刷新率"),
        "Preferred Android screen refresh rate (60Hz / 90Hz / 120Hz)" => {
            Some("首选安卓屏幕刷新率（60Hz / 90Hz / 120Hz）")
        }
        "Immersive fullscreen" => Some("沉浸式全屏"),
        "Hide Android system navigation bars during launcher and gameplay" => {
            Some("在启动器和游戏中隐藏安卓系统导航栏")
        }
        "Automatic rotation" => Some("自动旋转"),
        "Portrait (sensor)" => Some("竖屏（传感器）"),
        "Portrait (reversed)" => Some("竖屏（反转）"),
        "Landscape (sensor)" => Some("横屏（传感器）"),
        "Landscape (reversed)" => Some("横屏（反转）"),
        "System default" => Some("系统默认"),
        "Native resolution" => Some("原生分辨率"),
        "Client resolution" => Some("游戏渲染分辨率"),
        "Client resolution scale" => Some("游戏渲染分辨率比例"),
        "Higher 3D rendering resolution" => Some("更高的 3D 渲染分辨率"),
        "Lower 3D rendering resolution" => Some("更低的 3D 渲染分辨率"),
        "Rendering backend (Vulkan / GLES)" => Some("渲染后端（Vulkan / GLES）"),
        "Vulkan / GPU batching" => Some("Vulkan / GPU 批处理"),
        "Vulkan / compatibility" => Some("Vulkan / 兼容模式"),
        "OpenGL ES / experimental" => Some("OpenGL ES / 实验性"),
        "For older GPUs. Requires ES 3.0+ and sufficient driver limits." => {
            Some("面向旧款 GPU，需要 ES 3.0+ 和足够的驱动上限。")
        }
        "Uses the system GPU driver. Applies on the next game launch." => {
            Some("使用系统 GPU 驱动，下次启动游戏时生效。")
        }
        "Hardware GPU driver pipeline used when launching Minecraft" => {
            Some("启动 Minecraft 时使用的硬件 GPU 驱动管线")
        }
        "Rendering mode" => Some("渲染模式"),
        "Cycle between Fast, Fancy and Fabulous rendering modes" => Some("在快速、华丽、极佳渲染模式间切换"),
        "Fast ›" => Some("快速 ›"),
        "Fancy ›" => Some("华丽 ›"),
        "Off ›" => Some("关 ›"),
        "Unlimited ›" => Some("不限 ›"),
        "Graphics Quality Preset" => Some("画质预设"),
        "Hardware-tuned presets for Mali-G52 / Adreno GPUs and high-refresh displays" => {
            Some("面向 Mali-G52 / Adreno GPU 和高刷屏的硬件调优预设")
        }
        "Balanced Default" => Some("均衡默认"),
        "Aggressive chunk culling, fast clouds, minimal particles & Vulkan batching" => {
            Some("激进区块剔除、快速云、最少粒子与 Vulkan 批处理")
        }
        "Battery Performance Mode" => Some("电池性能模式"),
        "Battery Saver Active" => Some("省电模式已启用"),
        "Cap gameplay FPS to save power or unlock for high-refresh displays" => {
            Some("限制游戏帧率省电，或解锁以配合高刷屏")
        }
        "Caps framerate to 60 FPS with VSync and reduces background worker wakeups" => {
            Some("VSync 限帧 60 FPS，并减少后台线程唤醒")
        }
        "Battery Performance Mode enabled: 60 FPS cap with VSync and balanced workers." => {
            Some("省电模式已启用：VSync 限帧 60 FPS，工作线程均衡。")
        }
        "Battery Performance Mode disabled." => Some("省电模式已关闭。"),
        "Max FPS Mode (Uncapped 260 FPS)" => Some("极限帧率模式（不封顶 260 FPS）"),
        "Max FPS Mode enabled: 260 FPS uncapped with VSync disabled." => {
            Some("极限帧率模式已启用：关闭 VSync，260 FPS 不封顶。")
        }
        "Max FPS Mode disabled." => Some("极限帧率模式已关闭。"),
        "Disables VSync, unlocks framerate ceiling and requests maximum display Hz" => {
            Some("关闭 VSync、解除帧率上限并请求屏幕最高刷新率")
        }
        "Max Framerate Ceiling" => Some("帧率上限"),
        "Vertical Sync & Cloud Rendering" => Some("垂直同步与云渲染"),
        "Tap switch to toggle VSync, or cycle Clouds in in-game video options" => {
            Some("点击开关切换 VSync，或在游戏视频选项里切换云")
        }
        "Menu Background Blur" => Some("菜单背景模糊"),
        "Cached zero-lag backdrop blur when opening inventory or pause menus" => {
            Some("打开物品栏或暂停菜单时的零延迟缓存背景模糊")
        }
        "Field of View (FOV)" => Some("视场角（FOV）"),
        "Horizontal camera view angle in degrees" => Some("相机水平视角（度）"),
        "Render Distance" => Some("渲染距离"),
        "Simulation Distance" => Some("模拟距离"),
        "Visible chunk radius (6–8 chunks recommended on Mali-G52 with shaders)" => {
            Some("可见区块半径（Mali-G52 开光影建议 6–8 区块）")
        }
        "Active entity and block-tick radius around the player" => Some("玩家周围的实体与方块刻半径"),
        "Chunk visibility, simulation radius, FOV, framerate & animation controls" => {
            Some("区块可见性、模拟半径、FOV、帧率与动画控制")
        }
        "IN-GAME GRAPHICS, DISTANCES & MOTION" => Some("游戏内画质、距离与动态"),
        "Auto-Jump" => Some("自动跳跃"),
        "Automatically jump when walking up 1-block terrain steps" => Some("走上 1 格台阶时自动跳跃"),
        "Toggle Sprint Mode" => Some("切换疾跑模式"),
        "Latch sprint on a single tap instead of holding the sprint button" => {
            Some("点按一次即锁定疾跑，无需长按疾跑键")
        }
        "Invert Y-Axis" => Some("反转 Y 轴"),
        "Inverts vertical camera look direction for touch and mouse" => Some("反转触控和鼠标的垂直视角方向"),
        "Sensitivity (Touch Look Speed)" => Some("灵敏度（触控视角速度）"),
        "Base in-game 3D look sensitivity stored in options.txt" => Some("游戏内 3D 视角灵敏度（存于 options.txt）"),
        "Direct finger drag camera rotation speed multiplier" => Some("手指直接拖动旋转视角的速度倍率"),
        "Gyroscope Aiming" => Some("陀螺仪瞄准"),
        "Tilt your phone for fine bow and crosshair aiming adjustments" => {
            Some("倾斜手机进行弓箭与准星的精细瞄准")
        }
        "Gyroscope Sensitivity" => Some("陀螺仪灵敏度"),
        "Fine-tune motion tilt speed when Gyroscope Aiming is enabled" => {
            Some("开启陀螺仪瞄准时微调体感转动速度")
        }
        "Android gyroscope" => Some("安卓陀螺仪"),
        "Split Touch (Aim & Look)" => Some("分离触控（瞄准与视角）"),
        "Separates aiming and camera look with center crosshair" => Some("用中心准星分离瞄准与视角控制"),
        "Inventory Walk Controls" => Some("物品栏移动控制"),
        "Keep movement controls active while inventory or chest screens are open" => {
            Some("打开物品栏或箱子界面时保留移动控制")
        }
        "Movement Control Scheme" => Some("移动控制方案"),
        "Switch between classic D-Pad buttons and analog thumb joystick" => {
            Some("在经典方向键和模拟摇杆之间切换")
        }
        "Vanilla touch sprites, D-Pad & thumbstick" => Some("原版触控按钮、方向键与摇杆"),
        "Switch between touchscreen HUD and physical mouse/keyboard" => {
            Some("在触屏 HUD 和物理鼠标键盘之间切换")
        }
        "Input mode" => Some("输入模式"),
        "Input host mode" => Some("输入宿主模式"),
        "Mouse mode uses a physical keyboard. Touch mode keeps the Android keyboard." => {
            Some("鼠标模式使用物理键盘；触控模式保留安卓键盘。")
        }
        "Left-Handed HUD Mirroring" => Some("左手模式 HUD 镜像"),
        "Mirrors movement controls to the right side of the screen" => Some("把移动控制镜像到屏幕右侧"),
        "HUD Button Scale" => Some("HUD 按钮缩放"),
        "Global size multiplier for on-screen touch buttons" => Some("屏幕触控按钮的全局大小倍率"),
        "HUD Safe Zone" => Some("HUD 安全区"),
        "Button Safe Zone" => Some("按钮安全区"),
        "Interface Safe Zone" => Some("界面安全区"),
        "Game margins from the current window edges" => Some("距当前窗口边缘的游戏边距"),
        "On-screen button scale, thumbstick vs D-Pad, active touch zone & haptics" => {
            Some("屏幕按钮缩放、摇杆/方向键、触控区域与震动")
        }
        "MOVEMENT, HUD SCALE & ERGONOMICS" => Some("移动、HUD 缩放与人机工学"),
        "ERGONOMICS" => Some("人机工学"),
        "CAMERA" => Some("相机"),
        "POINTER & GYRO" => Some("指针与陀螺仪"),
        "VIRTUAL MOUSE & GYROSCOPE MOTION" => Some("虚拟鼠标与陀螺仪"),
        "Virtual Cursor Scale" => Some("虚拟指针缩放"),
        "Adjust size of the Windows 11 virtual mouse arrow in menus" => Some("调整菜单中 Win11 式虚拟鼠标箭头的大小"),
        "Windows 11 menu cursor scaling and motion-assisted gyroscope aiming" => {
            Some("Win11 式菜单指针缩放与体感辅助瞄准")
        }
        "Authoritative Virtual Mouse" => Some("强响应虚拟鼠标"),
        "Bypasses redundant pointer filtering for instant camera & virtual mouse response" => {
            Some("跳过多余的指针过滤，让视角和虚拟鼠标即时响应")
        }
        "UI Vibration" => Some("界面震动"),
        "Vibration when pressing interface buttons" => Some("按下界面按钮时震动"),
        "Gameplay Vibration" => Some("游戏震动"),
        "Vibration for damage and block breaking" => Some("受伤和挖方块时震动"),
        "Disable In-Game Animations" => Some("关闭游戏内动画"),
        "In-game animations enabled." => Some("游戏内动画已开启。"),
        "Disable Launcher Animations" => Some("关闭启动器动画"),
        "Launcher animations enabled." => Some("启动器动画已开启。"),
        "Launcher animations disabled (instant page & modal transitions)." => {
            Some("启动器动画已关闭（页面与弹窗瞬时切换）。")
        }
        "Control Hub Button" => Some("控制中心按钮"),
        "Show the top-left control menu button" => Some("显示左上角的控制菜单按钮"),
        "Customize Controls" => Some("自定义控件"),
        "Visual HUD canvas editor, multi-profile switcher, duplication & JSON export" => {
            Some("可视化 HUD 编辑器、多预设切换、复制与 JSON 导出")
        }
        "HUD touch layout, buttons, sensitivity and profiles" => Some("HUD 触控布局、按钮、灵敏度与预设"),
        "LAYOUT EDITOR & PRESET PROFILES" => Some("布局编辑器与预设"),
        "Copy Preset" => Some("复制预设"),
        "Enter preset name" => Some("输入预设名称"),
        "Enter preset description" => Some("输入预设描述"),
        "Export Active Control Preset" => Some("导出当前控件预设"),
        "Export current layout JSON to Horizon Reports & controls folder" => {
            Some("把当前布局 JSON 导出到 Horizon 报告与 controls 文件夹")
        }
        "Independent MCPE presets stored in controls/mcpe/. Default is protected." => {
            Some("独立的 MCPE 预设存于 controls/mcpe/，默认预设受保护。")
        }
        "Customize MCPE controls with exact Minecraft sprites, size, opacity & alignment" => {
            Some("用 Minecraft 原版按钮图自定义 MCPE 控件的大小、透明度与对齐")
        }
        "MCPE Control Presets" => Some("MCPE 控件预设"),
        "MCPE (Default)" => Some("MCPE（默认）"),
        "GoyControl" => Some("GoyControl"),
        "GoyControl Control Presets" => Some("GoyControl 控件预设"),
        "Customize GoyControl buttons, custom keys, toggle, swipe & pass-through" => {
            Some("自定义 GoyControl 按钮、自定义按键、切换、滑动与穿透")
        }
        "Custom multi-bind HUD, macros & pass-through" => Some("自定义多绑定 HUD、宏与穿透"),
        "Joystick Active Touch Zone" => Some("摇杆响应触控区"),
        "Choose Follow Finger, Mid-Bottom Left, Right Side, or Fixed origin" => {
            Some("选择跟随手指、左下居中、右侧或固定原点")
        }
        "Typing Name..." => Some("输入名称…"),
        "Typing Desc..." => Some("输入描述…"),
        "Default layout is protected and cannot be renamed or overwritten; use Copy Preset" => {
            Some("默认布局受保护，不能重命名或覆盖；请使用“复制预设”")
        }
        "Pencil / Edit: rename or update description of the selected user preset" => {
            Some("铅笔/编辑：重命名或更新所选用户预设的描述")
        }
        "Edit (Pencil)" => Some("编辑（铅笔）"),
        "Built-in • Tap for info" => Some("内置 · 点击查看信息"),
        "Horizon Built-in • Tap for versions, Modrinth info & screenshots" => {
            Some("Horizon 内置 · 点击查看版本、Modrinth 信息与截图")
        }
        "Made for Horizon on {other}." => Some("面向 Horizon {other} 版制作。"),
        "Made for {newest}: Horizon ports mods made for 1.21 and later." => {
            Some("面向 {newest}：Horizon 移植 1.21 及以后的模组。")
        }
        "Made for {newest}: the game may refuse it. " => Some("面向 {newest}：游戏可能拒绝加载。"),
        "Shared with the game's Video Settings" => Some("与游戏视频设置共用"),

        // -- Performance / diagnostics -----------------------------------------
        "Super Performance Mode" => Some("超级性能模式"),
        "Super Perf Active" => Some("超级性能已启用"),
        "Super Performance Mode disabled." => Some("超级性能模式已关闭。"),
        "Zero-Latency Touch Pipeline" => Some("零延迟触控管线"),
        "Zero-Latency Touch Pipeline active." => Some("零延迟触控管线已启用。"),
        "Standard touch pipeline active." => Some("标准触控管线运行中。"),
        "Fast Chunk Mesh Upload Boost" => Some("区块网格快速上传加速"),
        "Fast Chunk Mesh Upload Boost active." => Some("区块网格快速上传已启用。"),
        "Standard chunk mesh upload active." => Some("标准区块网格上传运行中。"),
        "Experimental Leaf Culling" => Some("实验性树叶剔除"),
        "Simplifies dense foliage and changes its appearance; applies on next Play" => {
            Some("简化茂密树叶并改变其外观，下次进入游戏生效")
        }
        "Experimental shader compatibility" => Some("实验性光影兼容"),
        "Detailed GPU Pass Profiling" => Some("GPU 通道详细分析"),
        "Records per-pass GPU timings in diagnostic reports (adds minor overhead)" => {
            Some("在诊断报告中记录每个 GPU 通道的耗时（开销很小）")
        }
        "Android ADPF Performance Hints" => Some("安卓 ADPF 性能提示"),
        "Sends real-time CPU thermal & frame-work hints to the Android scheduler" => {
            Some("向安卓调度器实时发送 CPU 温度与帧工作提示")
        }
        "Record gameplay performance" => Some("录制游戏性能"),
        "Captures frame-time and chunk-build telemetry during Play (up to 30 min)" => {
            Some("游戏时记录帧耗时与区块构建遥测（最长 30 分钟）")
        }
        "Performance recording off." => Some("性能录制已关闭。"),
        "Performance report" => Some("性能报告"),
        "Export diagnostic report (.zip)" => Some("导出诊断报告（.zip）"),
        "Export raw performance data (.jsonl)" => Some("导出原始性能数据（.jsonl）"),
        "Export JSON" => Some("导出 JSON"),
        "Export JSONL" => Some("导出 JSONL"),
        "Export ZIP" => Some("导出 ZIP"),
        "Diagnostic export failed: {error}" => Some("诊断导出失败：{error}"),
        "Packages logs and device info into a local ZIP for troubleshooting" => {
            Some("把日志和设备信息打包成本地 ZIP 以便排查")
        }
        "Preparing local diagnostic ZIP. No upload; review before sharing." => {
            Some("正在生成诊断 ZIP（不上传），分享前请先检查。")
        }
        "Saved {name} in Reports. Review the ZIP before sharing; nothing was uploaded." => {
            Some("{name} 已保存到报告。分享前请检查 ZIP，未上传任何内容。")
        }
        "Crash Log Recorded" => Some("崩溃日志已记录"),
        "Runtime Healthy" => Some("运行状态良好"),
        "LIVE" => Some("实时"),
        "Diagnostics & Runtime Health Summary" => Some("诊断与运行状态摘要"),
        "Live engine summary, shader/Vulkan health check, crash logs & ZIP bundle export" => {
            Some("实时引擎摘要、光影/Vulkan 健康检查、崩溃日志与 ZIP 导出")
        }
        "Live renderer pipeline, profile state, error log & telemetry status" => {
            Some("实时渲染管线、档案状态、错误日志与遥测状态")
        }
        "JSONL frame-time recorder and direct access to profile world saves" => {
            Some("JSONL 帧耗时记录器，并可直访档案的世界存档")
        }
        "Share or inspect recorded frame telemetry in Android Files" => {
            Some("在安卓文件管理中查看或分享已录制的帧遥测")
        }
        "Reports are saved in Starling's diagnostics." => Some("报告保存在 Starling 的诊断目录。"),
        "Reports opened in Files. Copy or share a report from there." => {
            Some("报告已在文件管理中打开，可从那里复制或分享。")
        }
        "Repository opened in browser." => Some("仓库已在浏览器中打开。"),
        "No browser available to open the repository." => Some("没有可用浏览器打开仓库。"),
        "Last handled error: {}. {}" => Some("最近处理的错误：{}。{}"),

        // -- Engine tuning -------------------------------------------------------
        "Chunk worker limit" => Some("区块工作线程上限"),
        "Chunk worker thread ceiling" => Some("区块工作线程数上限"),
        "Background worldgen and chunk meshing worker limit" => Some("后台世界生成与区块网格线程上限"),
        "Reusable RAM cache" => Some("可复用内存缓存"),
        "Reusable RAM cache budget" => Some("可复用内存缓存预算"),
        "Pooled audio & mesh buffer cache ceiling" => Some("音频与网格缓冲池上限"),
        "Engine default (80 MiB)" => Some("引擎默认（80 MiB）"),
        "Default (80 MiB) v" => Some("默认（80 MiB）v"),
        "No additional limit" => Some("不额外限制"),
        "Auto (Big.LITTLE Safe) v" => Some("自动（大小核安全）v"),
        "Custom percentage..." => Some("自定义百分比…"),
        "Enter a percentage from 25 to 200" => Some("输入 25 到 200 之间的百分比"),
        "Enter a value from 25 to 200" => Some("输入 25 到 200 之间的数值"),
        "Enter a whole percentage from 25 to 200" => Some("输入 25 到 200 之间的整数百分比"),
        "PROFILES, WORKER THREADS & STORAGE" => Some("档案、工作线程与存储"),
        "PERFORMANCE PROFILES & GPU PIPELINE" => Some("性能配置与 GPU 管线"),
        "PERFORMANCE & UPLOAD BOOST" => Some("性能与上传加速"),
        "GRAPHICS & DISPLAY PIPELINE" => Some("图形与显示管线"),
        "DISPLAY, RESOLUTION & RENDERER PIPELINE" => Some("显示、分辨率与渲染管线"),
        "APPEARANCE, DPI SCALING & MOTION" => Some("外观、DPI 缩放与动效"),
        "CUSTOM ACCENT COLOR" => Some("自定义强调色"),
        "ACCENT HEX" => Some("强调色 HEX"),
        "BG HEX" => Some("背景色 HEX"),
        "CARD HEX" => Some("卡片色 HEX"),
        "CUSTOM SOLID BACKGROUND & SURFACE COLORS" => Some("自定义纯色背景与表面颜色"),
        "CUSTOM GRADIENT DIRECTION & COLOR STOPS" => Some("自定义渐变方向与色标"),
        "PRESET THEMES" => Some("预设主题"),
        "PRESET NAME" => Some("预设名称"),
        "DESCRIPTION" => Some("描述"),
        "Example" => Some("示例"),
        "Solid BG" => Some("纯色背景"),
        "Gradient BG" => Some("渐变背景"),
        "Dark" => Some("深色"),
        "Light" => Some("浅色"),
        "Applied '{}' theme." => Some("已应用主题“{}”。"),
        "Theme reset to Horizon default (Obsidian Violet)." => Some("主题已重置为 Horizon 默认（黑曜紫）。"),
        "Custom theme color applied and saved." => Some("自定义主题色已应用并保存。"),
        "Background style set to {}." => Some("背景样式已设为 {}。"),
        "Gradient direction set to {}." => Some("渐变方向已设为 {}。"),
        "Launcher UI scale set to {}." => Some("启动器界面缩放已设为 {}。"),
        "Theme customization, profiles, DPI scale & preferences" => {
            Some("主题自定义、档案、DPI 缩放与偏好设置")
        }
        "Selected {} preset '{}' ({})." => Some("已选择 {} 预设“{}”（{}）。"),
        "Saved {} preset '{}'." => Some("已保存 {} 预设“{}”。"),
        "Saved new {} preset '{}' (controls/{}/{}.json)." => {
            Some("已保存新 {} 预设“{}”（controls/{}/{}.json）。")
        }
        "Saved {} preset '{}' (controls/{}/{}.json)." => Some("已保存 {} 预设“{}”（controls/{}/{}.json）。"),
        "Updated {} preset '{}'." => Some("已更新 {} 预设“{}”。"),
        "Saved controls as '{clean}' in controlmap/{clean}.json." => {
            Some("控件已保存为“{clean}”（controlmap/{clean}.json）。")
        }
        "Copy {} Preset ('{}')" => Some("复制 {} 预设（“{}”）"),
        "Edit {} Preset Name & Description" => Some("编辑 {} 预设的名称与描述"),
        "Step 1/2: Enter new {} preset name and press Enter." => Some("第 1/2 步：输入新的 {} 预设名称并回车。"),
        "Step 1/2: Edit {} preset name and press Enter." => Some("第 1/2 步：编辑 {} 预设名称并回车。"),
        "Step 2/2: Edit preset description and press Enter to save." => Some("第 2/2 步：编辑预设描述并回车保存。"),
        "Step {} of {}" => Some("第 {} / {} 步"),
        "Delete Profile {} for good" => Some("彻底删除档案 {}"),
        "Profile {} was not deleted: {e}" => Some("档案 {} 删除失败：{e}"),
        "Deleted {count} item(s)." => Some("已删除 {count} 个项目。"),
        "Delete ({sel_count})" => Some("删除（{sel_count}）"),
        "Created folder '{folder_name}'." => Some("已创建文件夹“{folder_name}”。"),
        "Renamed to '{new_name}'." => Some("已重命名为“{new_name}”。"),
        "Moved" => Some("已移动"),
        "Cannot delete protected folder '{clean}'." => Some("无法删除受保护的文件夹“{clean}”。"),
        "Cannot delete protected launcher file '{fname}'." => Some("无法删除受保护的启动器文件“{fname}”。"),
        "Built-in root folder '{rel}' cannot be moved." => Some("内置根文件夹“{rel}”无法移动。"),

        // -- Files & IO labels ----------------------------------------------------
        "Archive / Pack (.zip)" => Some("压缩包 / 资源包（.zip）"),
        "Custom .hmod Package" => Some("自定义 .hmod 安装包"),
        "Horizon Mod (.hmod)" => Some("Horizon 模组（.hmod）"),
        "Horizon Native Mod (.hmod)" => Some("Horizon 原生模组（.hmod）"),
        "Horizon Native Mod (.hnmod)" => Some("Horizon 原生模组（.hnmod）"),
        "Horizon Shader (.hshader)" => Some("Horizon 光影（.hshader）"),
        "Native Mod (.hnmod)" => Some("原生模组（.hnmod）"),
        "Java Mod (.jar)" => Some("Java 模组（.jar）"),
        "JSON Config (.json)" => Some("JSON 配置（.json）"),
        "TOML Config (.toml)" => Some("TOML 配置（.toml）"),
        "Text Config (.txt)" => Some("文本配置（.txt）"),
        "PNG Image (.png)" => Some("PNG 图片（.png）"),
        "Resource Pack (.zip)" => Some("资源包（.zip）"),
        "Shader Pack (.zip)" => Some("光影包（.zip）"),
        "Telemetry Log (.jsonl)" => Some("遥测日志（.jsonl）"),
        "Client JAR" => Some("客户端 JAR"),
        "Sandboxed code mods require a 64-bit APK" => Some("沙盒代码模组需要 64 位 APK"),
        "File Manager" => Some("文件管理"),
        "Enable Built-in ({version})" => Some("启用内置（{version}）"),
        "Installed {}" => Some("已安装 {}"),
        "Removed {}" => Some("已移除 {}"),
        "Imported '{final_name}' into current folder." => Some("“{final_name}”已导入当前文件夹。"),
        "Imported {} into {}. Enable it in game settings." => Some("{} 已导入到 {}，可在游戏设置中启用。"),
        "Importing file" => Some("正在导入文件"),
        "Importing {}: {} KiB" => Some("正在导入 {}：{} KiB"),
        "Remove add-on?" => Some("移除插件？"),
        "Deletes only the selected file from this profile. This cannot be undone." => {
            Some("只从该档案删除所选文件，且无法恢复。")
        }
        "Contains {dirs_count} folder(s) and {files_count} file(s)." => {
            Some("包含 {dirs_count} 个文件夹和 {files_count} 个文件。")
        }
        "Folder  •  {} item(s)  •  Tap to open" => Some("文件夹 · {} 个项目 · 点击打开"),
        "Screenshot {}" => Some("截图 {}"),
        "Location: {loc}" => Some("位置：{loc}"),
        "Path: /{}  •  Kind: {}  •  Size: {} ({} bytes)  •  Modified: {}" => {
            Some("路径：/{} · 类型：{} · 大小：{}（{} 字节）· 修改时间：{}")
        }
        "Target: /{target_rel} (Slashes and '..' are rejected)" => {
            Some("目标：/{target_rel}（不允许斜杠和“..”）")
        }
        "Cannot {} folder '{fname}' into itself or its own subfolder." => {
            Some("无法把文件夹“{fname}”{} 到它自己或其子文件夹中。")
        }

        // -- Launcher home & misc -------------------------------------------------
        "Minecraft 26.3 • {} • Profile {}" => Some("Minecraft 26.3 · {} · 档案 {}"),
        "Minecraft 26.3 • Profile {}" => Some("Minecraft 26.3 · 档案 {}"),
        "Minecraft 26.3 • Profile {} • {}" => Some("Minecraft 26.3 · 档案 {} · {}"),
        "Profile {}" => Some("档案 {}"),
        "Installed (Tap to Disable)" => Some("已安装（点击停用）"),
        "No additional description available." => Some("没有更多描述。"),
        "Download {} ({version})" => Some("下载 {}（{version}）"),
        "Built-in Horizon Mod  •  {b_desc}  •  {b_id}" => Some("Horizon 内置模组 · {b_desc} · {b_id}"),
        "Mod Package ({})  •  {}  •  {}" => Some("模组包（{}）· {} · {}"),
        "Packs ({count})" => Some("资源包（{count}）"),
        "Capes ({cape_count})" => Some("披风（{cape_count}）"),
        "Skins ({skin_count})" => Some("皮肤（{skin_count}）"),
        "Bundled {id} {}. Applies on Play; settings are in Options > Mods." => {
            Some("随附 {id} {}。进入游戏后生效，设置在“选项 > 模组”。")
        }
        "Starling" => Some("Starling"),
        "Horizon Android" => Some("Horizon 安卓版"),
        "Active" => Some("使用中"),
        "ACTIVE" => Some("使用中"),
        "Checking compatibility and downloading..." => Some("正在检查兼容性并下载…"),
        "SuperPerf: {}  •  FastUpload: {}  •  ADPF: {}" => Some("超级性能：{} · 快速上传：{} · ADPF：{}"),
        "Launcher Anim: {}  •  Game Anim: {}" => Some("启动器动画：{} · 游戏动画：{}"),
        "Accent {}  •  Background {}" => Some("强调色 {} · 背景 {}"),
        "GPU: {} / {} {}" => Some("GPU：{} / {} {}"),
        "Last Error: {err_str}" => Some("最近错误：{err_str}"),
        "Paused • {stage_text}" => Some("已暂停 · {stage_text}"),
        "Active Local: {}" => Some("本地当前：{}"),
        "Active Local Override" => Some("本地覆盖生效中"),
        "ETA --" => Some("剩余 --"),
        "ETA <1s" => Some("剩余 <1 秒"),
        "ETA {}m {:02}s" => Some("剩余 {} 分 {:02} 秒"),
        "ETA {secs}s" => Some("剩余 {secs} 秒"),
        "P{}" => Some("档案{}"),
        "Simple" => Some("简单"),
        "Mid (Off)" => Some("中档（关）"),
        "End Stop" => Some("末端停靠点"),
        "Mid Stop" => Some("中间停靠点"),
        "Mid Stop Position: {:.0}%" => Some("中间停靠点位置：{:.0}%"),
        "Stop 1" => Some("停靠点 1"),
        "Scale %" => Some("缩放 %"),
        "SCALE %" => Some("缩放 %"),
        "MOD" => Some("模组"),
        "PACK" => Some("资源包"),
        "SHADER" => Some("光影"),
        "SKIN" => Some("皮肤"),
        "CLASSIC HUD" => Some("经典 HUD"),
        "PRO OVERLAY" => Some("专业悬浮窗"),
        "CAMERA LOOK & AIMING SENSITIVITY" => Some("视角与瞄准灵敏度"),
        "ANIMATION & MOTION STATE" => Some("动画与运动状态"),
        "RUNTIME HEALTH & CRASH DIAGNOSTICS" => Some("运行状态与崩溃诊断"),
        "DIAGNOSTICS SUMMARY & LAST HANDLED ERROR" => Some("诊断摘要与最近错误"),
        "FRAME TELEMETRY & WORLD STORAGE" => Some("帧遥测与世界存储"),
        "ACTIVE PROFILE & INPUT HOST" => Some("当前档案与输入宿主"),
        "LOW-LATENCY INPUT, STREAMING & SCHEDULER" => Some("低延迟输入、串流与调度"),
        "Signed in as {}" => Some("已登录：{}"),
        "Signed in as {name} with {}" => Some("以 {name} 登录（{}）"),
        "Installed {count} item(s). Open Play to load this profile." => {
            Some("已安装 {count} 个项目。打开“开始游戏”加载此档案。")
        }
        "Dns Failed" => Some("域名解析失败"),
        "Screenshot" => Some("截图"),
        "Preview" => Some("预览"),
        "Switched to {}." => Some("已切换到 {}。"),
        "RenamedWorld" => Some("已重命名的世界"),
        "TestWorld" => Some("测试世界"),
        "Server" => Some("服务器"),
        _ => None,
    }
}

/// The formatted strings the launcher draws after filling its `{}` holes:
/// matched by prefix (or substring) instead of exactly.
fn pattern(text: &str) -> Option<String> {
    const PREFIXES: &[(&str, &str)] = &[
        ("The mod registry answered ", "模组仓库返回了 "),
        ("Already signed in as ", "已以 "),
        ("Playing offline as ", "以 "),
        ("Offline: ", "离线："),
        ("Signed in as ", "已登录："),
        ("Profile ", "档案 "),
        ("Deleted ", "已删除 "),
        ("Importing ", "正在导入 "),
        ("Installing ", "正在安装 "),
        ("Downloading ", "正在下载 "),
        ("Applied '", "已应用主题“"),
        ("Saved ", "已保存 "),
        ("Removed ", "已移除 "),
        ("Installed ", "已安装 "),
        ("Switched to ", "已切换到 "),
        ("Imported '", "已导入“"),
        ("Exporting '", "正在导出“"),
        ("Opened '", "已打开“"),
        ("Created folder '", "已创建文件夹“"),
        ("Renamed to '", "已重命名为“"),
        ("Ready to export '", "可以导出“"),
        ("Step ", "第 "),
    ];
    for (en, zh) in PREFIXES {
        if let Some(rest) = text.strip_prefix(en) {
            if rest.is_empty() {
                return None;
            }
            return Some(format!("{zh}{rest}"));
        }
    }
    None
}

/// The Chinese for a drawn launcher string, where the table has one.
pub fn translate(text: &str) -> Option<String> {
    if let Some(zh) = table(text) {
        return Some(zh.to_owned());
    }
    pattern(text)
}

/// Whether the launcher's Chinese table applies: the game's language is Chinese.
pub fn enabled() -> bool {
    crate::lang::code().starts_with("zh")
}
