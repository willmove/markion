# Markion v0.7.6 Windows 候选包复验 · 378644a

2026-12-16，Asia/Shanghai。**macOS 报告中的四项修复在本机 Windows 便携版对应路径通过。发布验收未通过。** 新发现 E02 双击选词不完整和 P02 样例副本链接打开错误文档。NSIS 未安装，当前构建仍有未执行的必需项。无本版例外。

[跨平台进度与发布决策](../../release-v0.7.6-preflight.md) · [本轮 62 组进度](coverage.csv) · [逐次尝试](results.csv) · [文件、截图哈希与检查结果](evidence.json) · [macOS 原始记录](../macos-arm64-retest.md)

## 新发现 WIN-076-04 · P1 · E02

Windows 原生窗口使用系统输入双击后，立即替换只改到单词前缀。共五次，涉及两个独立配置和进程。未用手持实体鼠标复核，未确定事件注入、指针移动或应用选区处理各自的影响。没有证据表明是本版引入。

1. 用[测试素材工具](../../../testing/fixtures/README.md)生成新工作目录，打开 `workspace/line-endings/lf.md`。关闭自动保存。文件第三行是 `hello world second paragraph`。
2. 在 Visual Edit 中双击 `hello` 内部，不主动拖动。观察高亮，直接输入 `HELLO` 并按 Ctrl+S。对比完整文件，再 Ctrl+Z 一次、Ctrl+S，核对最初的字节。另在新配置中按 Ctrl+/ 切到 Source 重复。
3. 依据 [Visual Edit 选词规范](../../../../openspec/specs/markdown-editing/spec.md#requirement-visual-edit-double-click-word-selection) 和 [E02](../../../testing/cases/editing.md#e02-键鼠选择与导航)，替换后应为 `HELLO world second paragraph`。实际只高亮开头部分，保存后保留后缀。下表列出期望和实测文件长度，五次均核对了目标词以外的每一字节。

| 模式及样本 | 双击前 | 实际首词 | 预期 → 实际字节 | 本地证据前缀 |
| --- | --- | --- | ---: | --- |
| Visual CRLF | 光标在标题 | HELLOello | 321 → 325 | multi/evidence/crlf |
| Visual LF | 光标在标题 | HELLOlo | 310 → 312 | multi/evidence/lf |
| Visual LF | 已点击同一段 | HELLOlo | 310 → 312 | multi/evidence/lf2 |
| Visual 无末尾换行 | 先在相同位置单击 | HELLOello | 309 → 313 | multi/evidence/no-eof |
| Source LF | 新配置，光标在标题 | HELLOllo | 310 → 313 | sync/evidence/source |

前缀加 `-select.jpg`、`-save.raw`、`-undo.raw` 可查看选区、落盘和撤销结果，比较值见 evidence.json 中 runs.multi、runs.sync。五次均可用一次撤销恢复原文，保存后逐字节匹配。**可暂用键盘选词**，在本例行首按 Home、Ctrl+Shift+Right 后输入，Visual 三种行尾和 Source LF 均只替换了目标词，撤销均匹配基线。多次 Visual 对照在同一进程逐次恢复基线，未对每次输入都重建配置。

同一提交的 GPUI 用例 `visual_edit_double_click_selects_the_word_under_the_pointer` 和 `visual_edit_double_click_word_selection_changes_only_selection_state` 通过。建议用实体鼠标在两个模式复查按下、释放及轻微移动后的选区，核对输入替换全文，再决定修复范围。本次只记录失败，未修改应用。

## 新发现 WIN-076-05 · P1 · P02

[样例规范](../../../../openspec/specs/bundled-examples/spec.md#scenario-offline-practice-after-copying)要求复制完整目录后，相对链接和图片从副本解析。本机两次打开错误的同名文档，未修改该外部文档。按 P02 记录为链接互操作失败。测试时未断开全机网络。

1. 将便携版 `assets/examples` 的 146 个文件全部复制到可写目录。用 Markion 打开副本中的 `10-daily-note.md`，按 Ctrl+R，在首段点击「模板目录」。
2. 该链接是 `[模板目录](README.md)`，目标首标题应为「Markion 样例与模板」。在带中文及空格的目录中编辑、保存、重开后测试一次。换全新配置、未改动的完整副本，从文件夹树中打开原始模板再测一次。
3. 两次都启动了 Typora 1.14.18，窗口标题为 README.md，正文标题是 Node.js。仅核对接收程序和可见内容，未确认它打开的绝对路径。完整副本的 146 个文件仍与包内一致。另一份只有主动编辑的模板不同，安装资源保持原样。

**可从文件树直接打开同目录 README.md**，已验证显示正确标题。图片指南的相对 PNG 也正常显示。从 Help → Examples and Templates 进入内置英文 Daily note 草稿，点击 Template index 可在 Markion 新标签中打开正确的英文索引。复测要分别覆盖内置草稿和已落盘副本。

[内置示例跳转逻辑](https://github.com/willmove/markion/blob/378644a38e5f63ba485aeb1bb0d1d49f97ed1a82/src/app/examples_gallery.rs#L179-L202)只处理尚无保存路径的样例草稿。[普通链接分支](https://github.com/willmove/markion/blob/378644a38e5f63ba485aeb1bb0d1d49f97ed1a82/src/app/editing.rs#L7873-L7888)会向系统传递原始链接。需进一步核对相对路径解析，本次未改代码。证据见 runs.cancel.copied_examples 和 runs.ai.copied_examples，原始观察为两组的 evidence/link-observation.txt。ai 是此次副本测试的独立目录名，不代表进行了 AI 验收。

## 对应 macOS 修复的实机复验

| 问题 | Windows 输入、预期及结果 |
| --- | --- |
| MAC-076-01 · D03/D04 | 手动组用夹具配置关闭自动保存（`auto_save.enabled = false`），给 Baseline 追加 076，从外部改写原件。Ctrl+S 后分别取消冲突警告、选择 Save a Copy 再取消选址。另开一组同时启用 enabled 和 silent_save，由静默自动保存发现冲突。三组分别撤销到已保存文本，等待 5.43、5.43、5.42 秒，再重做和保存副本。三份外部原件均为 `EXTERNAL-NEW\n`（13 字节），三份副本均为 `Baseline076\n`（12 字节）。自动保存组先保留本地快照，冲突日志可见，保存后快照清零。 |
| MAC-076-02 · E01 | 500 段阅读长文先后拖至 0197、0338。分别切换到另外两份文件，用 Ctrl+Tab、点击标签返回，首段编号和屏幕位置保持。阅读模式尝试输入后保存，全文 30,513 字节和另两份文件均未变。 |
| MAC-076-03 · X01 | 内置 Standard，无独立封面，开启两级目录。取消导出未生成文件，重新导出后原 Markdown 643 字节未变。YAML 标题 Export QA 中文 保留在属性中，正文首标题为「导出 QA」。Word 打开副本共三页，更新整个目录后仅有导出 QA、列表与结构、公式与图表，均指向正文第 1 页。 |
| MAC-076-04 · X01 | 脚注定义与首次引用逆序。XML 中按 1、2 引用，脚注关系、内容类型和定义完整。Word 末页依次显示「First note.」「导出脚注。」。另用 Writer 只读打开，确认两条脚注、公式、棋盘图和流程图。包内有 1 张表、2 处绘图和 2 处公式，DOCX 原件和查看副本的摘要保持一致。 |

实机等待覆盖了多轮后台检查，无法指定旧检查到达的精确顺序。`late_unchanged_check_cannot_clear_a_save_conflict` 单独以 GPUI_TEST 控制该时序并通过。没有把 Linux 专属提示框行为计入 Windows。

## 其他实机证据

- **保存和恢复**。原生警告中 Reload、Overwrite、Save a Copy、Cancel 的按钮 ID 分别为 1、−2、−3、2。各取独立样本验证重载、明确覆盖、原件移走后另存、仅改时间以及关闭脏标签后取消。核对快照后只中断测试 PID 12524，进程退出期间改写原件。重启 24720 后提示源文件变化，恢复为未保存状态，外部 13 字节未变，另存 25 字节 `BaselineUNSAVED-RECOVERY\n` 后旧快照清零。
- **输入与剪贴板**。可视化表格内用系统拼音逐键输入 nihao，停顿 5.57 秒后空格提交「你好」。保存、一次撤销、重做、新预编辑 Esc 取消后各为 42、36、42、42 字节。未独立确认输入法厂商和版本。Excel A1:B3 经 Ctrl+V 转为 59 字节 Markdown 表格，经 Ctrl+Alt+V 得 28 字节 TSV，各一次撤销回到 0 字节。
- **表格与模式**。末格按 Tab 仅追加一行，焦点移动到新行首格。保存、撤销、重做、撤销依次为 56、36、56、36 字节。在 abc 内 Shift+Enter 得到 ab&lt;br&gt;c，40 字节，撤销恢复 36 字节。短文 Source → Visual → Split → Read → Source 后选区仍为 hello，保存与 310 字节基线一致。
- **便携版重启、另存与更新**。沿用 cancel 组隔离配置，两次重启均保留大纲。取消菜单另存为后，测试副本保留未保存标记，磁盘还是 1,163 字节。源码开头加入 076 后保存、撤销、重做分别为 1,166、1,163、1,166 字节，重启后可见修改。更新设置提示本安装需在浏览器手动下载。将自动下载关闭再恢复开启，界面和配置一致，未触发签名安装或验证未保存文档拒绝安装。
- **浏览器范围**。用 preview-workspace 加载候选包资源，在 ChatGPT 内置浏览器中通过 15 主题、格式、导出、外观、Word 和 PDF 自测，引擎版本未显示。仅作补充。尚缺本次构建的默认浏览器与微信接收、浏览器导出文件查看、实际 PDF 落盘和[真实 DOCX 来源](../../../docx-import-compatibility.md)。

## 构建与运行身份

| 项目 | 记录 |
| --- | --- |
| 候选 | [main 378644a38e5f63ba485aeb1bb0d1d49f97ed1a82](https://github.com/willmove/markion/commit/378644a38e5f63ba485aeb1bb0d1d49f97ed1a82)，版本 0.7.6，上一稳定版 v0.7.5，未打标签。与本地和远端 main 一致 |
| 构建 | [release.yml push](https://github.com/willmove/markion/actions/runs/49693070947) 的 [Windows x64 归档](https://github.com/willmove/markion/actions/runs/49693070947/artifacts/16952309320)，SHA-256 `550d6b8f8516aaa4552a299bc2025b120866bdf6b8555fbe359005f6d4371ce2` 与 GitHub 一致 |
| WIN-ZIP | `candidate/markion_0.7.6_x64-portable.zip`，`55ab934fe6f25b25b7d9c87023d3af67270d739457ffc2929552484c60ec9c89` |
| WIN-NSIS | `candidate/markion_0.7.6_x64-setup.exe`，`c041fee8f793803490e0f0788f721fbbe0b8ee3ff65f2a4b2be92bd355e4483f`。仅解包核对 |
| 实际运行 | `candidate/portable/Markion/markion.exe`，`a594c53f291b67f81dd51124c1cb24ea4a61e9084b8862535d0dee8c9ac1a0c2`。从便携版目录启动。NSIS 内程序及 231 个资源逐字节相同，较本机源码 161 项只有换行差异。资源索引在 candidate/resources.json，resource_index_sha256 按 Python json.dumps(sort_keys=True) 的 UTF-8 字节计算，resource_index_file_sha256 为文件摘要 |
| 本地差异 | 复验前已有 preflight.md 中的 5088339 记录和该目录两个未跟踪的证据文件。原始补丁保存在 dirty.patch，摘要见 evidence.json 的 local_before。未把本地文档改动混入构建 |
| 设备 | Windows 11 Pro x64 26300，Intel Arc 140T 32.0.101.9150，2560 × 1440，168 DPI。Codex 通过 computer-use 26.1212.32238 操作原生窗口 |
| 软件 | Word、Excel 16.0.20625.20206，LibreOffice Writer 26.8.3.1，Pandoc 3.11，PowerShell 7.7.0，Rust 1.100.1，Python 3.14.7，Git 2.55，OpenSpec 1.13.0 |

启动 Writer 时观察到 LibreOffice 从 26.8.2.2 自动更新到 26.8.3.1。未手动安装或确认更新。使用隔离的 Writer 配置和文档副本。

## 自动化与统计

- [质量 CI](https://github.com/willmove/markion/actions/runs/49693071058) 及本地 `scripts/check-quality.ps1` 通过。Cargo metadata、11 个包、锁文件和 packager 均为 0.7.6。`cargo check --locked --workspace`、格式、Clippy、MarkNice 29 个固定文件、144 篇示例及 OpenSpec 严格校验 130 项通过，保留既有警告。
- `cargo test --workspace` 共 54 组，2,570 通过、0 失败、6 默认忽略。另跑两项 DOCX（核对 Pandoc 实际产物）、GitHub 和外部图片联网、Windows 原生透明度共 5 项通过，透明度另测了回退。缺 XeLaTeX，Pandoc PDF 未执行。
- 原生窗口回调回放在 100、300、600、1024 KiB 等共 9 条观察通过，见 replay/native-smoke.json。该项独立统计，千键长测和真实输入延迟待测。

| 记录类别 | 通过 | 失败 | 受阻 |
| --- | ---: | ---: | ---: |
| OS_INPUT | 71 | 7 | 3 |
| CLI_CHECK / GPUI_TEST / CALLBACK_REPLAY | 6 / 1 / 1 | 0 | 0 |
| 缺环境或样本，未进入交互 | 0 | 0 | 4 |
| 尝试合计 | 79 | 7 | 7 |

首次误用 Ctrl+Shift+V 切换视图，按 Ctrl+Alt+V 后 TSV 通过。首次表格预期遗漏列宽对齐，按[表格序列化规则](../../../../src/table.rs#L237-L279)重建独立预期，原始落盘和重做均匹配。两次原始比较保留为受阻。另有 Ctrl+Shift+S 被本机截图工具拦截，取消浮层后改用菜单测试通过。其余四条为 NSIS 安装及安装资源、真实来源 DOCX、微信接收环境缺失。

[coverage.csv](coverage.csv) 保留 62 个组。FAIL 表示有失败，PARTIAL 表示只有部分通过，BLOCKED 表示本轮只有受阻记录，NOT_RUN 表示无本轮尝试。分别为 2、17、1、42 组，未用尝试数计算全量通过率。[results.csv](results.csv) 的 evidence 列指向 [evidence.json](evidence.json) 内的字段，原始材料保存在本机。

## 隔离与收尾

本地根目录为 `target/tmp/release-v0.7.6/378644a/`。仅使用临时合成样本和随包样例副本进行编辑。各运行目录下的 workspace、baseline、profile/roaming/Markion、profile/local/Markion/{Recovery,Logs} 分别保存工作副本、原始输入、配置、恢复与日志。已核对大纲偏好和日志的实际写入。各运行的素材清单摘要一致，见 fixture_manifest_sha256。

每组 PID 和原始截图摘要见 runs，含单实例转发的启动进程。完整截图、界面树、原始比较和查看器文档留在各组 evidence 下。仓库仅记录脱敏结果及哈希。测试实例及本次预览服务均已退出。当前用户没有访问 Hyper-V 测试环境的权限，未在日用账户安装或覆盖 Markion。NSIS 安装、最终包 P01/P02、签名升级 P06 与发布 P07 仍待执行，见[正式发布进度](../../release-v0.7.6-preflight.md)。
