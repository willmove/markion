# Markion v0.7.6 发布前实机验收进度

## 2026-12-17 同版本重发 · V076-EX-02

原版在启动恢复或打开含截断 HTML、SVG 标签的文档时可能卡死。[修复提交 8e9441b](https://github.com/willmove/markion/commit/8e9441b3659493b19c9442dba05b672509f4292e)确保预览和表格扫描遇到未闭合的 `<` 时继续前进。没有更改存储格式、依赖或按版本缓存预览的逻辑。原版与重发版都显示 0.7.6，已装原版的用户需要手动重新下载并安装。

维护者明确授权将公开的 `v0.7.6` 附注标签从 `ac27f07920f09821d30c12eb72ed310844753d44` 移至修复版发布提交，并替换 GitHub 和 OSS 的发行文件。[原版校验记录](release-v0.7.6/public-verification.json)保留用于区分两批包。下方 12 月 16 日的结果仅适用于原版。

为尽快修复挂死，维护者单独批准本次例外 **V076-EX-02**。未完成的跨平台实机 P0/P1 矩阵、输入法和浏览器／微信／Office 互操作、最终安装包 P01/P02/P06/P07 及七条旧版签名升级路径仍为 NOT_RUN 或 BLOCKED。原版授权不延用。工作区测试、挂死专项复验、标签质量检查、四个原生构建、两种 Mac 公证安装启动、AppImage 无 GPU 启动、七份更新签名、GitHub 发布和 OSS 镜像均须通过。

### 正式重发结果

- 附注标签 `v0.7.6` 指向 [1112821](https://github.com/willmove/markion/commit/1112821b13a3162376471227a193d9433dd5f735)。[main 质量检查](https://github.com/willmove/markion/actions/runs/49966513577)、[main 打包](https://github.com/willmove/markion/actions/runs/49966513566)和[标签工作流全部 11 个作业](https://github.com/willmove/markion/actions/runs/49966513410)均通过。两种 Mac 签名、公证、安装后启动和 AppImage 无 GPU 启动成功。两个公开 DMG 的 SHA-256 分别与原生启动作业记录匹配。
- [原 Release 页面](https://github.com/willmove/markion/releases/tag/v0.7.6)保留 12 月 16 日的初次发布日期。12 月 17 日替换全部 18 个附件，附件 ID 和摘要均已更新。实下载核验 GitHub 全部附件和 OSS 全部 21 个对象，10 个包的 SHA-256 与镜像校验表逐项一致。两套更新清单分别指向本渠道的 4 个平台包和 3 个系统包，7 份签名内容跨渠道一致，密钥标识沿用原版。[公开资产校验记录](release-v0.7.6/rebuild-public-verification.json)
- 按下方候选包方法复验 GitHub 发布的 Windows 便携包。截断 SVG 和表格两个样本均成功打开，随后分别在 388 毫秒和 378 毫秒内处理第二次打开请求，两个原件均未改变。[正式包与候选包记录](release-v0.7.6/rebuild-windows.json)。V076-EX-02 中其余项目仍待验。

### 重发前检查

- 以 `8e9441b` 为基准。[首次质量检查](https://github.com/willmove/markion/actions/runs/49964314698)在 rustfmt 处停止。仅为新增表格回归测试的断言换行，运行时代码不变。Windows 11 10.0.26300、Rust 1.100.1、OpenSpec 1.13.0。隔离素材清单 SHA-256 为 `f2ea48d67f62b383cdc92dce5772fa379cbb495f0dd93dc050ccae3b303723aa`。
- 11 个工作区包及打包配置均为 0.7.6。格式检查、131 项 OpenSpec 严格校验、144 篇示例和 62 组测试素材检查通过。素材检查只验证测试输入。
- `cargo check --workspace --locked` 和 Clippy 通过，保留编译警告。`cargo test --workspace --locked` 通过 2,591 项，失败 0 项，按默认设置忽略 6 项（3 项导出、1 项 Windows 桌面效果和 2 项联网测试）。两项未闭合标签回归以及缓存复用、编辑失效测试通过。MarkNice 固定资源 29 个文件校验通过。
- [候选构建](https://github.com/willmove/markion/actions/runs/49964314791)的 Windows 便携包分别冷启动打开含截断 SVG 和表格的两份 Markdown 文件。每次都使用独立配置和恢复目录，禁用自动保存与启动更新。确认会话记录的活动文件正确，间隔 2 秒采样 4 次，随后用同一配置发起第二次文件打开请求。原进程分别在 420 毫秒和 382 毫秒内把活动文件切换到探测文档，原文件 SHA-256 未变。[样本、包和程序哈希、CPU 与会话检查记录](release-v0.7.6/rebuild-windows.json)。该检查使用命令行和会话文件，不覆盖可见窗口或人工输入。

---

## 本次发布例外 V076-EX-01

2026-12-16，维护者明确授权：`授权 v0.7.6 单次发布例外；原因是尽快结束本轮发布，范围为尚未完成的实机矩阵和最终包／升级验证，要求在 Release 和验收记录中披露。但需要使用 main 的最新git提交并重新构建生成及提交CI等。。`

- **原因与范围：** 为结束反复延长的本轮发布，例外覆盖下方仍未完成的实机 P0/P1 矩阵，以及只能在正式产物生成后执行的最终 P01/P02/P06/P07。包括独立 Windows NSIS 安装与升级环境、真实 Intel Mac、完整 macOS 独立账户／缩放／输入组合、Linux Wayland 与 RPM/pacman 目标发行版、其余输入法、完整浏览器／微信／Office／真实 DOCX 来源互操作，以及七条上一版本签名升级路径的成功、失败和未保存文档保护分支。各项仍保持原有 NOT_RUN/BLOCKED 状态，不改写为 PASS。
- **硬性门禁：** 工作区测试、四个原生打包作业、两种 macOS Developer ID 签名／公证／安装启动、AppImage 无 GPU 启动、七份更新签名、GitHub 发布及 OSS 镜像仍须全部通过。已修复的 P0 不得由本例外替代复验；正式包若发现新的数据损坏、崩溃或错误目标问题，仍须修复后重发。
- **当前候选：** 最新代码提交 `55ddd17c09b0da0ef9fe1bc7c3c907362c1eca04` 的 [签名候选工作流](https://github.com/willmove/markion/actions/runs/49756207542) 已通过四个原生打包、两种 macOS 公证安装启动及 AppImage 无 GPU 启动。该提交同时修复了 Windows CRLF 检出下的 XIM 源码断言。本地 `cargo check --workspace`、`cargo test --workspace`、MarkNice 29 个固定文件、144 篇示例、62 组素材和 diff 检查通过，11 个工作区包均为 `0.7.6`。最终发布提交在本候选之后仅修改验收记录和发布说明，应用代码及打包资源不变；标签工作流会在最终提交上重新执行全部门禁并生成正式包。
- **披露：** [双语 Release 说明](../release-notes/release-notes-v0.7.6.md) 链接本记录并明确列出例外。最终公开包、签名、更新清单和镜像结果仍按发布流程登记；未完成的实机及升级验证不得由绿色 CI 代填。

## 正式发布结果 · 2026-12-16

- 最终附注标签 `v0.7.6` 指向 `ac27f07920f09821d30c12eb72ed310844753d44`；[main 打包工作流](https://github.com/willmove/markion/actions/runs/49760481649)成功，[标签工作流](https://github.com/willmove/markion/actions/runs/49760481687)的 11 个作业全部成功，包括标签质量门禁、四个原生构建、两种 macOS 公证安装启动、AppImage 无 GPU 启动、七份更新签名、GitHub 发布和 OSS 镜像。
- [GitHub Release](https://github.com/willmove/markion/releases/tag/v0.7.6) 为正式稳定版，标题为 `Markion v0.7.6`，采用双语说明并链接完整对比。18 个附件包含全部 10 个包、7 份 `.sig` 和 `update.json`；OSS `markion-releases/latest/` 的 21 个对象均返回 HTTP 200，10 个包的大小及 SHA-256 与 GitHub 一致，两套清单的版本、四个 `platforms`、三个 `system_packages`、各自下载 URL 和七份签名内容均已核对。[公开资产与镜像验证](release-v0.7.6/public-verification.json)
- **V076-EX-01 中列出的剩余实机矩阵、最终 P01/P02/P06/P07 和七条旧版升级路径仍保持待验，不因上述自动检查或公开发布而改写为通过。** 本段只确认构建、签名、公开资产和镜像闭环。

## 最新进展 · 2026-12-16

**macOS arm64 的 MAC-076-05 至 10 已在 M4 本地修复构建通过专项复验。** [六项复验报告](release-v0.7.6/macos-arm64-05-10.md) · [证据与摘要](release-v0.7.6/macos-arm64-05-10.json) · [OpenSpec 归档](../../openspec/changes/archive/2026-12-16-fix-macos-preflight-regressions/tasks.md)

- 重新核算 030af93 的 462 行记录和 62 组覆盖，原统计相符。18 条失败归并为四项 P0 和两项 P1。MAC-076-06 已由共享的围栏修复解决，本次修复另外五项。保留旧包的原始失败和未测记录。
- Word 粗体和表格、CRLF 行尾输入、未闭合围栏文档均已复测。Word 导入面板接收普通和纯文本粘贴，静默自动保存及取消后原件未变。跨文档查找计数一致。Safari 下载的 HTML 和打印生成的两页 PDF 均保留脚注并排除开头的 YAML。
- 工作区测试 2,591 通过、0 失败、5 默认忽略。按 CI 固定的 OpenSpec 1.13.0 严格校验通过 130 项。全局 1.14.1 的严格检查与未修改基线有相同的 78 项失败，见专项报告。
- **尚未放行。** 030af93 的签名 DMG 不含这些修复。下一轮应以包含修复的新签名候选复核安装与交互，补齐独立账户、Intel 实机和覆盖表中的缺口。P06/P07 仍待正式产物。

**Linux LNX-076-07 已完成跨工具包归因并解除 P0 阻断，同时修复排查发现的 X11 XIM 焦点与 IC 生命周期缺陷。** [8af60ff 的 UOS X11 复验](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)已通过 LNX-076-02、03 和 04。本机 UOS 25 X11 实机对照确认，在 Fcitx5 默认 `ShareInputState=All`、`resetStateWhenFocusIn=No` 与搜狗 10.0.10.0 下，原生 GTK3（`fcitx5-frontend-gtk3`，含 `focus-out` 显式调用 `reset_im_context()`）、UOS 原生 Qt6（`deepin-terminal` / `fcitx5-frontend-qt6`）及 `xterm` 在 `windowactivate`、鼠标点击和 `Alt+Tab` 切窗后均保持 `ni'ha` 候选窗可见并在按 `Enter` 时上屏 `niha`，属于系统／输入法正常语义而非 Markion 错写缺陷。同时，排查通过 `fcitx5 DebugInfo` 发现 vendored GPUI X11 端存在每次 `FocusIn` 重复 `create_ic` 泄露 IC、未发 `set_focus`/`unset_focus` 的真实缺陷；该缺陷已按 [OpenSpec 归档](../../openspec/changes/archive/2026-12-16-fix-x11-xim-focus-lifecycle/tasks.md) 修复并在本机 UOS 25 X11 本地构建通过实机复验（每进程严格复用 1 个 IC 无泄露、切窗即时同步 `focus:0`/`focus:1`、候选窗立即跟随到目标窗口光标，E05 Visual/Source 组合提交与撤销通过）。本项尚未生成新签名／分发包，待下一轮统一候选包复核。

## 签名候选 030af93 · 原始结果

**该候选未通过。** 2026-12-16，030af93 的 Linux DEB 和 AppImage 打开套件原始 `04-rendering.md` 均发生主线程越界崩溃，最小复现仅 11 字节（LNX-076-01，P0）。[6ec632d 修复构建的 Linux X11 专项复验](release-v0.7.6/6ec632d/linux-uos-x11-lnx-076-01.md)已通过该项。其他平台和完整实机矩阵仍待完成。未批准任何例外。

2026-12-16，Asia/Shanghai。**WIN-076-04、WIN-076-05 已在 Windows 便携版通过专项复验。该签名包在 macOS arm64 有四项 P0 和两项 P1，后续本地复验见上方。** 本轮使用 [030af93](https://github.com/willmove/markion/commit/030af9347875642bb7309cebac84371dca87a8d9) 的 [签名候选构建](https://github.com/willmove/markion/actions/runs/49703764859)。[质量 CI](https://github.com/willmove/markion/actions/runs/49703753753)、四个打包作业、两种 Mac 安装启动检查及 AppImage 无 GPU 启动检查均成功。没有打标签、发布 Release、生成正式更新元数据或上传 OSS。无获批例外。

[Windows 实机报告](release-v0.7.6/030af93/windows.md) · [逐项复验](release-v0.7.6/030af93/results.csv) · [62 组进度](release-v0.7.6/030af93/coverage.csv) · [Windows 证据](release-v0.7.6/030af93/evidence.json) · [10 个包及验证归档的 SHA-256](release-v0.7.6/030af93/candidate-packages.json)

### macOS arm64 · 030af93 签名包实机结论

[Apple M4 实机报告](release-v0.7.6/030af93/macos-arm64.md) · [逐项结果](release-v0.7.6/030af93/macos-arm64-results.csv) · [62 组范围及缺口](release-v0.7.6/030af93/macos-arm64-coverage.csv) · [安装、进程、字节比较及崩溃证据](release-v0.7.6/030af93/macos-arm64-evidence.json)

- 2026-12-16，macOS 27.2.1，运行 49703764859 的签名 arm64 DMG。Safari 下载、Finder 复制、隔离 LaunchServices 首启、Gatekeeper、签名、公证、装订及实际程序哈希通过。Finder 直接双击首启仍待独立账户复核。
- WIN-076-04 的 18 个双击替换组合及撤销均匹配。WIN-076-05 的同目录索引、未保存编辑和两个缺失目标首次点击均符合预期。MAC-076-01 至 04 的冲突重做、阅读位置、Word 标题和脚注顺序在指定路径通过。
- 294 条通过、18 条失败、33 条受阻、117 条未执行，含最终标签 P06/P07。62 组中 6 组有失败、54 组部分覆盖、2 组未执行。失败按复现路径计数，归为六项新缺陷。
- **P0 阻断**涉及 Word 富文本丢粗体（MAC-076-05）、打开引用定义与未闭合围栏文档崩溃（MAC-076-06）、Word 导入面板粘贴误写后台正文并可自动保存（MAC-076-07）、行尾输入拆开 CRLF（MAC-076-09）。**P1** 涉及 MarkNice 的 HTML/PDF 脚注和元数据（MAC-076-08）、切换文档后查找状态栏仍显示旧计数（MAC-076-10）。
- [本地修复复测](release-v0.7.6/macos-arm64-05-10.md)已完成。仍需补全新候选实机矩阵、真实 Intel Mac、独立安装升级、真实缩放、输入设备及互操作环境。未批准任何例外，最终标签产物相关 P06/P07 保持待执行。

### 原签名包下载与打标签前的实机要求

复现旧问题可使用运行 **49703764859** 的产物。该运行只提供修复前的基线。后续验收文档提交自动触发的分支打包不包含这次 Mac 签名演练。以下均为同一运行的 GitHub Actions 临时归档，需登录 GitHub，预计北京时间 2026-12-30 10:48 起陆续过期。解压外层 ZIP 后选择对应平台的安装文件。两种 Mac 的 DMG 已通过 Developer ID 签名、公证、装订和分发检查，安装启动作业记录的 DMG 哈希与下载文件一致。更新用的应用归档也已核对版本和架构。

| 下载与环境 | 本轮证据 | 仍待完成 |
| --- | --- | --- |
| [Windows x64 ZIP 与 NSIS](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16956853288) | Windows 47 条通过、6 条受阻、0 条确认失败，其中包含两包解包比较。旧版 7 条失败均已逐条复验。NSIS 内程序和 231 个资源与 ZIP 一致 | NSIS 需独立账户或可还原 VM，完成安装、升级保留、卸载、离线样例。按进度表补 ZIP 其余适用项，包括实体鼠标和输入法 |
| [macOS Apple Silicon](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16955923572) | macOS 26.7.3 运行器从 DMG 复制应用后出现可见窗口。[本轮 M4 实机](release-v0.7.6/030af93/macos-arm64.md)已核包并发现阻断问题。保留[早期本地修订](release-v0.7.6/macos-arm64-retest.md) | 用包含[本地修复](release-v0.7.6/macos-arm64-05-10.md)的新签名包按覆盖表补齐。独立环境复核 Finder 双击首启、默认关联、覆盖安装和卸载、离线样例，另补 Retina、实体输入及互操作 |
| [macOS Intel](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16955499969) | macOS 15.8.3 Intel 运行器完成同样的安装和窗口检查 | 真实 Intel Mac 独立验收，分别记录两个架构的设备、安装、交互和结果 |
| [Linux x86_64](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16957241959) | 四包哈希及 231 项资源已核对。UOS X11 实测独立根 DEB 与挂载 AppImage，均复现 P0。CI 的 Arch 安装和 AppImage 无 GPU 启动另计 | 修复构建复验见下文。仍需补宿主安装、其他发行版、Wayland 与交互矩阵 |
| 跨平台与互操作 | 测试套件和历史证据可供复现。当前候选仍需各平台至少一轮完整适用 P0/P1 | 逐包完成 P01/P02。补 [MarkNice 浏览器矩阵](../marknice-workspace-release-evidence.md)、微信、Word 和 Writer、实际 PDF、[DOCX 来源](../docx-import-compatibility.md)、Git、AI、主题缩放与性能等。旧构建和 CI 不代填人工结果 |

### Linux 实机进展 · UOS 25 / X11

[Linux 报告与最小复现](release-v0.7.6/030af93/linux-uos-x11.md) · [逐变体结果](release-v0.7.6/030af93/linux-uos-x11-results.csv) · [62 组缺口](release-v0.7.6/030af93/linux-uos-x11-coverage.csv) · [进程、比较和证据](release-v0.7.6/030af93/linux-uos-x11-evidence.json)

374 条记录中 **167 通过、13 失败、32 受阻、162 未执行**。失败含 4 个问题的不同尝试。62 组中 21 组部分覆盖、4 组有失败、4 组受阻且无通过、33 组未执行。未按整组放行。以下结论仅适用于 030af93。

| 范围 | 当前证据 | 未完成或失败 |
| --- | --- | --- |
| X11 / Wayland | 玲珑 Deepin 25 运行时连接宿主 UOS 25 的真实 DDE、KWin X11 桌面，125% 缩放。已测首个可操作窗口、标题栏与中英混排 | X11 边角拖动、最大化、全屏及多档缩放未完成。无真实 Wayland 会话，compositor、首帧、输入和剪贴板受阻 |
| DEB / AppImage | 独立 dpkg 根安装、运行、卸载及保留文档配置，AppImage 真实 FUSE 只读挂载，分别离线启动、重启及验证样例 | 两包均触发 LNX-076-01。宿主已有 0.7.4，未覆盖。系统级注册、旧版升级和 AppImage 草稿首存选址仍待验 |
| RPM / pacman | 仅核对版本、程序和资源摘要 | Fedora/RHEL、Arch 和 Omarchy 安装运行均受阻 |
| Vulkan | 两包选择 AMD RADV GFX1150。AppImage 进程内人为指定无效 ICD 后自动重启一次，加载包内 lavapipe 并可操作 | 未覆盖物理无 GPU、无系统加载器的完整桌面 |
| E02 / P02 | 两包共 36 个双击组合逐字节保存及一次撤销均通过。模板链接的相对路径、同名文件、未保存索引和内置草稿正确 | LNX-076-04 无延时 XTEST 单击有漏响应。缺失目标在有按压间隔的 7 次首击中均显示错误，需实体鼠标核对 |
| 保存、恢复与导出 | 冲突四项、两种取消后延时重做、异常退出恢复、阅读位置 10 轮及 DOCX 结构通过所测分支 | LNX-076-02 两种 DOCX 在 LibreOfficeDev 渲染时重复脚注错号，需交互式 Word/Writer 对照 |
| 输入与其余范围 | Fcitx5 搜狗中文两模式真实组合、提交、取消、撤销可用。WebKitGTK 富文本、表格和图片粘贴已测 | LNX-076-03 候选窗远离光标，归因待查。IBus、韩文与部分剪贴板路径受阻。发现 P0 后停止常规验收，Git、AI、性能及其余分支未完成 |

### LNX-076-01 修复复验 · 2026-12-16

[OpenSpec 变更与本机证据](../../openspec/changes/archive/2026-12-16-fix-visual-unclosed-fence-definition-overflow/tasks.md)记录了修复前后的对照。Visual Edit 现在把跨入临时定义的文本事件限制在实际源码内。UOS X11 本地构建直接打开及从文件树打开 11 字节样本和原始 `04-rendering.md` 均通过。末尾代码编辑、保存、一次撤销后全文字节比对、跨标签保留未保存编辑和中断恢复均通过。工作区 2,584 项通过，另跑 5 项默认忽略测试也全部通过。

[6ec632d 实机报告](release-v0.7.6/6ec632d/linux-uos-x11-lnx-076-01.md) · [逐项结果](release-v0.7.6/6ec632d/linux-uos-x11-lnx-076-01-results.csv) · [包与进程证据](release-v0.7.6/6ec632d/linux-uos-x11-lnx-076-01-evidence.json)

已核对[分支构建的 Linux 归档](https://github.com/willmove/markion/actions/runs/49716267952/artifacts/16961872830)和各进程身份。独立根 DEB 与 FUSE AppImage 的 28 项 P0 检查通过，包括旧包崩溃后由新包恢复会话、AppImage 软件 Vulkan 回退。另有 8 项 P1 显示检查失败，涉及引用列表前缀重复（LNX-076-05）和脚注内代码正文重复（LNX-076-06）。保留 030af93 的原始结论。此次专项未替换签名候选，未执行 P06/P07。

### LNX-076-05 和 LNX-076-06 · 2026-12-16

**两项 P1 在 5999b50 的 UOS 25 X11 新包上通过复验。** [专项报告](release-v0.7.6/5999b50/linux-uos-x11-lnx-076-05-06.md) · [逐项结果](release-v0.7.6/5999b50/linux-uos-x11-lnx-076-05-06-results.csv) · [包与进程证据](release-v0.7.6/5999b50/linux-uos-x11-lnx-076-05-06-evidence.json) · [OpenSpec 归档](../../openspec/changes/archive/2026-12-16-fix-nested-fence-ownership/tasks.md)

[运行 49725692624 的 Linux 归档](https://github.com/willmove/markion/actions/runs/49725692624/artifacts/16966228931)经 SHA-256 校验。独立根 DEB 12 条、FUSE AppImage 14 条，合计 **26 条通过，失败、受阻、未执行各 0 条**，118 次全文比较全部匹配。引用列表前缀和脚注内的代码均只显示一次。两包通过系统 Vulkan 检查，AppImage 另通过包内软件 Vulkan 复验。11 字节最小样本和原始 `04-rendering.md` 的 P0 回归、恢复及离线样例也通过。

本次仅覆盖上述专项。保留 6ec632d 的失败现场与 030af93 的 62 组统计。LNX-076-02 至 04、真实 Wayland、RPM 与 pacman 的目标发行版安装、其余输入法和跨平台缺口仍待处理。正式发布继续暂停，最终标签产物 P06/P07 保持待执行。

### LNX-076-02、03 和 04 · 2026-12-16

[专项报告](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md) · [逐项结果](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04-results.csv) · [证据和哈希](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04-evidence.json) · [OpenSpec 归档](../../openspec/changes/archive/2026-12-16-fix-linux-word-ime-and-preview-links/tasks.md)

已核对 [8af60ff 分支构建的 Linux 包](https://github.com/willmove/markion/actions/runs/49732187785/artifacts/16969238454)。三项指定修复的 44 条复验均通过。含额外对照共 54 条，**通过 52、失败 2、受阻 0、未执行 0**。私有根 DEB 25 通过、1 失败，FUSE AppImage 27 通过、1 失败。数字只覆盖本轮专项，保留 030af93 的原始 62 组统计。

- 两包的普通及封面 DOCX 经 Writer 渲染均显示乙 1、乙 1、甲 2，脚注 XML 与可见编号一致。X11 下 Fcitx5 搜狗中文候选窗距插入点 1–2 像素。两包系统 Vulkan、AppImage 包内软件 Vulkan 均已实测。阅读模式首次无延时单击能打开索引，目标缺失时立即报错，未保存索引得到保留。
- 原 8af60ff 记录中两项失败均为 LNX-076-07（A 的搜狗拼音尚未提交，激活独立进程 B 并按 Enter 后 B 写入 `niha`；B 先按 Esc 的对照均通过）。经后续原生 GTK3 / Qt6 实机对照已定性为 Fcitx5 + 搜狗跨窗口共享状态的系统正常行为，取消 P0 阻断；排查顺带发现的 GPUI X11 XIM IC 泄露与焦点未同步缺陷已在 [fix-x11-xim-focus-lifecycle](../../openspec/changes/archive/2026-12-16-fix-x11-xim-focus-lifecycle/tasks.md) 修复并完成本地实机复验（详见上方最新进展及专项报告补充）。
- 真实 Wayland、IBus、韩文、RPM 与 pacman 的原生安装、Microsoft Word 交互刷新及其他平台缺口仍待验。此次未打标签或发布，最终产物 P06/P07 保持待执行。

### Windows 复验结论

- **WIN-076-04** 已在 Visual 的 CRLF、LF、同段和无末尾换行四种情况，以及 Source LF 完成整词替换。五次保存及五次撤销后全文都匹配。系统输入法接管了逐键测试，候选确认后一次撤销已验证。独立按键分组仍待测。
- **WIN-076-05** 两份样例副本均打开同目录的中文 README，已有未保存编辑和内置英文草稿各自保留。缺失目标时前两次点击未确认响应，随后两次均显示打开失败，其中一次为新进程在首次位置重试。需复核实体鼠标点击一致性。
- 62 组中本轮 Windows 部分覆盖 9 组，另 53 组未测。保留[上轮失败及原始证据](release-v0.7.6/378644a/windows.md)。[修复和回归测试](../../openspec/changes/archive/2026-12-16-fix-word-selection-and-relative-links/tasks.md)已归档。工作区 2,574 项通过，6 项默认忽略中另跑 5 项通过，缺 XeLaTeX 的 PDF 测试待补。

### 030af93 历史验收提示词（仅复现旧包）

> 在本机使用 willmove/markion 的 v0.7.6 候选构建 49703764859，提交 030af9347875642bb7309cebac84371dca87a8d9。按 docs/testing/README.md 和对应平台要求在隔离环境验收。先核对包的文件名、SHA-256、系统与架构。重点复验 E02 双击选词、P02 样例副本链接和已有编辑保护，再补其余适用 P0/P1。macOS 按实际架构验证浏览器下载、Finder 首启和签名公证。Linux 分别记录 X11/Wayland 及实际可测的安装格式。将报告写到 docs/verification/release-v0.7.6/030af93/ 下独立的平台文件，说明阻塞与未测项。暂不打标签或发布。

### 仅在正式包生成后执行

最终 P01/P02/P06/P07 均为 **NOT_RUN**。按[平台要求](../testing/cases/platform-release.md)逐包核对候选与正式版的程序、资源和安装表现。用 v0.7.5 在隔离环境实测七条签名升级路径及数据保护。依照[发布流程](../release-process.md)核对 10 个公开包、7 份升级签名、GitHub 和 OSS 各自的更新清单、下载哈希、双语说明及验收记录。

## 历史候选 378644a

2026-12-16，Asia/Shanghai。**暂不具备正式发布条件。** 本轮 Windows 便携版复验通过了 macOS 报告中的四项修复路径，另发现两项 P1。Windows 系统输入下，双击选词后替换会残留单词后缀（WIN-076-04，实体鼠标待复核）。复制整套样例后点击「模板目录」打开了无关的 README.md（WIN-076-05，两份副本均复现）。本版没有获批例外，未打标签或正式发布。

[Windows 实机报告](release-v0.7.6/378644a/windows.md) · [62 组进度及缺口](release-v0.7.6/378644a/coverage.csv) · [逐次尝试](release-v0.7.6/378644a/results.csv) · [构建、文件比较与证据](release-v0.7.6/378644a/evidence.json) · [验收要求](../testing/README.md) · [发布流程](../release-process.md)

本地 HEAD、origin/main 与远端 [main](https://github.com/willmove/markion/commit/378644a38e5f63ba485aeb1bb0d1d49f97ed1a82) 一致。[质量 CI](https://github.com/willmove/markion/actions/runs/49693071058) 和 [push 打包](https://github.com/willmove/markion/actions/runs/49693070947) 成功，四个原生构建及 AppImage 无 GPU 启动检查通过。下表链接均为此次运行的临时归档，需登录 GitHub，预计北京时间 12 月 30 日 09:41 起陆续过期。仅在 Windows 下载并核对了本轮对应的归档。

### 打标签前

| 实机要求 | 已有证据 | 未完成项 |
| --- | --- | --- |
| [Windows x64 ZIP](https://github.com/willmove/markion/actions/runs/49693070947/artifacts/16952309320) | 378644a 原生窗口。冲突后延时重做、长文阅读位置、Word 标题与脚注通过。另测恢复、系统拼音、Excel、表格编辑、重启、内置样例库和更新设置 | 复核 E02 双击选词和 P02 副本相对链接，解决后复测。按进度表补其余适用 P0/P1，包括保存与恢复分支、Git、AI、缩放、主题、输入及性能 |
| Windows x64 NSIS（同一归档） | 安装器解包后主程序和 231 个资源与 ZIP 一致 | 缺独立测试账户或可还原 VM。补安装、升级保留、卸载、离线样例及更新保护。两种包的 P01/P02 分别记录 |
| [macOS Apple Silicon](https://github.com/willmove/markion/actions/runs/49693070947/artifacts/16953185598) | [Apple M4 实机记录](release-v0.7.6/macos-arm64-retest.md)覆盖 5088339 加本次修复。本地临时签名 DMG 上 MAC-076-01 至 04 通过 | 补当前分发包的身份、安装、Finder 首启、输入法、剪贴板和其余适用用例。本地包未公证 |
| [macOS Intel](https://github.com/willmove/markion/actions/runs/49693070947/artifacts/16952672330) | 本轮有 x64 构建，未见 Intel 实机记录 | 在 Intel Mac 上独立安装和交互验收。两个架构的正式签名、公证及安装启动检查都待正式构建 |
| [Linux x86_64](https://github.com/willmove/markion/actions/runs/49693070947/artifacts/16952461373) | [前一修订的 Linux 专项记录](../../openspec/changes/archive/2026-12-15-fix-linux-candidate-acceptance/tasks.md)已完成冲突、切标签及 DOCX 复测。本轮有 AppImage Xvfb 启动证据 | 缺 378644a 的 X11、Wayland 桌面记录。分别测 DEB、RPM、Arch/Omarchy pacman、AppImage 的适用安装环境、Vulkan 回退、冲突框、IBus/Fcitx、剪贴板和窗口 |
| 各平台互操作 | Windows 已测内置 DOCX 的 Word 和 Writer，另有包内 MarkNice 自测 | 补 [MarkNice](../marknice-workspace-release-evidence.md) 默认浏览器、微信接收、浏览器版 Word 双查看器和实际打印 PDF，补 [真实 DOCX 来源](../docx-import-compatibility.md)及其余适用变体 |

本轮 Windows 共记录 93 次尝试，79 次通过、7 次失败（两项问题）、7 次受阻（其中 3 次另有补测）。62 个用例组中 17 组部分覆盖、2 组有失败、1 组只有阻塞记录、42 组本轮无尝试。该统计仅反映这次 Windows 复验。每个平台仍须完整执行一轮适用用例，复用同平台功能结果前先确认程序和资源身份。历史结果单独保留。

### 正式包生成后

以下均为 **NOT_RUN**。签名升级和对外下载核验需要最终产物。标签工作流会自动发布，下面的实机检查用于判断能否报告完成。

1. 按 [P01/P02/P07](../testing/cases/platform-release.md) 逐包记录候选与正式版的程序和资源摘要，实装复测保存、真实输入法、表格及受差异影响的功能。两种 Mac 另核验公开 DMG、Developer ID、公证、装订、安装启动作业哈希和浏览器下载后的 Gatekeeper 首启。
2. 按 P06 在隔离环境从 v0.7.5 实测七条签名升级路径，覆盖 Windows NSIS、两种架构 macOS 应用、Linux AppImage、DEB、RPM、pacman。核对安装确认、未保存保护、签名失败、授权取消、手动回退、重启及数据保留。
3. 核对标签工作流、GitHub Release 与 OSS。检查 10 个包、7 份签名、两渠道各自的 `update.json`、镜像清单与哈希、公开下载、双语说明和实机报告链接。分支构建跳过了标签专属流程。

---

以下是各轮原始记录。历史链接、下载、结论和提示词仅对应各自提交。

## 历史候选 5088339

2026-12-15，Asia/Shanghai。与 v0.7.5 对比，版本提交 42fb78a 已将 11 个工作区包、锁文件和打包配置同步到 0.7.6。此后 ec21493 修复了下方三个缺陷，[5088339](https://github.com/willmove/markion/commit/5088339a9bad3ef3f5a11158874e879232351296) 又修复了阅读位置、冲突中的重做、Linux 提示框和内置 Word 导出。[5088339 修复范围](../../openspec/changes/archive/2026-12-15-fix-linux-candidate-acceptance/tasks.md) · [上轮复验](release-v0.7.6/retest.md)

候选源码与 origin/main 一致，检查开始时工作树干净。[质量 CI](https://github.com/willmove/markion/actions/runs/49504813917) 和 [main 打包](https://github.com/willmove/markion/actions/runs/49504813985) 成功。以下结果仅适用于这次候选，尚未打标签。四个原生打包作业和 AppImage 无 GPU 启动检查通过。该分支运行跳过了 macOS 安装启动、标签质量检查、签名更新、GitHub 发布和 OSS 镜像。

### 5088339 当时的检查

- 本地通过 cargo check、cargo metadata、格式、Clippy 和 cargo test --workspace。保留已有警告。54 组共 2,569 项通过，0 项失败，6 项默认忽略。补跑两项 DOCX、两项联网和 Windows 透明度测试均通过，另测了不透明回退。Pandoc PDF 缺 XeLaTeX。严格校验 130 项 OpenSpec、29 个 MarkNice 固定文件、144 篇示例和 62 组测试素材定义均通过。
- 核对 [Windows 构建归档](https://github.com/willmove/markion/actions/runs/49504813985/artifacts/16863835259) 的 GitHub SHA-256，解包后的 NSIS 与便携版主程序相同，全部 231 个 assets 文件逐字节一致。相对本机源码有 161 个文件仅行尾不同。只运行便携版。用测试服务加载包内 MarkNice 资源，ChatGPT 内置浏览器的 15 主题、格式、导出、外观、Word 及 PDF 自测通过。浏览器未显示引擎版本。
- 外部改写临时文档后，取消保存冲突，撤销到原始内容，等待后台检查，再重做并选「保存副本」。首轮向编辑器多发送一次回车，副本末尾多一个换行。换新配置和文档，直接在独立文件选择器里点击保存，副本为 Baseline7 加换行，外部原件为 EXTERNAL-NEW 加换行，10 和 13 字节分别完全匹配。两次原件都未被覆盖。
- 在可视化表格内依次按 n、i，首个候选为「你」。等待超过四秒后按空格上屏，保存后 39 字节与预期相同。一次撤销再保存，完整恢复 36 字节基线。
- 内置 Word 导出使用修改后的 07-exports.md，特意让脚注定义顺序与首次引用顺序相反。解包检查表明 YAML 标题保留在文档属性中，标题及作者没有进入正文。两条脚注按引用顺序排列，另有一张表、两个公式和两处绘图。Markdown 输入仍为原来的 623 字节。用 Microsoft Word 16.0.20625.20206 实际打开，文档共两页，首屏标题为「导出 QA」，列表、表格、棋盘图、行内公式、分式和 Mermaid 图可见。第二页底部依次显示「First note.」和「导出脚注。」。关闭后 DOCX 摘要未变。
- 窗口回调回放首次用隐藏窗口，等待绘制超时。换成可见窗口后九项观察通过。两次结果均保留，回放单独统计。

[逐项尝试](release-v0.7.6/5088339/results.csv) · [文件比较、包和证据摘要](release-v0.7.6/5088339/evidence.json)。本地原始目录为 `target/tmp/release-v0.7.6/rc3/`，截图和完整比较在 win01、win02 各自的 evidence 下，程序位于 candidate/portable/Markion。两轮分别使用 profile/roaming/Markion 和 profile/local/Markion，已核对设置及日志写入位置。运行环境为 Windows 11 专业版 x64 26300、Intel Arc 140T 32.0.101.9150、3200 × 2000、168 DPI，computer-use 26.1212.32238、PowerShell 7.7.0、Rust 1.100.1、Python 3.14.7、Pandoc 3.11、OpenSpec 1.13.0。

### 5088339 当时的剩余验收

尚无本版验收例外。缺少独立 Windows 安装账户或可还原虚拟机、两种架构的 Mac 和原生 Linux 桌面。未完成各平台安装和旧版签名升级、Finder 与 Gatekeeper 首启、完整输入法和显示组合、微信接收、浏览器与 Office 查看器互操作、真实 DOCX 来源及其余编辑、恢复、Git 和 AI 交互变体。上述结果只覆盖已列出的检查。[完整矩阵](../testing/README.md) 和最终发布检查仍待完成。

## 首轮候选 42fb78a

> **这是首轮记录，以下下载链接及结论仅适用于 42fb78a。** 三个问题在 ec21493 上已通过 Windows 专项复验。另见 [ec21493 候选包、复验记录和当时的测试提示词](release-v0.7.6/retest.md)。

2026-12-15，Asia/Shanghai。**验收未通过，暂停发布。** 在 Windows 原生保存冲突框中选择「保存副本」会重载磁盘版本，两次独立操作都丢失了测试编辑。没有触碰真实笔记。另有两项 MarkNice 导出问题。无本次豁免，未创建标签、GitHub Release、更新签名或 OSS 镜像。

## 候选与下载

[main 提交 42fb78a](https://github.com/willmove/markion/commit/42fb78a8188b99439a360bcdbd0a3201b0bf072f) 在已推送的 a5b5b3a 上只同步了 Cargo.toml、Cargo.lock 的 11 项及 packager.toml。构建时和归档前工作树均干净，暂存、未暂存及未跟踪源码差异均为空。上版为 v0.7.5。归档仅含本轮记录，未混入修复。

[质量 CI](https://github.com/willmove/markion/actions/runs/49476582241) 与 [main 手动演练](https://github.com/willmove/markion/actions/runs/49476588569) 均成功。推送自动触发的同分支打包由这次手动演练取代。四个原生构建和三个启动检查通过，仅标签流程的作业跳过。已下载并比对 GitHub 的 4 份压缩包摘要、包内 10 个文件及两个 DMG 的启动检查哈希。[候选包 SHA-256、文件名、到期时间及作业](release-v0.7.6/candidate-packages.json)

| 平台 | 下载并解压 GitHub Actions ZIP | 已有证据 |
| --- | --- | --- |
| [macOS Apple Silicon](https://github.com/willmove/markion/actions/runs/49476588569/artifacts/16849443408) | 选 aarch64.dmg | Developer ID 签名、公证和装订通过，macOS 26.7.3 启动可见 |
| [macOS Intel](https://github.com/willmove/markion/actions/runs/49476588569/artifacts/16848439846) | 选 x64.dmg | 同样通过，macOS 15.8.3 启动可见 |
| [Linux x86_64](https://github.com/willmove/markion/actions/runs/49476588569/artifacts/16850074008) | DEB、RPM、AppImage、pacman | AppImage 在无 GPU、无宿主 Vulkan 驱动环境启动，Xvfb 退出时有连接关闭日志 |
| [Windows x64](https://github.com/willmove/markion/actions/runs/49476588569/artifacts/16848769444) | 便携 ZIP、NSIS 安装器 | 实际运行便携版，安装器只解包核验 |

请登录 GitHub，建议北京时间 12 月 29 日 14:14 前下载。macOS 的 .app.tar.gz 用于更新。交互验证时用 Finder 从 DMG 复制到隔离测试账户的应用程序目录。Linux 可先给 AppImage 增加执行权限再运行。不要覆盖日用安装，不使用真实笔记。

## 三个已复现问题

### WIN-076-01 · P0 · D04 · 保存副本导致未保存的编辑丢失

1. 创建仅含 Baseline 和一个换行的临时 Markdown。关闭自动保存，打开后在末尾追加 076，保持未保存。
2. 在进程外把磁盘内容改成 EXTERNAL-NEW 和一个换行。回到编辑器按 Ctrl+S。
3. 出现外部变更警告后用两次 Tab 聚焦 Save a Copy。第一次用回车，第二次用独立目录和配置，改用空格激活。
4. 预期弹出另存为并保留 Baseline076。两次实际都直接重载 EXTERNAL-NEW，未生成副本。第二次按 Ctrl+Z 显示 Nothing to undo。两个目录各只有一份 13 字节的外部原件。

[实际按钮编号及磁盘结果](release-v0.7.6/windows-comparisons.json) 中 Reload、Overwrite、Save a Copy 都是 CommandButton_1。[应用注册了三个 Ok](https://github.com/willmove/markion/blob/42fb78a8188b99439a360bcdbd0a3201b0bf072f/src/app/documents.rs#L846-L864)，[Windows 平台代码](https://github.com/willmove/markion/blob/42fb78a8188b99439a360bcdbd0a3201b0bf072f/vendor/gpui/crates/gpui_platform_windows/src/window.rs#L791-L816) 把它们映射到同一 IDOK 并取第一个匹配项，因而走到[重载并清空撤销栈](https://github.com/willmove/markion/blob/42fb78a8188b99439a360bcdbd0a3201b0bf072f/src/app/documents.rs#L919-L945)。覆盖选项同样有风险，未单独激活。没有证据表明是本版新引入。临时规避建议为取消冲突框，先将本地内容复制到独立文件并核对，再处理原文件。

本地截图依次为 win01/evidence/conflict2-dirty.jpg、copy-focused-1.jpg、copy-after.jpg、copy-undo.jpg。首次记录为 conflict-save.jpg 与 conflict-after.jpg。下一候选构建应分别核验重载、覆盖、保存副本和取消，以及另存为取消和恢复快照的完整性。

### WEB-076-02 和 WEB-076-03 · P1 · X05 · MarkNice 浏览器 Word 导出

用同一份合成文档 Report-076.md，开启封面、目录、页码和题注，分别在内置导出及 Edge 工作区生成 DOCX，再用 Word 打开和核对 XML。[输入、提取正文、脚注与输出摘要](release-v0.7.6/docx-comparison.json)

- WEB-076-02。浏览器版的 YAML title 和 author 出现在正文与目录，内置版的目录只列两节。浏览器自动封面正常，custom_title_matched 仅检查内置自定义标题。
- WEB-076-03。浏览器版将 `[^one]` 显示成 `^one`，丢失「导出脚注」文本，没有 word/footnotes.xml。内置版保留真实脚注。涉及这两项时建议优先使用桌面内置 Word 导出并核对内容。

## Windows 真机记录

Codex 用 computer-use 26.1209.41427 发送实际系统输入。Windows 11 Pro x64 build 26300，Intel Arc 140T 驱动 32.0.101.9150，2560×1440，168 DPI。Edge 159.0.4402.55，Word 和 Excel 16.0.20625.20206，Pandoc 3.11。PowerShell 7.7.0、Rust 1.100.1、Python 3.14.7。

原始目录为仓库下 target/tmp/release-v0.7.6/。便携版 portable/Markion/markion.exe 的 SHA-256 为 268d6236cb95b0acd52f176ec810ea1f7c82a5383c5b7585bc8591cddda39fc4。安装器内同名程序哈希相同。[176 项资源](release-v0.7.6/windows-resources.json) 在两份包间完全一致，相对源码 33 项逐字节相同，143 项只有行尾差异。manifest_sha256 对 JSON 键排序后的序列化内容计算，manifest_file_sha256 对文件本身计算。

候选实机测试按运行目录隔离，使用 profile/roaming/Markion 配置、profile/local/Markion/Logs 日志和 Recovery 快照目录，已检查实际写入位置。主运行 win01 的进程为 25684，外部打开的启动进程为 17480、12068、26620。win-recovery 和 win-conflict 分别为 15800、22232。win-crash 仅在已确认文件、进程路径、PID 和快照匹配后中断 2628，重启 21132。上述测试程序均已退出。主运行 fixture-manifest.json 的 SHA-256 为 f2ea48d67f62b383cdc92dce5772fa379cbb495f0dd93dc050ccae3b303723aa。原始记录留在本机，下载目录保留本次生成的「导出 QA.docx」和「导出 QA.html」。

| 交互 | 已观察结果 |
| --- | --- |
| 编辑、撤销、取消关闭 | 117 字节修改与 114 字节原件分别全量匹配 |
| 异常退出 | 启用快照，关闭静默保存。恢复后磁盘仍为 Baseline，手动保存后匹配 Baseline076，快照清零 |
| 输入法与 Excel | 表格里输入 ni 并停顿超过四秒，候选上屏「你」并可一次撤销。Excel A1:B3 分别粘贴为 Markdown 和纯文本，59 与 28 字节完整匹配，一次撤销均回到空文件 |
| 滚动与标签 | 可视和阅读模式均拖到 400 段长文末尾，切回标签恢复位置，原文 18,441 字节未变 |
| 桌面 Word | 取消不产出文件。成功文件共 4 页，检查封面、页眉页脚、表格、图片、Mermaid、两处公式与脚注。在独立副本更新全部域后两节页码为 1 和 2 |
| Edge 往返 | HTML 独立打开可见表格、图片与图表。DOCX 回导只改浏览器内容，原文保持 670 字节。复制图片策略只改了 Markdown 图片路径，图片字节不变，分两次撤销回到原路径和空文件 |

[逐项结果](release-v0.7.6/results.csv) 包含 55 条具体记录，其中 34 PASS、4 FAIL、4 BLOCKED、13 NOT_RUN。4 条失败包括冲突问题的两次尝试。另保留全部 62 个用例组其余分支的待展开行，不计算整体通过率。证据列的 JSON 归档见本目录，其他文件基于原始 win01/evidence/。预编辑探针中单键 n 首次撤销后仍留在文件中，第二次撤销恢复，因输入法状态不明单列为 BLOCKED。

## 自动检查与剩余范围

[本地检查](release-v0.7.6/local-checks.json) 通过 cargo check --workspace、scripts/check-quality.ps1 的格式、Clippy 和 cargo test --workspace。保留编译警告。54 组共 2,564 通过、0 失败、6 忽略。单独补跑两项 DOCX、两项网络和一项原生透明度测试通过，透明度也验证了回退模式。Pandoc PDF 缺 XeLaTeX。OpenSpec 严格校验 130 项、MarkNice 固定资源 29 个、示例 144 篇及测试文档检查通过。[原生窗口回放](release-v0.7.6/windows-callback.json) 与基于源码的 MarkNice 浏览器自测单独记录。

根据[验收规则](../testing/README.md)，P0 失败后暂停普通发布准备。当前缺少专用 Windows 账户或 VM 快照，NSIS 安装、升级及卸载未执行。未完成全部编辑与恢复分支、特定 Microsoft Pinyin、缩放和主题组合、真实微信接收、第二查看器与真实 DOCX 来源语料、Git 和 AI 完整矩阵。macOS 与 Linux 交互验收待执行。最终包 P01/P02 和 P06/P07 升级与线上验证尚未开始。

## 首轮其他系统复测提示词（历史）

> 在本机使用对应架构的 Markion v0.7.6 候选包（willmove/markion 的 GitHub Actions 运行 49476588569，提交 42fb78a），在隔离账户和临时合成文档下验收。先记录系统、架构、包文件名和 SHA-256。macOS 用 Finder 完成首次启动，记录签名提示。Linux 记录发行版、X11 或 Wayland、包格式和输入法。检查中文输入与一次撤销、表格粘贴、滚动和切换标签、内置 Word 导出以及临时文件外部冲突的保存副本。冲突测试只用可丢弃的临时笔记，核对本地副本与外部原件。返回每项实测结果、未测原因及失败复现。不得覆盖日用安装、修改仓库、打标签或发布。
