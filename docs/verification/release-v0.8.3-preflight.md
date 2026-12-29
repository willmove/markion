# Markion v0.8.3 发布验收记录

## 发布前检查 · 2026-12-29（UTC+8）

[对比 v0.8.2](https://github.com/willmove/markion/compare/v0.8.2...v0.8.3) 的候选为干净的 [3c318352](https://github.com/willmove/markion/commit/3c318352bc792447796b3e193dd457eb22ef363e)（候选分支 CI 所检代码不含后续版本号改动；本机仅对 `Cargo.toml`、`Cargo.lock`、`packager.toml` 做了 `0.8.2` → `0.8.3` 版本号同步）。[分支质量检查](https://github.com/willmove/markion/actions/runs/52270595803)（Windows 质量门禁、OpenSpec 1.13.0）和[分支原生打包](https://github.com/willmove/markion/actions/runs/52270595753)（Windows NSIS/ZIP、macOS arm64 与 x86_64、Linux x86_64 与 ARM64 各包及两种 AppImage 无 GPU 冒烟）均通过。

本版自 v0.8.2 起包含两项用户可见变更（另有一次 v0.8.2 发布后的文档/README 刷新提交 `bb7bea13`）：

1. [代码语言菜单与行内代码连续底色](../../openspec/changes/archive/2026-12-28-improve-rendered-code-controls/proposal.md)（[tasks](../../openspec/changes/archive/2026-12-28-improve-rendered-code-controls/tasks.md)）：Visual Edit 代码块语言芯片新增可搜索下拉菜单（含 Plain text、Mermaid，可搜索选择或直接输入自定义标识），选择只替换语言 token；连字符行内代码折行时每行片段保持连续底色与自然字距。
2. [Mermaid 源码高亮示例](../../openspec/changes/archive/2026-12-28-highlight-mermaid-source/proposal.md)（[tasks](../../openspec/changes/archive/2026-12-28-highlight-mermaid-source/tasks.md)）：`mmd` 与 `mermaid-source` 围栏按高亮源码显示而非渲染图表，`mermaid` 围栏仍渲染图表；外层四反引号可展示包含 ```` ```mermaid ```` 与 ```` ``` ```` 的完整示例且 Copy 包含内层围栏。规范增量见两项归档目录内 `specs/`。文档与偏好格式无变更，无需迁移数据；仅在可视编辑选择语言时走常规版本化文档编辑。

### 本版实机验收例外 V083-EX-01

维护者在 2026-12-29 10:57（UTC+8）对发布前提交中的待审清单明确回复授权，原文如下：

> 授权 v0.8.3 单次实机验收例外 V083-EX-01（范围为上述未测跨平台人工项、安装与旧版升级矩阵、外部互操作/DOCX 矩阵及保留的首轮观察行），继续发布并更新 README 推送。

本版仅此一次适用 **V083-EX-01**，范围即上述引文列明的：未测跨平台人工项、安装与旧版升级矩阵、外部互操作／DOCX 矩阵及保留的首轮观察行。维护者最初的发版请求原文为「发布新版本到GitHub，并更新README和推送。」，本段的维护者直接引文即本版例外授权证据。未执行和受阻项均保持 NOT_RUN／BLOCKED 原状态、不计为通过；保留的首轮观察行保持原记录与原因。已知确认的 P0 产品失败（本轮未发现未解决项）、自动化质量门禁、全平台原生构建、Developer ID 签名与 Apple 公证、原生安装启动冒烟、GitHub 发布、更新签名与清单、OSS 镜像及公开哈希核验均**不在例外内**，必须全部实际通过。逐项状态见[candidate.csv](release-v0.8.3/candidate.csv)（PASS 行不填例外编号；NOT_RUN、BLOCKED 及保留首轮行均标注 `V083-EX-01`）。

- **其他平台与安装包人工矩阵**：本机仅有 Apple Silicon（M4）macOS 桌面。Windows x64（NSIS、便携 ZIP）、真实 Intel Mac（x64 DMG，分支为交叉编译构建且未在 Intel 真机运行）、Linux x86_64 与 ARM64 的 X11 和 Wayland 桌面上的手动安装、交互、真实输入法、剪贴板、窗口边角、各主题/八语言/真实缩放（150%/200% 或 macOS 实际档位）及最小窗口组合均未在本机实测。分支 CI 的原生构建、146 个示例与 29 个 MarkNice 文件包内核验、Linux DEB/RPM/AppImage/pacman 自动验证（glibc 2.31、Focal Mesa 20.0 llvmpipe、pacman 容器安装启动）和两种 AppImage 无 GPU Firejail 非空白窗口冒烟均通过，但只覆盖自动启动与包完整性，不能代替桌面人工矩阵。
- **干净安装、卸载保留与旧版升级路径**：本机未在专用测试账户或 VM 快照中做干净安装、卸载、覆盖日常安装或升级；未做浏览器下载后从 Finder 在启用 Gatekeeper 下的首次启动；未从 v0.8.2 实测十条签名升级路径（Windows NSIS、macOS arm64/x64 `.app.tar.gz`、Linux AppImage/DEB/RPM/pacman、ARM64 Linux 三格式）及脏文档拒绝更新、授权取消、签名失败、手动回退、稍后安装、自动下载开关等分支。本机 P06 仅实测了发布前的菜单「检查更新」界面（显示 `Up to Date` 并经 OK 关闭，未安装任何更新）；候选包本身版本号为 0.8.2 且无正式标签签名清单，签名升级按规则保持未测。正式标签构建完成后仍需补做正式包核验与（如获授权范围内）最终检查。
- **外部互操作、DOCX 来源与未覆盖用例分支**：MarkNice 外部浏览器预览、微信粘贴、Office/Microsoft Word 排版、次要查看器、实际打印 PDF 等外部互操作矩阵未测（本机仅完成候选包内资源的内置 self-test.html 自检，见下文）；真实来源 DOCX 生产者兼容矩阵未测，不以合成样本替代；本机缺少 `pwsh` 与已确认的 Pandoc/XeLaTeX 环境（PowerShell 门禁由分支 CI 代跑通过，默认忽略的 5 项测试未在本机单独补跑）；其余未列为 PASS 的用例分支（如 D02–D04/D06–D10 等其余分支、W 工作区、G Git 双端、A AI mock、P04 窗口边角拖动、P05 1000 键连续输入与四档大文档等）均未执行，逐项见 `candidate.csv`。
- **两项需维护者知情的实测观察（未隐去、未改标为通过）**：
  1. `run-002` 首次在表格末格测试拼音时，`ITABC` 虽已选中，但 `n,i,h,a,o` 五个键均直接以未标记文本落入单元格（`2nihao`），空格又插入一个普通空格，未出现组合串或候选窗。按[执行指南](../testing/codex-runbook.md)第 6 条做了原生应用对照：同一辅助工具发出的同一串 `CGEvent` 在原生 TextEdit 中正常触发拼音组合（出现下划线 `ni hao` 和候选窗「你好…」）。随后在 Markion 干净新进程中，正文和表格末格在冷启动首键、R01 方向键前缀、CLI 切换输入法、真实 `Ctrl+Space` 快捷键切换输入法等至少 5 轮变体下均正常进入 `ImeComposition` 组合、候选窗随光标、空格提交 `你好`、一次撤销恢复原文、Redo 恢复，未能复现该单次未组合现象。原始首轮失败与连带 Undo 行按 `FAIL` 保留在 `candidate.csv`（标注单次未复现 IME 未组合事件，不判作已修复的产品缺陷，也不计为通过）。
  2. 行内代码在**非聚焦渲染态**下的连续底色与自然间距已通过全分辨率裁剪核对（连字符折行处无内圆角、无内边距、无背景缝），且跨行内代码双击选词与一次粘贴替换、一次撤销均逐字节一致。但在**光标进入行内代码、反引号定界符露出**的源码编辑态下，观察到按连字符片段分别绘制的底色分界。规范 `Continuous inline code decoration` 针对「Visual Edit, Read and the rendered pane of Split Preview 展示单个行内代码 span」；聚焦源码揭示态是否也在该规范要求范围内，请维护者一并判断（该行标为 `NOT_RUN` 待确认，未自行计为 PASS）。

### 自动化与版本

本机为 macOS 27.2.1 (26B131)，Apple M4（arm64），显示器 1920×1080 @1x。Rust/Cargo 1.100.1，Python 3.15.0（`/opt/homebrew/bin/python3.15`，系统自带 3.9.6 未用于 `prepare.py`）。本机没有 `pwsh`，PowerShell 脚本门禁与包内资源脚本核验由分支 CI 完成并核对日志；本机另用字节级 Python 比较复核包内示例与 MarkNice 目录。

版本改动仅涉及 `Cargo.toml`、`Cargo.lock` 和 `packager.toml`，三文件 `git diff --binary` 的 SHA-256 为 `5a3a946b187b56e11415265eb09d467b7c0578722d0fdd27339f537f243bf602`。`cargo metadata --no-deps` 与 `Cargo.lock` 中 11 个工作区包全部解析为 `0.8.3`。

[检查摘要](release-v0.8.3/workspace.txt)及门禁日志记录了各项结果：`cargo check --workspace`、`cargo fmt --all -- --check`、`cargo clippy --workspace` 均通过（仅有非阻断警告）；`cargo test --workspace` **54 个测试套件共 2731 通过、0 失败、5 默认忽略**（较 v0.8.2 多 8 项通过，全部测试进程退出码 0）；`verify-bundle` 在源码及候选包内 MarkNice 目录均验证 29 个文件（6800543 字节，`c009c1ec7e7c92f89afa5a32edcb126b5296bda7`）；`prepare.py check` 核验 62 组用例资料与 14 个文档页面通过；`git diff --check` 通过。本机 OpenSpec 1.14.1 严格模式仍与 v0.8.2 一样将长需求文本警告计为失败（58 过、81 败）；按质量工作流固定的 1.13.0 严格检查 **139 项全部通过**，`openspec doctor` 正常，未修改规范。

### Apple Silicon 候选包与隔离核验

候选制品取自[分支打包 arm64 作业](https://github.com/willmove/markion/actions/runs/52270595753/job/161646352532)（`markion-macos-arm64`，制品 ID `18040473556`，制品 ZIP 摘要 `sha256:0330968315cfd81556bb1b6ba5c2cec0c5aedfa986d6c7a441488bae714921a3`）。包内 DMG 为版本号更新前的 `Markion_0.8.2_aarch64.dmg`，SHA-256 为 `5e9ee31bf50688e444de92d9474879bb5b0d67067d8cbd0c641d49493a10ec19`；程序 `Contents/MacOS/markion` SHA-256 为 `9688cafab94ae1f9ece65154369aa667e2b352c9a3a49591def1819f0e83629c`（arm64 Mach-O）。`codesign --verify --deep --strict` 通过；分支构建按预期为 ad-hoc 签名（`flags=0x10002(adhoc,runtime)`），Developer ID 签名与公证留待标签正式包验证。

使用 `target/tmp/release-qa/v083/run-001` 至 `run-006` 六个独立 run（均由 `prepare.py prepare` 生成，素材清单 SHA-256 均为 `ed19e977d4f540a1ff60f4f32149985bf6a59bc2edea6f88db46a7708b886ab2`）。每个 run 通过 `ditto` 独立复制候选 `Markion.app`（程序哈希一致），仅给子进程设置 `HOME=<run>/profile`、`XDG_CONFIG_HOME=<run>/profile/config`、`XDG_CACHE_HOME=<run>/profile/cache` 并直接启动包内二进制（未覆盖任何已安装应用）。先点击 `Show outline` 改动无害设置，确认大纲显示、`config.toml` 写入 `<run>/profile/config/markion/config.toml`（`outline_visible = true`），日志写入 `<run>/profile/Library/Logs/Markion`，`lsof -p <候选PID>` 核对没有任何文件打开在用户的 `/Users/willm/.config` 或 `~/Library/Logs` 下。宿主另有一个先前启动的 `./target/debug/markion`（PID 31962，非本轮启动），全程未对其发送信号或输入；辅助工具每次发键鼠事件前强制核对前台 PID 等于目标候选 PID，不一致即中止（本轮一次点击落点偏出窗口导致前台变为其他应用时，保护正确中止、未向该应用发送后续按键）。所有六个候选进程均已通过 `Cmd+Q`（或 `D05` 的 `Don't Save` 分支）正常退出，用户剪贴板测试内容已清空，系统输入法已恢复为原 `com.apple.inputmethod.SCIM.ITABC`。

真实输入方式：Swift `CGEvent` 投递到 `.cghidEventTap`（修饰键发送真实 `flagsChanged` 按下/抬起序列，可打印字符键不含预置 Unicode 字符串以保证系统输入法接管），辅以 Accessibility 只读读取按钮/菜单项位置，每次点击/按键前确认前台 PID。每张窗口截图用 `screencapture -l <windowID>` 仅截取本候选窗口（不含个人桌面或其他窗口）；拼音候选窗用 `-R` 区域截图核对光标跟随。每次关键编辑后用 `Cmd+S` 落盘，再以独立构造的预期文件执行官方 `prepare.py compare` 做全文逐字节比较。截图留在 `target/tmp` 本地证据目录，归档只保存脱敏哈希、逐项记录与公开 CI 截图，不含个人路径。

[candidate.json](release-v0.8.3/candidate.json) 和 [candidate.csv](release-v0.8.3/candidate.csv)（452 行：61 `PASS`、10 首轮/观察保留非 PASS、194 `NOT_RUN`、187 `BLOCKED`）列出全部展开结果。各组实测情况：

- **P01 / P03 / P02 / P06（本机覆盖子集）**：独立复制候选包在多个隔离配置下均打开可见窗口，文字、中文、emoji、表格和代码/图表正常显示；大纲开关持久化写入隔离配置；包内 146 个示例与 29 个 MarkNice 文件逐字节匹配且使用画廊后未变；英文 `Examples and Templates` 画廊打开，`Daily note` 以未命名草稿在新标签打开，阅读模式点击 `Template index` 在应用内新标签打开英文 `README.md`（标题 `Markion Examples and Templates`）；发布前手动检查更新显示 `Up to Date`。
- **E01 四模式与只读边界（PASS）**：Visual Edit、Source（`View → Source/Split Preview`）、Split Preview（左源码右预览双栏截图确认）与 Read 往返正常；Source 第 3 行行尾插入 `7` 保存 311 字节与独立预期一致，一次撤销恢复 310 字节基线；Read 模式点击后输入 `7`/`x`、退格、`Cmd+A` 后输入均未改变内存或磁盘内容，返回 Visual Edit 标题无脏标记（首轮一次点击落点与 5 连右箭头合并导致插到第 5 行的行已保留为 `FAIL` 并注明测试者原因，随后一次撤销已回基线，attempt 2 用 `End` 单键通过）。
- **E02 选词与撤销（PASS，含首轮预期说明）**：Visual Edit 双击只选中 `hello`（截图确认不含 `world`）。一次性粘贴 `HELLO` 保存 310 字节精确匹配，一次撤销恢复 310 字节原文。逐键输入 `HELLO` 保存 310 字节匹配；按 E02 规范「首次替换和后续连续键入各自撤销」，一次撤销回到首键替换后的 `H`（306 字节精确匹配），第二次撤销恢复 `hello`（310 字节匹配）——初设「一次撤销直接回基线」的不符行已作为测试者预期调整保留说明，不计为产品缺陷。行内代码中双击 `alpha` 后粘贴 `ALPHA` 保存 500 字节精确匹配，一次撤销回 500 字节基线。另有两次把 `omega` 位置点偏到行内代码外 `end` 词的测试者落点行已保留并注明（落点处选词替换本身准确）。
- **E05 系统拼音 IME（干净复测全过；首轮一次未组合事件保留披露）**：
  - 正文段落：`nihao` 保留 4 秒以上（区域截图见下划线 `ni hao` 与光标下方候选窗 `1 你好 …`），空格提交得到 `hello 中文你好`（34 字节精确匹配），**一次撤销**恢复 28 字节基线而非残留拼音；组合中按 `Esc` 取消无残留（28 字节匹配）。首轮一次 `Cmd+Shift+Z` 因辅助工具把 `shift+cmd` 当单字符串未加修饰键而输入了字面字母（测试工具缺陷，随后修复为逗号/加号兼容并补发 `flagsChanged` 事件），保留首行记录并在 `run-004` 重测 Redo 通过。
  - 表格末格（干净基线）：`nihao` 空格提交得到 `2你好`（52 字节，内容精确为原行 `2` → `2你好` 的单元格局部替换，非结构输入不重排整表填充；首轮预期误套整表填充列宽 58 字节的行已保留说明且哈希 `31e481fa...` 已交叉核对一致）；一次撤销恢复 46 字节基线，`Cmd+Shift+Z` Redo 恢复 `2你好`（52 字节），再撤销回 46 字节基线，全部经 `prepare.py compare` 退出码 0 通过。
  - `run-002` 首轮表格未进入组合态事件及连带 `Undo1` 两行如实标为 `FAIL` 并披露于上节「两项需维护者知情的实测观察」。
- **R01 / R02 表格（PASS）**：单元格点击与上下左右纯导航不改源（保存后 46 字节与基线一致）；单元格插入 `7` 得 `27`（47 字节）→ Undo（46）→ Redo（47）→ Undo（46）全部精确匹配；末格按 `Tab` 只新增一行对齐空行（按 `src/table.rs` `format_markdown_table` 最小列宽 3 独立计算预期 68 字节精确匹配，首轮预期多拼尾部换行的行已保留说明），Undo 回基线、Redo 重现加行、再 Undo 回基线全部通过；单元格内 `Shift+Enter` 插入 `<br>`（`| 1<br> | 2 |`，50 字节精确匹配），截图确认未拆成新表，一次撤销回基线。
- **R05 代码语言菜单（PASS）**：悬停 `rust` 代码块出现语言芯片和 chevron 按钮；点击 chevron 打开下拉菜单（顶部 `Search or enter language` 搜索框，列表滚动定位并勾选当前 `rust`），按 `Esc` 关闭且文件 500 字节不变；输入 `mermaid` 过滤出 `mermaid` 与 `mermaid-source`，按 Enter 后仅第一块围栏语言变为 `mermaid`（503 字节精确匹配）且一次撤销恢复；输入自定义 `my-custom-lang` 显示 `Use “my-custom-lang”`，回车只替换 token 并保留代码正文（510 字节精确匹配）且一次撤销恢复；用滚轮滚到列表顶部点击 `Plain text`，在带尾随参数的 ```` ```rust extra ```` 围栏上正确得到 ```` ```text extra ````（没有把 `extra` 提升为语言，500 字节精确匹配）且一次撤销恢复。
- **R06 / Mermaid 源码与 Copy（PASS）**：`mermaid` 围栏渲染 `Begin → Finish` 图表；`mmd` 和 `mermaid-source` 在 Visual Edit 与阅读模式均显示语法高亮源码；外层四反引号 ````mmd` 块把内层 ```` ```mermaid ```` 与 ```` ``` ```` 作为同一代码块第 1、4 行显示。阅读模式悬停并点击三个块的 `Copy`，剪贴板逐字节匹配独立预期：前者 37 字节（SHA-256 `4a0c1987f83d492de6b7066007334a47df3bd44777e18a17b18398ddf9b60af0`）、`mmd` 42 字节（`14a3d223c1e5098a8354ff816bf4850be5b1583b94d1571f4d4a2352edb4eee1`）、外层四反引号块 56 字节（`56f68d9741a42318ad4b299ad33f3cdfb8f13c47a8be2ebc77a3e2c5062a675e`，完整包含内层开闭围栏及末尾换行）。首轮一次 `mermaid-source` 读数因辅助工具 `print()` 自带换行多出 1 字节，改为原始字节输出后三次 Copy 哈希全部一致。
- **行内代码连续底色与源码映射（非聚焦渲染态 PASS；聚焦源码揭示态列为待确认观察）**：未聚焦时跨行连字符行内代码的放大截图显示两段背景各自连续、连字符处无内边距/内圆角/缝隙，折行保留；双击行内代码内 `alpha` 粘贴替换为 `ALPHA` 与一次撤销均逐字节精确匹配，证明文本映射未受折行影响。聚焦露出反引号态的分段底色现象已单列待维护者确认，不自行判为通过或产品缺陷。

### 补充 MarkNice 内置自检与分支 AppImage 冒烟截图

使用从本机源码构建的 `preview-workspace`，通过 `MARKION_MARKNICE_WORKSPACE_DIR` 显式指向候选包内 `Markion.app/Contents/Resources/assets/marknice-workspace`（其上层 `assets/markion.png` 同样来自候选包），在 Kimi Code 内置浏览器中打开本地 `static/self-test.html`。首次后台标签不可见时，浏览器暂停后台 `requestAnimationFrame` 使 Mermaid 异步光栅化停在中途；将内置浏览器面板切为可见前台后自检立即跑完，页面状态栏显示 **`PASS (15 themes + formatting + exports + skin + word + pdf)`**（`status` 由 `results.every(r => r.pass)` 计算得出，代表全部条目通过）。标签页与服务随后已关闭（服务收到 `SIGINT` 优雅退出）。该项仅覆盖内置样本自检，不能替代外部浏览器、微信和 Word 互操作矩阵。

分支 CI 两张无 GPU Firejail AppImage 冒烟截图已下载并目视核对：x86_64 与 ARM64 均为非空白窗口，有标题栏、`Untitled.md` 标签页、`Start writing...`、Open / Examples and Templates / Quick Open 按钮和底部状态栏。分别归档为 [appimage-x86_64.png](release-v0.8.3/appimage-x86_64.png) 与 [appimage-aarch64.png](release-v0.8.3/appimage-aarch64.png)。

正式标签包身份、Developer ID 签名与公证、原生安装启动冒烟、GitHub/OSS 公开渠道与清单复核，以及最终包上的 P01/P02/P06/P07 子集复核，均须在标签工作流完成后另行记录（见本文件后续章节）。

## 正式发布与公开复核 · 2026-12-29（UTC+8）

[Markion v0.8.3](https://github.com/willmove/markion/releases/tag/v0.8.3) 已公开为最新稳定版（非草稿、非预发布），附注标签指向发布提交 [`3155bde8`](https://github.com/willmove/markion/commit/3155bde80ec6a083e502950af6c5bac2fa6a3791)。[中英文说明](../release-notes/release-notes-v0.8.3.md)与 GitHub Release 正文逐字一致，含 `v0.8.2...v0.8.3` 完整对比链接。[标签工作流](https://github.com/willmove/markion/actions/runs/52437219413)第 1 次运行全部作业通过（同提交 main 质量门禁 run 52437219336 也通过）。

### 标签构建、签名与冒烟核验

- 标签质量门禁（Windows 上格式、Clippy、全工作区测试、固定 MarkNice 包、OpenSpec 1.13.0 严格检查）通过。macOS arm64 构建首次排队等 `macos-latest` 运行器约一小时后于 11:58:49 获得运行器并一次构建成功；其余构建和下游作业均按工作流推进，标签 `v0.8.3` 始终指向原提交未改动、未重建。
- 本版 macOS 两个标签作业均为 Developer ID 签名并附加公证票据。在开启 Gatekeeper 的本机对标签 arm64 DMG 和下载的两份公开 DMG 运行 `scripts/verify-macos-release.sh`，均通过：DMG 与应用 `codesign --verify --deep --strict`、`xcrun stapler validate`、`spctl` 显示 `source=Notarized Developer ID`、架构分别为 `arm64` / `x86_64`，Developer ID Application 团队 `MY2Y7T53XG`。两份公开 DMG 的 SHA-256 与 `macos-launch-arm64`、`macos-launch-x86_64` 原生安装启动任务的记录逐字节一致，两个启动任务均确认打开了可见窗口。
- 两种 Linux AppImage（x86_64 与 ARM64）在无系统 GPU／Vulkan 驱动的 Firejail 冒烟均通过，标签冒烟截图已核对为非空白窗口（标题、`Start writing...` 与工具栏可见），见 [tag-appimage-x86_64.png](release-v0.8.3/tag-appimage-x86_64.png) 与 [tag-appimage-aarch64.png](release-v0.8.3/tag-appimage-aarch64.png)。Linux 构建作业验证了 glibc 2.31 依赖、Focal Mesa 20.0 回退、Arch 用户空间 pacman 安装启动及各安装格式 146 个示例与 29 个 MarkNice 文件。签名作业对十个更新包逐一用 Minisign 验签通过。

### 正式包 Apple Silicon 实测与公开渠道复核

- [正式包本机结果](release-v0.8.3/final.json)与[逐项结果](release-v0.8.3/final.csv)记录了 v0.8.3 标签 arm64 DMG（SHA-256 `928aafc8172e97a25f9a8030e27dcfbca8407be27781f6591c331ff1522aba43`，程序 SHA-256 `a6ec493a1a32fca10a9bb65a68b6522b923bf21eaf610f224f328972e686f5e7`）在本机的复核。包 `CFBundleShortVersionString` 为 `0.8.3`、启动日志为 `version="0.8.3"`，程序为 arm64；包内 146 个示例和 MarkNice 文件与检出一致且 `verify-bundle` 通过，233 个资源文件摘要已记录。测试均使用 `ditto` 独立副本和 run 内 HOME/XDG 配置缓存，进程未打开用户配置或日志目录，退出后已确认全部退出。
- 正式包实测通过项：隔离副本打开可见窗口与大纲写入隔离配置；双击 `hello` 一次粘贴 `HELLO` 保存 310 字节精确匹配、一次撤销回 310 字节原文；表格末格 `Tab` 只加一行对齐空行（68 字节匹配规则）及一次撤销回 46 字节基线；**真实 `Ctrl+Space` 快捷键切换输入法路径**下首键 `n` 即进入拼音组合，`nihao` 组合 4 秒以上候选窗显示后空格提交 `你好`（18 字节精确匹配 `hello world你好`）、一次撤销回原文（12 字节）、Redo 恢复 `你好`（18 字节）、再撤销回基线（12 字节）；表格末格另以真实 `Ctrl+Space` 切拼音输入 `nihao` 提交 `2你好`（52 字节精确匹配）并一次撤销回 46 字节基线。上述各项连续多次干净往返均通过。
- **正式包保留的首轮观察披露（适用 V083-EX-01 已授权的首轮观察范围）**：在本机正式包第一次脚本批次中，先切到 ABC 再经外部 CLI `TISSelectInputSource` 切回 ITABC 后约 2.4 秒输入拼音，`nihao` 未进入组合而落成字面字母并插入空格（记录为两行 `FAIL`，状态未改为通过，标 `V083-EX-01`）；随后同一正式包专项复测（上一条）在真实 `Ctrl+Space` 切换路径和再次 CLI 切换路径下共 8 次组合全部正常通过，证明不是稳定的产品 P0 功能失效，而为偶发输入法会话激活时序现象。其余未在本机重跑的全矩阵项与未验升级路径在 `final.csv` 保持 `NOT_RUN`/`BLOCKED` 并标 `V083-EX-01`，不计为通过。
- [公开核验结果](release-v0.8.3/public-verification.json)记录了两个渠道独立下载的哈希。GitHub Release 共 **24 个附件**（13 个安装包/应用归档、10 个 `.sig`、`update.json`）名称齐全且与资产摘要一致；**OSS `latest/` 共 27 个对象**均可下载，13 个包逐一匹配 `sha256sums.txt` 并与 GitHub 对应包字节相同。两侧 `update.json` 版本均为 `0.8.3`，5 个 `platforms` 与 5 个 `system_packages` 的文件名、格式、各自渠道 URL 和签名内容一致（同签名）；OSS `manifest.json`（13 个资产）、`packager.toml`（与标签提交一致且版本 `0.8.3`）均已核对。未实测的旧版升级路径和未完成人工矩阵继续适用 **V083-EX-01** 披露，不声明已通过。
