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
