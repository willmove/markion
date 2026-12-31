# Markion v0.9.0 发布前检查

> **后续结果**　2026-12-31 已完成修订版发布，详见[最终核验、包摘要与本版例外](release-v0.9.0/verification.md)。下文保留首次预检时的状态。

**2026-12-31，UTC+8，发布暂停。** 首轮发现的 V090-R01-01 已修复，Windows 便携版的定位、输入与撤销通过[专项复测](release-v0.9.0/table-retest.md)。Windows 透明度测试退出异常也已修复，详见[窗口生命周期与复测](release-v0.9.0/windows-alpha-retest.md)。以下构建身份、测试统计与失败证据均保留首轮结果。其他平台及外部应用验收尚未齐备。本次未授权例外，未创建标签或 GitHub Release。跨主机测试使用包含版本更新和两项修复的 main 分支候选提交，按下方交接说明核对 SHA 和工作流。

[跨主机任务](release-v0.9.0/handoff.md) · [本机结果](release-v0.9.0/windows.csv) · [哈希与全文比对](release-v0.9.0/evidence.json) · [双语说明草稿](release-v0.9.0/release-notes-draft.md)

## 首轮构建身份

- [v0.8.3 到候选的 13 个提交](https://github.com/willmove/markion/compare/v0.8.3...335002a982e2ca9910f323368319ad6067351b7b)。干净的 main 从 c2900bb6 快进到 335002a982e2ca9910f323368319ad6067351b7b，与 origin/main 一致。预检未找到 v0.9.0 标签或 Release。GitHub Actions 的 15 个签名、公证、OSS 机密名称均已配置，未读取或验证值。
- 本地基于该提交，仅调整 Cargo.toml 两处、packager.toml 一处、Cargo.lock 中 12 个工作区包的版本，均为 0.8.3 → 0.9.0。锁文件由 Cargo 更新，逐行核对无第三方改动。版本补丁 SHA-256 为 `98938efb6d4369e03430e6557b64189ae3f6d932a860297044fcbcbe6f7196d0`。另有本报告及同名目录下的文档与合成证据，未改应用源码。原始日志在本机 `target/tmp/release-qa/v090/335002a9/`，下文相对路径以此为根。
- [分支质量检查](https://github.com/willmove/markion/actions/runs/52884804942)与[原生打包](https://github.com/willmove/markion/actions/runs/52884804970)针对版本更新前的提交。10:34 时 Windows 和 macOS arm64 打包成功，质量检查、Intel Mac 和两种 Linux 构建仍在运行。其余作业以对应工作流实时状态为准。**分支包仍标 0.8.3**，不可从同号的已发布 Release 取包。本轮验收请使用[交接说明](release-v0.9.0/handoff.md)中按新候选提交查询的制品。
- Windows 分支制品 ID 18297221873，下载 ZIP 摘要与 GitHub 的 `14f6c1f889f3ff279227faa7c8dc03f5a4955beadaf54a7837ce66a94d91e25b` 一致。内含 NSIS 24,404,176 字节，便携 ZIP 32,893,172 字节。首次将分支 ZIP 与本地 LF 工作树比较，示例校验报错，见 `ci/windows-zip.log`。逐一比较确认有 143 个示例仅换行不同，另外 3 个相同。使用相同 Git 索引及 `core.autocrlf=true` 导出独立副本后，146 个示例和 MarkNice 全目录逐字节一致，包内 verify-bundle 通过。本机未安装该 NSIS。
- macOS arm64 分支制品 ID 18296643067，GitHub 返回的制品 ZIP 摘要为 `21b09aee350b45dd9b6fc3b57af22e173efabdf4df122ca46aa9632a4be360a3`，待 Mac 主机核验 DMG 与可执行文件。

## 本次改动及兼容性

- [桌面布局和读写切换](../../openspec/changes/redesign-desktop-writing-experience/tasks.md)与[可视化编辑](../../openspec/changes/stabilize-visual-writing-and-frame-latency/tasks.md)带来选区优先的右键操作、紧凑块首菜单、阅读返回和就地编辑。两份实施清单已完成，仍是 active change。可查阅[桌面验收](desktop-ui/README.md)和[长文测量](visual-writing/README.md)的原始条件。历史测量没有计入本次候选通过数。
- Markdown 文稿无需转换。旧配置无论 `stable_visual_inline` 为真或假，均默认隐藏语法标记。需在光标处展开时开启“编辑时显示语法标记”，新配置键为 `show_syntax_markers`。旧值、异常值和读写测试通过。系统升级路径仍需实测。
- [内置 PDF 矢量图](../../openspec/changes/archive/2026-12-30-render-mermaid-in-builtin-pdf/tasks.md)、[Word 原生图形和包体积](../../openspec/changes/archive/2026-12-30-export-editable-mermaid-in-word/tasks.md)、[宽图分页](../../openspec/changes/archive/2026-12-30-fix-word-mermaid-page-layout/tasks.md)。保留兼容图片与失败源码。Windows 便携 ZIP 和 Linux DEB 调整压缩，60,000,000 字节为单个包的警告阈值。

## 首轮 Windows 本地质量检查

Windows 11 Pro 10.0.26300 x64，Rust/Cargo 1.100.1，Python 3.14.7，PowerShell 7.7.0，OpenSpec 1.13.0。

| 检查 | 结果 |
| --- | --- |
| cargo check --workspace、cargo metadata --no-deps --format-version 1 --locked | 通过。12 个成员均为 0.9.0 |
| scripts/check-quality.ps1 | fmt、Clippy、工作区测试、MarkNice 和严格 OpenSpec 校验通过。保留非阻断警告 |
| cargo test --workspace | 57 组测试结果，2,753 通过、0 失败、7 默认忽略。原始输出见 quality.log |
| 默认忽略项单独复测 | Windows 背景透明度、GPUI 截图库、GitHub 最新版本查询、当前提交的公开图标下载 4 项通过，各自目录下留有 retest.log。未纳入 2,753。未发现 Pandoc 或 XeLaTeX，余下 3 个外部导出测试未实测 |
| scripts/test-gpui-check.py、scripts/check-gpui.py --fetch | 4 项测试和 5 个组件的 20 份补丁校验通过 |
| MarkNice、examples、prepare.py check | 29 个清单文件，6,800,543 字节。144 篇示例文档。62 个用例组和 14 个资料页检查通过 |
| openspec validate --all --strict --no-interactive | 141 项通过，0 失败 |
| Git | git diff --check、补丁正反向适用性均通过 |

## 首轮 Windows 候选包与原生观察

`cargo build --release --locked --bin markion` 后用 scripts/build-windows-portable.ps1 打包至 dist 子目录，scripts/verify-packaged-workspace.ps1 对 ZIP 验证 146 个示例和 29 个 MarkNice 清单文件通过。**本地** `markion_0.9.0_x64-portable.zip` 共 32,889,530 字节，SHA-256 为 `57c700e4e73e05f9a68090c02e6058e5674fb04c2459f3359882b3735515fcce`。两次解包的程序与 Release 构建逐字节相同，SHA-256 为 `05f4b7d0e16b4d431bbd08e79622bfbb875a77223679d8f8c98064669e610816`。

通过 prepare.py 分别生成 run-001、run-002（160 个文件），各自启动 portable/Markion/markion.exe，PID 12564、35788。APPDATA 和 LOCALAPPDATA 单独指向 profile/roaming 和 profile/local。检查配置、session 及日志写在相应 Markion 目录内。日志有 JetBrains Mono 不可用警告。英文界面、Paper、紧凑布局、Visual、默认隐藏标记。通过 Windows Computer Use 定向操作候选窗口，窗口截图约 1182 × 791。未记录系统缩放档位。两进程均已正常退出。两份工作副本及基线在退出后均通过 verify --working。

**V090-R01-01 · R01 / P1 · FAIL**。对应[表格精确命中要求](../../openspec/specs/tables-outline/spec.md#requirement-empty-visual-edit-table-cells-remain-clickable-and-paint-a-caret)。下列结果来自合成文稿 `03-tables.md`，同一单元格内的插入点和绘制位置异常，未观察到跨单元格写入。尚未对照 v0.8.3 判断引入版本。

1. 在第一张表的末行、右对齐的“最后一格”里，单击“后”和“一”之间（本机窗口坐标 946,420）。[光标出现在文字左侧空白处](release-v0.9.0/table-middle-caret.jpg)。输入半角 8，Ctrl+S。独立预期为“最后8一格”，[实际为“最后一格8”](release-v0.9.0/table-middle-8.jpg)。两次独立启动结果一致，文件同为 614 字节，首个差异偏移 278。均按一次 Ctrl+Z 再保存，恢复完整 613 字节基线。
2. 第二轮撤销后，按两次 Left 再输入 8 并保存，得到预期的“最后8一格”，全文相同，但[光标仍与文字分离](release-v0.9.0/keyboard-caret.jpg)。撤销再保存恢复基线。
3. 另测右侧文字边缘（975,421），期望末尾追加 7，实际为“7最后一格”。左对齐对照（219,420），期望“最后8一行”，实际为“最8后一行”。均保留失败结果与撤销全文比较。复测时按各机字体选点，区分文字与内边距。
4. 后续处理见[修复变更](../../openspec/changes/fix-visual-table-caret-alignment/proposal.md)和[复测证据](release-v0.9.0/table-retest.md)。首轮结果只适用于首轮包。

正文对照使用 `01-editing.md`。在 world 的 w 后输入 5，用 Alt+F4 触发未保存提示，Cancel 后磁盘仍与原件一致。保存后和预期 311 字节全文相同，一次撤销保存恢复 310 字节。进入 Read 后按 6 未改源，返回 Visual 时光标恢复到 w 与 o 之间。另用 scripts/Invoke-FluentEditingSmoke.ps1 验证 100/300/600/1024 KiB 的原生窗口回调回放通过。回放与系统输入分别记账。

[windows.csv](release-v0.9.0/windows.csv) 只统计本机实际观察的 21 行，16 PASS、5 FAIL（同一问题的变体与复测），不代表覆盖全量矩阵。原始逐项路径见两个 run 的 evidence 目录。任何未列为已测的变体仍为 NOT_RUN 或因缺环境 BLOCKED。

## 导出专项与未完成项

使用本次 0.9.0 本地库的 MarkdownDocument::export_to_with，从[合成样例](release-v0.9.0/mermaid-qa.md)生成内置 PDF 及打开、关闭宽图旋转的两份 DOCX，见 run-001/evidence/wide。逐页查看 PDF，3 页分别含 50、29、15 组绘制路径，无位图，中文、无效图源码及结束标记可见。两份 DOCX 的 XML 均有 6 个 Word 画布（含引用内的额外流程图）。启用旋转时只有一节横向，后文恢复纵向，禁用时全部纵向。最初的狭长图未达到自动旋转条件，保留在父目录。此为 CLI 预检，未做桌面 Word 图形修改与保存重开。

- **打标签前**仍需在其余平台复测表格问题，并在新候选上补齐 [P0/P1 原生矩阵](../testing/README.md)。包括 Windows NSIS、真实输入法、其他交互分支、两类 Mac、Linux 两种架构及 X11/Wayland 各包、[浏览器/微信/Office](../marknice-workspace-release-evidence.md)和[真实 DOCX 来源](../docx-import-compatibility.md)。仅完成上述子集，没有沿用 v0.8.3 的例外。
- **正式包生成后**再核验 P01/P02、P06/P07、两款 Mac 签名公证与 Gatekeeper 首启、从 v0.8.3 出发的 10 条升级路径、13 个包、10 份签名、update.json、GitHub 与 OSS。最终说明应更新验证范围和签名状态，草稿刻意未放入工作流自动读取的发布路径。README 暂保留已发布的下载链接。
