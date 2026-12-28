# Markion v0.8.2 发布验收记录

## 发布前检查 · 2026-12-28（UTC+8）

[对比 v0.8.1](https://github.com/willmove/markion/compare/v0.8.1...v0.8.2) 的候选为干净的 [b41446fc](https://github.com/willmove/markion/commit/b41446fc20f650439db8f5895ef3b5f937af7c9a)。[分支质量检查](https://github.com/willmove/markion/actions/runs/52032690796)和[原生打包](https://github.com/willmove/markion/actions/runs/52032690759)均通过。本版增加 [Linux ARM64 安装与更新](../../openspec/changes/archive/2026-12-26-add-linux-arm64-packages/tasks.md)，改进[图形启动与故障恢复](../../openspec/changes/archive/2026-12-27-supervise-linux-renderer-startup/verification.md)。新增的渲染配置缓存可以丢弃。文档、偏好及工作区格式无需迁移。

### 本版实机验收例外 V082-EX-01

维护者在 2026-12-28 的本次发版请求中授权「如果需要例外授权（比如其他操作系统等的人工验收等），就按例外授权走」。本次仅有 Apple Silicon 桌面，使用独立应用副本、测试配置与合成文件，缺少其他平台实机及专用安装、升级快照。本版允许以下人工验收缺口，具体状态见[候选结果](release-v0.8.2/candidate.csv)。未执行和受阻项均不计为通过。已知 P0 失败、CI、签名、公证、发布和镜像验证不在例外内。

- Windows、Intel Mac、Linux X11 与 Wayland 的人工验收，以及本机未覆盖的[功能与平台组合](../testing/README.md)，包括实际驱动、缩放、输入法、长文、恢复、Git 和 AI 场景。虚拟显示器上的启动检查不能证明实体显卡或特定发行版桌面兼容。
- [浏览器、微信和 Office 全流程](../marknice-workspace-release-evidence.md)及[真实来源 DOCX 矩阵](../docx-import-compatibility.md)未完成。保留排版、粘贴和导出兼容性风险。
- 没有在日常安装上覆盖、卸载或升级。浏览器下载后的 Finder 首启、七条既有安装路径从 v0.8.1 升级、失败回退、授权取消和脏文档保护未完整实测。Linux ARM64 首次发布，无上一版本可升级，三个包仍需在目标桌面复查安装和后续升级。签名校验不代替升级演练。

### 自动化与版本

本机为 macOS 27.2.1 (26B131)，Apple M4，Metal 4，1920×1080 @ 60 Hz。Rust/Cargo 1.100.1，Python 3.15.0。版本补丁仅涉及 Cargo.toml、Cargo.lock 和 packager.toml，Git 二进制补丁 SHA-256 为 `ab4e4a874b43ea02d0264a4af4c48659e672cc2d41175e9b07924d77074f5665`。11 个工作区包的元数据全部解析为 0.8.2。

[检查摘要](release-v0.8.2/workspace.txt)记录了工作区编译检查、格式、Clippy、完整测试和固定资源清单。2723 项通过，0 失败，5 项默认忽略。另用同一测试程序单跑远程图片和 GitHub 更新查询，均通过。缺少 Pandoc 和 XeLaTeX，余下三项未运行。编译与 Clippy 有非阻断警告。本机 OpenSpec 1.14.1 严格模式将长需求文本警告计为失败（81 项），doctor 正常，按质量工作流锁定的 1.13.0 重跑严格检查，139 项通过。未修改规范。

素材工具核验了 62 组用例资料。此处没有 PowerShell，示例脚本由[分支打包作业](https://github.com/willmove/markion/actions/runs/52032690759/job/160901505532)执行。本机独立比较 DMG 内 146 个示例和 MarkNice 目录（清单及 29 个文件）与检出版本，均逐字节一致。源码及包内 MarkNice 均通过 verify-bundle。

### Apple Silicon 候选包

[制品](https://github.com/willmove/markion/actions/runs/52032690759/job/160901505532)为版本号更新前的 0.8.1 分支包，下载 ZIP 的 SHA-256 为 `17024c6533e83b859fd4ee0a3b4898e8b548cdaee49643ebf3ac59643c521a4e`。只读挂载 DMG，复制 Markion.app 后从包内 Contents/MacOS/markion 启动。使用 `target/tmp/release-qa/v082/candidate` 下的 HOME、profile/config 和 profile/cache，核对大纲切换后 session 与 config 路径，日志在 profile/Library/Logs/Markion。按名称定位窗口时另启动了系统已安装版，未编辑其中的文档，已退出。测试仅操作按路径定位的隔离候选 PID 40219，退出码 0。窗口 1180×760，系统简体拼音，界面缩放 100%。未操作 Safari 27.2 或 Word 16.118.1。

[包、程序、233 项资源清单和保存摘要](release-v0.8.2/candidate.json)按时间列出十次磁盘快照。使用系统鼠标和键盘操作独立的 QA.md，含汉字、emoji、组合字符与末尾双列表格。系统拼音在正文首次试验时桌面连接中断，重连后重测表格组合。原始日志有输入法端口和窗口移动提示，未观察到应用退出或错误落盘。

- 在可视编辑末格逐键输入 nihao，观察组合态后按空格得到「2你好」，保存 77 字节。未单独验证系统候选窗位置。末格按 Tab 只增加一行，首次预期漏算列宽填充，按 [Markdown 列宽规则](../../src/table.rs)生成独立预期后复测，两次均为 93 字节。
- 双击 hello 选词并一次粘贴 HELLO，保存 71 字节。源码模式在 hello 后输入 7，保存 72 字节。分栏显示源码和对应的预览。阅读模式尝试输入及退格，返回可视编辑后无未保存标记。
- 每次编辑后保存、撤销一次再保存，五次均恢复原始 71 字节，全文比较一致。截图由桌面会话观察，归档以脱敏逐项记录及文件摘要为准。未发现未解决的 P0 失败。正式包身份和公开渠道另行核验。

### 补充浏览器自检与 Apple Silicon 正式包

使用发布提交构建的 preview-workspace 显式加载候选包内 assets/marknice-workspace，在 ChatGPT 内置浏览器（未提供引擎版本）打开本地 static/self-test.html，显示 `PASS (15 themes + formatting + exports + skin + word + pdf)`。这项检查使用内置样本，未覆盖外部应用互操作或实际打印。服务已退出。

[正式包构建](https://github.com/willmove/markion/actions/runs/52223164921/job/161493595882)的制品 ZIP 摘要为 `d3a1b765acbccd11a9ca143804f88de5091981ffc21121385e2053186833a9bd`。使用新目录 `target/tmp/release-qa/v082/final` 和相同隔离方式，核对 config、session、日志路径与合成文件。启用 Gatekeeper，DMG 和内嵌应用均通过 verify-macos-release.sh。只读挂载 DMG 后复制到测试目录，直接启动 Contents/MacOS/markion，PID 73735 正常退出。没有覆盖系统安装。

- [正式包身份及八次文件比较](release-v0.8.2/final.json)和[逐项结果](release-v0.8.2/final.csv)记录了 v0.8.2 的复测。程序摘要不同于候选，233 项资源的路径与摘要相同。146 个示例和 29 个固定资源通过校验。
- 在同一合成样本上重复系统拼音输入、末格 Tab、双击选词替换和源码数字输入，四次保存结果依次为 77、93、71、72 字节，逐字节与独立预期一致。四次单步撤销后保存均与 71 字节的原文一致。四种模式切换正常，阅读模式下数字键、退格键未改变文档。
- 在英文界面打开示例缩略图库，Daily note 以草稿打开，在阅读模式点击 Template index 后应用内打开英文 README.md。重新校验包内资源未变。发布前手动检查更新显示 Up to Date，未安装更新。日志出现输入法端口和缺少 JetBrains Mono 提示，实测中文与示例文字可读。

## 正式发布与公开复核 · 2026-12-28（UTC+8）

[Markion v0.8.2](https://github.com/willmove/markion/releases/tag/v0.8.2) 于 13:37 公开，已确认为最新稳定版。附注标签指向 [722a926e](https://github.com/willmove/markion/commit/722a926e29ab517376a320ea3f2ec534e2ed792b)。[中英文说明](../release-notes/release-notes-v0.8.2.md)与 GitHub 正文一致。[同一提交的主分支质量检查](https://github.com/willmove/markion/actions/runs/52223164755)和[分支打包](https://github.com/willmove/markion/actions/runs/52223164782)均成功。

- [标签工作流](https://github.com/willmove/markion/actions/runs/52223164921)第 3 次运行的 13 个作业均成功。Intel 交叉构建[第一次](https://github.com/willmove/markion/actions/runs/52223164921/job/161493595555)和[第二次](https://github.com/willmove/markion/actions/runs/52223164921/job/161505803626)因 GitHub 托管运行器容量不足未获分配，未执行构建步骤。两次均只重跑该作业及其依赖的后续工作，标签未变。Windows 质量检查 2715 项通过、0 项失败、6 项默认忽略，含需桌面环境的透明度测试。OpenSpec 严格检查 139 项通过。
- 在 Ubuntu 22.04 上，[x86_64](https://github.com/willmove/markion/actions/runs/52223164921/job/161493596075) 和 [ARM64](https://github.com/willmove/markion/actions/runs/52223164921/job/161493595827) 分别验证安装后的 DEB、解包的 RPM 和 AppImage 内的编辑器，覆盖 X11 文档内容、显示回退、文档转交、启动缓存、故障驱动和 Wayland 首帧提交。DEB 与 AppImage 另有 glibc 2.31 环境验证。x86_64 在 Arch 容器安装 pacman 包。无系统 Vulkan 驱动的两项 Firejail 启动检查均使用随包提供的 Lavapipe，截图显示标题、输入提示和工具栏，见 [x86_64](release-v0.8.2/appimage-x86_64.png) 与 [ARM64](release-v0.8.2/appimage-aarch64.png)。未在 RPM 发行版或 Omarchy 真机安装。
- [Apple Silicon](https://github.com/willmove/markion/actions/runs/52223164921/job/161522349020) 和 [Intel](https://github.com/willmove/markion/actions/runs/52223164921/job/161522349004) 分别在原生主机从最终 DMG 安装并打开可见窗口。两份公开 DMG 与构建制品逐字节相同，均匹配相应启动作业的 SHA-256，且在启用 Gatekeeper 的本机重新通过 verify-macos-release.sh，含 DMG 和应用的 Developer ID 签名、公证票据及程序架构。
- [签名作业](https://github.com/willmove/markion/actions/runs/52223164921/job/161522349017)逐一用 Minisign 验证 10 个更新包。[公开核验结果](release-v0.8.2/public-verification.json)列出两个渠道独立下载的摘要。GitHub 24 个附件均匹配资产摘要。OSS 27 个对象均可访问。13 个包逐一匹配镜像 SHA-256 清单。两个 update.json 版本均为 0.8.2，5 个平台及 5 个系统包的文件名、格式、渠道 URL 和签名均符合预期。镜像 manifest.json 与 packager.toml 也已核对。旧版本升级及未完成的人工矩阵仍适用 V082-EX-01。
