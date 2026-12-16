# Markion 第二阶段 · 舒适现代

**2026 年 12 月 16 日 · macOS arm64 · `feat/comfortable-writing-phase2`**

本轮完成长文试排、沉浸写作和偏好搜索，并复查保存与输入安全。应用代码和原生截图均来自这条开发分支。本文区分实窗系统输入、GPUI 模拟和单元测试。下文的版本号只标记检验来源，发行状态仍见[独立的发布前检查](release-v0.7.6-preflight.md)。

## 基线与方法

- 远端第一阶段 [7155b5b](https://github.com/willmove/markion/commit/7155b5b05c0ba394bbf7dd9d60a5cad3e9e9cb5d) 和当时主干 `8af60ff` 从 `c6d2fbb` 分叉，分别有 6 和 8 个独有提交。第二阶段独立工作树从第一阶段起步，在 [72ca8ee](https://github.com/willmove/markion/commit/72ca8eed8fd5082b27198b6441a89f5a5aef5062) 集成主干。锁定依赖构建通过，第一阶段的 9 项状态、投影和刷新测试全部通过。随后主干 `80e1a6f` 仅更新 Linux 记录和规范归档，在 [83d1efe](https://github.com/willmove/markion/commit/83d1efe2554d76befc1bea00b18d92db1916b053) 集成。与 `cc8c102` 的应用、成员库和依赖文件相同。
- Mac mini，Apple M4，macOS 27.2.1（26B131），Darwin 27.2.0，arm64，Metal 4。镜像远程显示 1920 × 1080、60 Hz，窗口 backing scale 1×。125% 和 150% 是 Markion 界面缩放。Rust 1.100.1，仓库锁定依赖，优化的 dev 构建。OpenSpec CLI 1.13.0 与 [quality.yml](../../.github/workflows/quality.yml) 一致，安装在临时目录。
- 本次构建路径为 `/Users/willm/.codex/worktrees/markion-writing-phase2/markion/target/debug/markion`。每个场景隔离 `HOME`、`CFFIXED_USER_HOME`、XDG 配置、缓存、数据目录及文档，关闭单实例。基线副本 `/tmp/markion-p2-501/markion-base` 的 SHA-256 为 `f5f3d263874f5a8487da8ecf2f78aa794582669a6e08deb90df0c3e9ec6e426d`。
- 用本机 Swift 驱动通过辅助功能调整大小、前台激活并核对目标 PID。使用 Core Graphics 的键盘扫描码、鼠标、像素滚轮事件，按 Ctrl+空格切换 ABC 和系统简体拼音，空格选词。只有系统粘贴用例使用剪贴板。通过 `screencapture` 留取测试窗口或包含系统候选的局部区域，结合窗口标题、磁盘字节、配置差异与截图复核。没有向用户文档输入内容。原生截图只含临时样本。
- [第一阶段 Linux 结果](lightweight-workspace-phase1.md)和 [030af93 旧安装包](release-v0.7.6/030af93/macos-arm64.md)只用来选择场景。不同提交的实窗证据按下表标识，所有复测次数均不加到工作区测试总数中。

## 集成基线和修复后的同例对照

基线是 `72ca8ee`，第一轮修复复测用 `ada968e`（含 `468718a`），最后用 `b964835` 对四个历史问题重新走查。打开五份临时文件，800 × 610，ABC，1 秒静默自动保存。

| 问题与复现 | 集成基线 | 复测和归属 |
| --- | --- | --- |
| MAC-076-06，引用定义、空行、未闭合 text 围栏、正文 x 和末尾 LF 的 18 字节最小样本 | [打开并切到可视化编辑](comfortable-writing-phase2/fence-final.png)，进程存活 | 围栏问题已由主干 `6ec632d` 处理，本阶段未重复改解析器 |
| MAC-076-07，`Base.md` 为 `Baseline\n`。导入 Word，⌘⇧G 打开前往文件夹，⌘V 粘贴 `QA076`，等待约 1.8 秒并取消 | 后台文件变成 `QA076Baseline\n`，14 字节 | 原件保持 9 字节。普通编辑器粘贴仍能写入 14 字节并撤销。剪贴板命令走系统响应链 |
| MAC-076-09，源码、可视化编辑分别在 `A\r\nB\r\n` 第一行右侧点击，按 x 并保存 | 两者均得到 `41 0d 78 0a 42 0d 0a` | 两者均为 `41 78 0d 0a 42 0d 0a`，即 `Ax\r\nB\r\n`，一次撤销恢复 6 字节。最终构建的分栏源码实窗也得到相同结果 |
| MAC-076-10，查找 `needle`，从三处匹配的 First 切到零处的 Base | [面板为零，状态仍是三处](comfortable-writing-phase2/baseFind.png) | [两处反馈均为零](comfortable-writing-phase2/fixedFind.png)。复用当前标签的查询结果 |
| 组字停顿，在候选出现后等待超过 1 秒 | [候选仍在时](comfortable-writing-phase2/baseimeHold.png)，磁盘已出现 9 字节 `zhong wen` | `894d773` 起，到期自动写入会等待非空标记范围结束。保留原延时、冲突检查和写入代次校验 |

系统面板、行尾和查找的处理见[输入与查找设计](../../openspec/changes/archive/2026-12-16-protect-writing-input-and-find/design.md)。候选停顿的独立修复见[自动写入设计](../../openspec/changes/archive/2026-12-16-defer-autosave-during-composition/design.md)。这里只验证自动保存路径，强制退出、手动保存和所有第三方输入法的组合仍需专项覆盖。

## 第一阶段的 Mac 实窗复核

使用 `894d773`，英文窗口 800 × 650，目录夹具关闭自动保存。另一份中文样本核对统计详情。

1. 编辑已保存文档后标题和标签显示未保存标记，⌘S 保存后标记消失，文件与输入一致。激活第二个测试进程，外部修改干净文档，再激活原窗口。原窗口重载外部内容。
2. 目录从 634 项开始，启动后外部新增 `note-0635.md`。⌘⌥F 筛选 `note`，向下滚动至[第 635 项](comfortable-writing-phase2/treeLast.png)，点击打开并连续键入 30 个字符。标题、正文与当前行对应。连续输入是否重筛另由 GPUI 的 100 次编辑检查证明。
3. 有本地编辑时外部改写文件，切回窗口后[保留本地内容并显示磁盘变化](comfortable-writing-phase2/nativeConflict.png)。⌘S 会出现[重载、覆盖、另存副本与取消](comfortable-writing-phase2/conflictSheet.png)。Esc 取消后外部内容仍在，明确选择重载后恢复干净状态。
4. 800 宽点击字符数展开[词数、行列详情](comfortable-writing-phase2/narrow.png)，选区仍在。无文件路径的草稿状态及无变化时不重绘由自动化覆盖。

## 系统输入、选区与四种视图

[最终应用提交 b964835](https://github.com/willmove/markion/commit/b9648350dc3610ee71735088e3204402be157f38) 的可执行文件 SHA-256 为 `c97fd2303027957b33213aa7830ebe74431e625e69062b6b7365421032febc98`。隔离运行的对照副本 `/tmp/markion-p2-501/markion-split` 和再执行锁定构建后的 `target/debug/markion` 校验值相同。后续提交只涉及文档和规范。

### 系统简体拼音与 ABC

在 800 × 650、100% 的可视化编辑中进入沉浸，设静默自动保存 1 秒。逐键输入拼音、切换 ABC 输入 Markdown 标记，中文状态用引号键输入弯引号，再切到 ABC 输入英文和数字。依次停留在候选上约 1.6–1.9 秒后检查文件。

| 操作 | 观察 |
| --- | --- |
| [caiyong](comfortable-writing-phase2/ime-1.png) | 光标在组字末尾，候选位于下方。文件仍为 0 字节 |
| 空格选词后等一次自动保存，继续输入两颗星号、左引号和 [shipai](comfortable-writing-phase2/ime-2.png) | 磁盘仅有 `采用`，6 字节。候选首项为「实拍」 |
| 选词、闭合引号和粗体，再输入 [sucai](comfortable-writing-phase2/ime-3.png) | 候选出现时磁盘仍为 6 字节。提交后与 `采用**“实拍”**素材` 逐字节一致，28 字节 |
| ⌘Z、⌘⇧Z | 一次撤销只去掉「素材」，22 字节。重做恢复 28 字节，分别通过 `cmp` |
| 追加 ` Markion 2026`，⌘S，Shift+← 三次，再退出沉浸 | [选中末尾 026，工具栏和标签恢复](comfortable-writing-phase2/ime-return.png)。磁盘与 `采用**“实拍”**素材 Markion 2026` 一致，共 41 字节 |

另在 `5a12bdd` 用源码视图走过同一混排输入，并在沉浸中对照[组字中](comfortable-writing-phase2/immIME.png)和[首次 Esc 后](comfortable-writing-phase2/immcancel.png)。首次 Esc 只清除组字。`894d773` 在退出沉浸前打开查找，分两次按 Esc 关闭查找并恢复界面。

`83d1efe` 的两进程对照中，A 留在 [niha 候选](comfortable-writing-phase2/two-process-a.png)，激活另一个进程 B，按 Enter 并保存。B 只有 `0a`，A 仍为 0 字节，切回 A 按 Esc 可以取消。这个结论仅适用于本机系统简体拼音，**UOS X11 搜狗的 [LNX-076-07](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md) 仍是 P0 发布阻塞**。

### 布局和原稿完整性

`b964835` 使用同一份 [493 字节混排样本](comfortable-writing-phase2/Writing.md)，包含长链接、行内公式、行内代码、三列表格和 Rust 围栏。启用保留行内语法的现有选项，正文 16 px、44 em。每组从可视化编辑进入沉浸，Esc 退出后依次用 ⌘/、⌘/、⌘R、⌘E 切换源码、分栏、阅读和可视化。每组保留六帧，48 帧用本机 Vision 辅助读标题和状态，人工复核关键画面。下表链接代表帧。

| 宽 × 高（逻辑像素） | Paper 125% | Ink 125% | Paper 150% | Ink 150% |
| --- | --- | --- | --- | --- |
| 800 × 820 | 通过 | 通过 | [分栏](comfortable-writing-phase2/checked-150-Paper-800-split.png) | [沉浸](comfortable-writing-phase2/checked-150-Ink-800-immersed.png) |
| 1280 × 820 | [可视化](comfortable-writing-phase2/checked-125-Paper-1280.png) | [阅读](comfortable-writing-phase2/checked-125-Ink-1280-read.png) | 通过 | 通过 |

8 组均可退出、返回原视图，原稿逐字节比对一致，SHA-256 均为 `f9e30fa8f661dc77df93e03ec8f2b640c7b29969ee630b7430cf8431c12f3a2d`。窄窗中长链接、表格和公式按窗格排版，超出高度的代码区可以滚动。系统组字用例单独执行，未在每格重复整套输入法操作。

**本轮发现并修复的回归。** `83d1efe` 在 800 宽、150% 下，直接打开分栏从标题开始，先进入并退出沉浸再开分栏时[右侧跳过标题](comfortable-writing-phase2/newSplitRestored.png)。恢复未加载的列表时显式设置零偏移，第一次插入内容后就会定位到列表末尾。新增 91 块的 GPUI 用例先失败，得到索引 91，预期 0。`b964835` 仅恢复进入时已挂载的非空列表，模拟用例通过，[同例实窗从标题开始](comfortable-writing-phase2/checked-150-Paper-800-split.png)。

## 偏好设置与排版

- `83d1efe`，800 × 670，Ink，150%。⌘F 输入 `hidden`，回车后鼠标静止，[目标行自动定位并高亮](comfortable-writing-phase2/targetFinal.png)。在搜索框用系统拼音输入[中文](comfortable-writing-phase2/searchFinal.png)，↓、Enter 跳到外观页。搜索只匹配页签、设置名及关键词，不读取用户配置值、文档或密钥。
- [试用预设](comfortable-writing-phase2/trialFinal.png)显示 704 px × 27.4 px，字号 16、行距 100%、段距 12、行宽 44 em。应用自定义值后，配置只变更这四项，分别为 17、105%、13、45 em。源码字号 14 和界面缩放 150% 保持原值。[重启再打开](comfortable-writing-phase2/restartFinal.png)仍显示 765 px × 30.6 px。再调整并取消，配置与重启前保存的配置逐字节相同，原稿散列未变。
- 默认兼容旧配置的 860 px 上限。应用长文样式会关闭自适应宽度。再次开启自适应时优先铺满可用区域。标准行宽只清除 `reading_measure`。行距沿用源码和渲染区共用的设置，行宽只约束阅读与可视化编辑。44 em 是按字号换算的上限，实际断行取决于字体、标点与可用空间。
- `b964835`，德语 Paper，800 × 720，150%。[搜索 schrift 时焦点和悬停可区分](comfortable-writing-phase2/de-search.png)，[到达 60 em 时加号禁用](comfortable-writing-phase2/de-measure.png)，点击后仍为 60。用方向键可横向滚到[最后一页](comfortable-writing-phase2/de-last.png)，文档字节一致。
- 最终应用在 800 × 720、150% 下用 8 个独立配置逐一打开偏好，Tab 搜索 `font`，↓、Enter 跳转，Esc 关闭。Paper 覆盖英语、繁体中文、法语、西班牙语，Ink 覆盖简体中文、日语、德语、韩语。16 张检验帧与 8 次文档比对中未见文档改写。代表帧见[法语结果](comfortable-writing-phase2/local-fr-Paper-font.png)、[繁体中文定位](comfortable-writing-phase2/local-zh-hant-Paper-jump.png)、[韩语定位](comfortable-writing-phase2/local-ko-Ink-jump.png)。各语种的本地化搜索词另有自动测试。

## 自动化与质量检查

| 范围 | 结果 |
| --- | --- |
| GPUI 模拟交互 | 新增 8 项。覆盖三种可编辑区域的 CRLF、查找切换、组字延时后提交与取消、试排与缓存复用、沉浸还原与查找、组字优先与新编辑、首次分栏、偏好搜索键盘隔离。第一阶段已有用例还验证了 100 次输入仍复用原目录投影，焦点归还、选区方向与长文滚动由模拟用例检查 |
| Rust 单元测试 | 新增 2 项。行宽旧配置、读写及边界，八种语言和七个偏好页签的名称与关键词检索。GPUI 与单元测试均包含在全工作区统计中 |
| `cargo test --workspace --locked --no-fail-fast` | 54 份测试汇总，**2,606 通过、0 失败、5 忽略**。初次全量运行的 6 个路径断言因 macOS 临时目录 `/var` 与 `/private/var` 别名而失败。`a131239` 只统一测试夹具根路径，保留断言 |
| `cargo fmt --all --check`、`cargo build --locked --bin markion`、`git diff --check` | 通过。测试编译提示 Linux 包管理器的两个方法在本机未使用。实窗日志提示 JetBrains Mono 不可用，代码块以回退字体显示 |
| `cargo clippy --workspace --locked` | 命令成功，仍有风格、参数数量和未使用依赖等警告。没有进行无关批量修复 |
| `cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace` | 验证 29 个文件，6,796,656 字节 |
| `openspec validate --all --strict --no-interactive` | 归档前 133 项通过，0 失败。三份变更分别严格校验后经 CLI 归档，同步 5 份能力规范。归档后 130 项通过，0 失败 |

### 边界与补测步骤

- 5 项既有忽略项包括 DOCX、Pandoc PDF 和导出后备路径集成各一项，外部图片和 GitHub 实时更新各一项。机器没有 Pandoc 和 XeLaTeX。没有运行签名、公证、安装包或更新器验收，也未以本地测试代替 Windows CI。
- 本机验证了像素滚轮事件。还需接入实体触控板，在 800/1280 宽的长文和文件树上做双指慢滚、加速、松手惯性和反向滚动，核对第 635 项、选区和沉浸退出锚点。另在 Retina 2× 上复查 125%/150% 时首尾行候选位置、表格和行内公式。没有进行实体触控板、Retina、VoiceOver 或人工长时写作舒适度测试。
- 未实测 Intel Mac、Windows、Linux X11/Wayland、第三方输入法和各语言 × 各主题的全组合。对旧版导出脚注等其他发布问题不作结论。前台输入演练不覆盖强杀恢复、断电、真实云同步或硬件耗电。

[写作与设置设计](../../openspec/changes/archive/2026-12-16-improve-comfortable-writing/design.md) · [用户指南](../user-guide.md) · [快捷键](../keyboard-shortcuts.md) · [路线图](../lightweight-workspace-roadmap.md) · [第三阶段提示词](../lightweight-workspace-phase3-handoff.md)
