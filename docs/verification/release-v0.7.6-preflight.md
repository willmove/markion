# Markion v0.7.6 Windows 候选包验收

> **这是首轮记录，以下下载链接及结论仅适用于 42fb78a。** 三个问题在 ec21493 上已通过 Windows 专项复验。请使用[新候选包、复验记录和其他系统测试提示词](release-v0.7.6/retest.md)。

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

## 其他系统复测提示词

> 在本机使用对应架构的 Markion v0.7.6 候选包（willmove/markion 的 GitHub Actions 运行 49476588569，提交 42fb78a），在隔离账户和临时合成文档下验收。先记录系统、架构、包文件名和 SHA-256。macOS 用 Finder 完成首次启动，记录签名提示。Linux 记录发行版、X11 或 Wayland、包格式和输入法。检查中文输入与一次撤销、表格粘贴、滚动和切换标签、内置 Word 导出以及临时文件外部冲突的保存副本。冲突测试只用可丢弃的临时笔记，核对本地副本与外部原件。返回每项实测结果、未测原因及失败复现。不得覆盖日用安装、修改仓库、打标签或发布。
