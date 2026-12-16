# Markion v0.7.6 Windows 候选包复验 · 030af93

2026-12-16，Asia/Shanghai。**便携版复验通过了 WIN-076-04 和 WIN-076-05 的全部 7 条原始失败路径。正式发布验收仍未完成。** 本次用 Windows 原生窗口和系统输入验证。未使用手持鼠标，未在日用账户安装 NSIS。无获批例外。

[发布进度](../../release-v0.7.6-preflight.md) · [逐项结果](results.csv) · [62 组范围和缺口](coverage.csv) · [Windows 证据](evidence.json) · [候选包 SHA-256](candidate-packages.json) · [上轮失败](../378644a/windows.md) · [OpenSpec 归档](../../../../openspec/changes/archive/2026-12-16-fix-word-selection-and-relative-links/tasks.md)

## 构建与执行环境

| 项目 | 记录 |
| --- | --- |
| 阶段 | candidate，上一稳定版 v0.7.5。本轮使用 [main 的 030af93](https://github.com/willmove/markion/commit/030af9347875642bb7309cebac84371dca87a8d9)，没有 v0.7.6 标签和正式包映射 |
| 来源 | [手动运行 release.yml](https://github.com/willmove/markion/actions/runs/49703764859)，release profile。[质量 CI](https://github.com/willmove/markion/actions/runs/49703753753) 成功。手动签名演练取代同一提交的 push 打包。验收前 HEAD 与远端一致，diff 与未跟踪清单均为空 |
| 环境 | Windows 11 Pro x64 10.0.26300，2560 × 1440，168 DPI，Intel Arc 140T 32.0.101.9150，另有 RTX 5060 Laptop。Codex 通过 computer-use 26.1212.32238 操作独立窗口 |
| WIN-ZIP | `markion_0.7.6_x64-portable.zip`，SHA-256 `c55408973131fca56f74a6d74301611bc7e597a7e8f6196b46bb20837510041a` |
| WIN-NSIS | `markion_0.7.6_x64-setup.exe`，SHA-256 `110f3625823ad43b4d652265b4a7cc54e311a7ffc69f58cee7cb6f515fa252e5`。仅 7-Zip 解包核验 |
| 实际进程 | 从 `candidate/portable/Markion/` 启动其中的 `markion.exe`，SHA-256 `b33f68f6e9d1cccbd4691c2fa77ddd648cd53677bdee929d10a2c60beeff97d8`。NSIS 与 ZIP 主程序和 231 个资源逐文件一致。对照源码时 161 个文件仅换行不同 |
| 样本和隔离 | [prepare.py](../../../testing/fixtures/prepare.py) 生成合成工作区，使用 `--without-git`，关闭自动保存和启动查更新。每组独立设置 APPDATA、LOCALAPPDATA、TEMP、TMP。确认大纲配置写入 `profile/roaming/Markion/config.toml`，日志位于 `profile/local/Markion/Logs`，恢复目录在同级 Recovery。退出重启后大纲仍开启 |

本地证据根目录为 `target/tmp/release-v0.7.6/links-and-selection/`。候选包在 candidate 下，各组的 workspace、baseline、profile 和 evidence 分开存放。测试前的 `before-checks.diff` 与 `before-checks.txt` 均为 0 字节。证据索引记录素材清单、比较结果、进程号（含单实例转发）、截图和日志摘要。原始界面树、80 张截图、临时配置和文件留在本机。窗口已退出。

## WIN-076-04 · E02 双击替换

按[编辑用例](../../../testing/cases/editing.md)从标题或目标段单击定位，再在 hello 内部双击，不主动拖动。逐次观察整词高亮，使用系统输入一次提交 HELLO，Ctrl+S 后比较完整文件，Ctrl+Z 一次再保存并与基线比对。Source 使用独立进程，按 Ctrl+/ 进入。Visual 同一进程内使用独立文件或先恢复基线。下表前缀对应各组 evidence 下的 `-select.jpg`、`-save.raw` 和 `-undo.raw`。

| 模式和初始位置 | 上轮首词 | 本次结果 | 替换和撤销后的字节数 | 证据前缀 |
| --- | --- | --- | ---: | --- |
| Visual CRLF，从标题进入 | HELLOello | HELLO | 321 / 321 | visual/crlf-text |
| Visual LF，从标题进入 | HELLOlo | HELLO | 310 / 310 | visual/lf |
| Visual LF，光标已在段内 | HELLOlo | HELLO | 310 / 310 | visual/lf2 |
| Visual 无末尾换行，先在同一位置单击 | HELLOello | HELLO | 309 / 309 | visual/no-eof |
| Source LF，从标题进入 | HELLOllo | HELLO | 310 / 310 | source/source |

五次替换和五次撤销都逐字节吻合。各组从双击后立即替换，LF 从标题进入的那次在空剪贴板提示后确认选区仍在，继续直接输入。CRLF 初次文本输入工具超时，重试仍超时。随后从合成文档复制 HELLO，在原文重新双击并粘贴，保存和一次撤销均匹配。LF 上尝试再次粘贴时状态栏显示剪贴板为空。直接输入完成了上述全部五组，包括重新定位后再测的 CRLF。另在无尾换行样本误用 Ctrl+1 设置了一级标题，撤销后全文匹配。

Source 另逐键按 Shift 加字母，系统输入法将 HELLO 置于候选窗。首次 Ctrl+S 后磁盘仍为 310 字节原文，故与已提交预期的比较不相等，保留 `key-save`。按 Enter 提交后保存匹配 HELLO，一次撤销完全恢复。未验证无输入法合成时的逐键撤销分组。手持鼠标、按住后轻微移动、三击与主动拖选等仍需按实机矩阵补测。自动化已覆盖两种模式的移动阈值和主动拖选。

## WIN-076-05 · P02 模板目录

从便携包复制两套完整的 `assets/examples`（各 146 个文件），另建一套只缺根 README.md 的副本。以下操作均在阅读模式点击链接。核对了标签、首标题、隔离会话的完整路径以及磁盘内容。两个实际目标都是各自工作区内的同目录索引，没有观察到 Typora 启动。

| 场景 | 结果与证据 |
| --- | --- |
| 文件夹树打开原始模板 | 打开 examples 下的 10-daily-note.md，点击「模板目录」，新标签显示「Markion 样例与模板」，路径为 `examples/README.md`。见 folder/index.jpg |
| 目标带未保存编辑 | 给索引开头加 076，不保存。回模板再点链接，仍只有一个索引标签，编辑仍在。磁盘保持 3,606 字节，保存后为 3,609 字节，一次撤销恢复。见 folder/dirty-index.jpg 及三次比较 |
| 相对图片和返回 | 从索引表格进入第五篇指南，显示本地 PNG，返回目录复用索引标签。全部副本文件与包内一致。见 folder/guide.jpg |
| 中文空格路径，编辑后重开 | 在模板开头加 076，保存、撤销、重做分别匹配 1,166、1,163、1,166 字节。退出重启后直接打开及从文件树打开都跳往 `中文 空格/README.md`，标题正确。仅模板内容有预期差异。见 saved/index.jpg、tree-index.jpg |
| 内置草稿与同名磁盘文件 | 帮助菜单打开英文样例库，Daily note 的 Template index 打开 Markion Examples and Templates。切回磁盘模板再次跟随链接，正确聚焦中文索引。见 saved/gallery-index.jpg、same-name.jpg |
| 目标缺失 | 首两次点击后只见 Read mode，未确认链接激活，记一次受阻。第三次及新进程在首次位置的第一次点击均显示 Open failed 和系统错误 2。仍只有原模板，未创建 README.md。见 missing/error.jpg、error2.jpg、try3.jpg、same-point.jpg。实体鼠标需再核对点击一致性 |

包内原件和资源清单复查无变化。未全机断网，未覆盖内置草稿首次另存、安装资源残缺、只读安装目录和所有语言的界面操作。

## 其他复查和质量结果

- D04 在 Baseline 后加 076，外部程序将测试原件改为 EXTERNAL-NEW。触发保存冲突后取消并撤销，约 11 秒后重做，再选 Save a Copy。原件完整保留 13 字节外部版本，副本完整保留 12 字节本地版本。R02 在末格按 Tab 加一行，保存匹配 56 字节，撤销恢复 36 字节。
- `scripts/check-quality.ps1` 通过。工作区 2,574 项通过，0 失败，6 默认忽略。格式、Clippy、29 个固定资源检查通过。归档后 OpenSpec 严格校验 130/130 通过。两处修复前复现三条失败，修复后专项 9 项通过。第一次测试把五个按键当成一次文本提交，撤销后仍有 H。按已有撤销分组语义改为一次提交完整替换后复测通过。样例验证通过 144 份 Markdown。
- 另跑默认忽略项，Pandoc 3.11 的两项 DOCX、真实 GitHub 更新查询、远程图片请求和 Windows 背景透明度均通过，禁用 DirectComposition 后也通过。缺 XeLaTeX，未执行 Pandoc PDF。未用真实浏览器或 Office 查看器验证本轮导出。
- 回放在候选程序的实际窗口完成，涵盖 100、300、600、1024 KiB 以及块选区、表格、代码折叠和输入法回调，共 9 条观察。只计 CALLBACK_REPLAY。详见本地 `replay/native-smoke.json`。

共 53 条记录，47 条通过（40 条系统输入、6 条命令行、1 条窗口回放），6 条受阻，0 条确认失败。受阻包括两项 NSIS 前置环境、两次输入路径、逐键分组和缺失目标首次提示。旧版七条失败在结果表保留相同变体名并记为第 2 次，历史证据未覆盖。62 组中 9 组部分覆盖，53 组本次未测。其他平台与正式包门槛见[发布进度](../../release-v0.7.6-preflight.md)。
