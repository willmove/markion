# Markion v0.8.0 验收记录

## v0.8.0 发布决定 · 2026-12-19

维护者明确指定发布 v0.8.0，授权本次验收例外 **V080-EX-01**。此前各候选的结论与失败记录保留。上一稳定版为 [v0.7.7](https://github.com/willmove/markion/releases/tag/v0.7.7)。[版本提交](https://github.com/willmove/markion/commit/3cd566a9101ba65f1f6c24df0bff9fdd76dde26c)之后的输入、预览和长文修复均计入本版。

- 本次按已完成的三平台候选检查和自动化结果放行。未发现未修复的 P0 失败。本机无法覆盖所有桌面和干净升级环境。Apple Silicon 的 Safari 剪贴板拒绝、覆盖日用安装、缺少受信任更新源时的脏稿保护 3 项 P0 仍为受阻。文末定位与全选性能修复仍需 macOS 新包实测，旧候选 P1 失败未改为通过。
- Windows、两种 Mac、Linux X11 和 Wayland 剩余的安装、输入法、保存与表格等手动分支，[MarkNice 浏览器、微信和 Office 互操作](../marknice-workspace-release-evidence.md)、[真实 DOCX 来源资格](../docx-import-compatibility.md)、正式包人工启动及七条旧版签名升级路径保留未验证状态。安装、交互、升级和格式兼容性仍有风险。此例外只用于本版，质量、原生打包、自动启动、签名、公证、发布和镜像检查仍须通过。
- Linux 候选见 [89c0a89 制品清单](release-v0.8.0/package-manifest.json)、[实测记录](release-v0.8.0/results.csv)与[待测范围](release-v0.8.0/remaining.csv)。UOS 25 X11 的 92 条记录中 89 条通过，3 条受阻。保留 FUSE 拒绝挂载、输入法切换失焦及浏览器无头进程退出记录。[Linux 写作回归](linux-writing-regressions-2026-12-17.md) · [持续写作测量](continuous-writing-phase7.md)

### 发布前补测

[干净的 main 8065488c](https://github.com/willmove/markion/commit/8065488ce3ac279191b9ed940980dfb2d9dff791)与发布提交的应用代码和资源相同。[质量检查](https://github.com/willmove/markion/actions/runs/50330077080)通过。[分支打包](https://github.com/willmove/markion/actions/runs/50330077273)的 Windows、Linux 和一个 macOS 构建通过，另一个 macOS 作业两次均因托管运行器容量不足未开工。标签工作流独立核验两种架构。

Windows 11 x86_64，Rust 1.100.1，PowerShell 7.7.0，Python 3.14.7。本机工作区 2,667 项通过，0 失败，6 项默认忽略。另行通过 5 项，含 Pandoc 3.11 的两项 DOCX 检查、远程图片、GitHub 更新检查与 Windows 合成透明度的两种模式。缺 XeLaTeX，未运行 Pandoc PDF 用例。MarkNice 29 个文件、144 个 Markdown 示例、62 组用例资料和 OpenSpec 严格校验 136 项通过。[测试摘要](release-v0.8.0/workspace.txt)

[Windows 候选制品](https://github.com/willmove/markion/actions/runs/50330077273/job/155255296574) SHA-256 为 `8aa33e9cd518289468614b52171448e838d9deeab7ceb8627de2f0d8706bbbfd`。[两包身份](release-v0.8.0/windows-8065488c.json)一致，核对程序与 233 个资源。首次对照本地源码发现 143 个示例只有换行符差异。改用相同提交的 Windows Git 导出后，两个包的 146 个示例文件均逐字节一致。

- 便携版 PID 3984 使用独立配置、日志和合成文档，已正常退出。源码模式单按 Ctrl+End 未跳尾，未发现该键的明确绑定。连续两次 Ctrl+A 后按右方向键，1 MiB 文档末行和光标均可见，未观察到长时间停顿。末尾追加数字后保存为 1,048,577 字节，单次撤销后保存为 1,048,576 字节。
- 可视表格在第一格追加数字，保存和一次撤销后分别读回 614 和 613 字节。四次全文比对均与独立预期一致。[补测结果](release-v0.8.0/windows-8065488c.csv)中的证据路径相对于本机 `target/tmp/release-qa/publish-8065488c-01`，截图与原始日志仅本地保留。NSIS 仅解包。

## 正式发布与复核 · 2026-12-19

[Markion v0.8.0](https://github.com/willmove/markion/releases/tag/v0.8.0) 于北京时间 08:07 公开。附注标签指向 [9338bca](https://github.com/willmove/markion/commit/9338bca0d337300d30b9d210fde3010266de14e6)。[标签工作流](https://github.com/willmove/markion/actions/runs/50412790057)的 11 个作业全部通过。同一提交的 [main 质量检查](https://github.com/willmove/markion/actions/runs/50412789661)与 [main 打包](https://github.com/willmove/markion/actions/runs/50412789770)也通过。发布后的文档提交只更新下载入口、说明和证据。

- [公开资产记录](release-v0.8.0/public-verification.json)列出 10 个包、7 份签名和更新清单。GitHub 与 OSS 的 10 个包分别下载，逐一核对 SHA-256。GitHub 整包下载超时后按字节范围续传，合并后验证完整文件。镜像 21 个对象可用，配置及清单版本均为 0.8.0。两个渠道的 4 个平台条目和 3 个系统包条目分别指向正确的主机，签名与附件一致。[签名作业](https://github.com/willmove/markion/actions/runs/50412790057/job/155550326604)使用 Minisign 验证全部 7 个更新包。
- [Apple Silicon](https://github.com/willmove/markion/actions/runs/50412790057/job/155550326620) 和 [Intel](https://github.com/willmove/markion/actions/runs/50412790057/job/155550326579) 在对应架构上使用 `verify-macos-release.sh` 校验 DMG 与应用的 Developer ID 签名和公证票据，安装后均出现可见窗口。两个公开 DMG 的 SHA-256 与各自的启动记录一致。[AppImage](https://github.com/willmove/markion/actions/runs/50412790057/job/155550326600) 在无 GPU 和宿主 Vulkan 驱动的环境启动通过。Linux 构建包含 Arch 用户空间安装检查。
- [Windows 正式包](release-v0.8.0/windows-final.json)来自 OSS，两个包的程序完全一致，均与候选程序不同。233 个资源的摘要清单与候选一致。两包各核对 146 个示例和 29 个 MarkNice 文件。Windows 11 便携版 PID 8572 在新隔离目录打开合成文档，侧栏设置写入测试配置。1 MiB 源码两次全选并按右方向键后可见末行和光标，追加数字、保存、单次撤销并再保存均匹配全文。可视表格同样通过，两组共 4 次逐字节比较。进程已正常退出。[13 条检查](release-v0.8.0/windows-final.csv)的实机证据位于本地 `target/tmp/release-qa/v080-final-9338bca-01`，解包日志位于 `target/tmp/release-qa/publish-8065488c-01`。
- 上述实测仅覆盖列明的分支。NSIS 未安装，正式版真实输入法、浏览器下载与 Finder 首启、旧版升级及其他缺失环境仍按 V080-EX-01 保留未验证状态。

## Windows x86_64 · 2026-12-18

**便携版重点回归通过。** 在 [main 构建 50091042459](https://github.com/willmove/markion/actions/runs/50091042459) 的 `markion-windows-x86_64` 制品上，218 项原生操作断言通过，已测范围内未发现 P0 失败。维护者确认本轮测试范围足够，Windows 候选验收到此收尾。未测项保留原状态，正式包和签名升级另行验收。

实测提交为 [89c0a89](https://github.com/willmove/markion/commit/89c0a89ca647063860e98ab17b8e9f625a2b53e3)，包内版本仍为 0.7.7。后续 [75b7ac8](https://github.com/willmove/markion/commit/75b7ac8e1d02c83a1d2bff09389ab624eb5af140) 对紧凑菜单的调整未包含在本次构建中。

[候选分组结果](release-v0.8.0/windows-candidate-summary.csv) · [完整文件比对摘要](release-v0.8.0/windows-byte-checks.csv) · [验收口径](../testing/README.md)

| 候选范围 | PASS | FAIL | BLOCKED | NOT_RUN | SKIP | N/A |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 便携 ZIP | 229 | 0 | 102 | 1,953 | 80 | 1 |
| NSIS | 9 | 0 | 0 | 2,273 | 80 | 0 |
| 合计 | 238 | 0 | 102 | 4,226 | 160 | 1 |

按包和分支统计。便携版另有 9 项静态检查和 2 项导出文件结构检查通过。NSIS 仅核验包和解包内容。微软拼音按本轮要求记为 SKIP，N/A 为便携版的 NSIS 被动安装路径。正式阶段 64 行未执行，不计入上表。

### 实机观察

Windows 11 专业版 26H2（10.0.26300.10251），Intel Core Ultra 9 285H，Intel Arc 140T 和 NVIDIA RTX 5060 Laptop，3200 × 2000，175% 缩放。使用当前桌面、独立配置与合成文档。通过系统键鼠事件操作候选窗口，中文逐键使用豆包输入法 1.1.3.7。测试实例已退出，原有进程保留。

- **保存与恢复** — 源码和可视编辑新稿首次撤销均清除脏标记。中文空格路径保存、撤销和重做分别读回 6、0、6 字节。LF、CRLF、无末尾换行样本在两种模式下替换和撤销均逐字节匹配。只读拒写保留脏稿，恢复可写后保存成功。验证双标签自动保存、冲突取消及另存副本。恢复后再次中断，重启仍能找回 321 字节的稿件，外部新版 12 字节保持不变。
- **输入与表格** — 正文、表格和 Rust 代码内输入 `nihao`，停留至少 4 秒后空格提交“你好”。保存后各增加 6 字节，一次撤销再保存均恢复原件。另测 Esc 取消、数字选词、单元格换行和末格 Tab 加行。104 次文件比对中 103 次匹配。首次数字选词误在未组合时直接按 1，保留为 `INVALID_INPUT`，重新组合选词后匹配。
- **编辑与定位** — 四种视图查找 `needle`，不分大小写、区分大小写及数字后缀正则分别命中 6、4、2 处。阅读模式排除隐藏链接目标，返回源码恢复选区。快速打开可切换文件、命令和标题范围。两次跨标签返回均保留阅读位置。旧 `set-edit-mode` 绑定写回并重启后仍能切换源码与分栏。
- **长文输入** — 1 MiB 样本滚动跳尾，两轮分别逐键输入 96 个数字，保存均为 1,048,672 字节，一次撤销后均恢复 1,048,576 字节。另做 4 × 250 键，分段保存、撤销和重做均匹配。首轮曾中断控制连接，撤销试输入并核对基线后重新完成整轮。
- **导出与资源** — 内置 DOCX 和 PDF 预检可切换缺图问题并跳回原文，验证取消、重试及导出文件结构。中文图库、相对图片和每日笔记的目录链接可用。未断网测试。Git 仅使用合成本地仓库，AI 仅使用无密钥回环 mock。

### 保留范围与证据

未覆盖的分支包括自动保存遇外部删除、多标签反复切换后的独立撤销、未命名稿中断恢复及部分查找替换、表格行列操作。另存对话框由 rustyfiles 接管。未安装 NSIS，未运行默认浏览器 MarkNice、微信或 Office 互操作。候选无正式更新公钥，未下载正式包或模拟正式签名升级。本记录仅覆盖本次 Windows 候选，未授权发布。

| 对象 | SHA-256 |
| --- | --- |
| `markion_0.7.7_x64-portable.zip` | `5a33a0ccf63e75c8cbb39ee13633439f2c432ddb75cabac857857f8ecb60d111` |
| `markion_0.7.7_x64-setup.exe` | `ebe55818061e9bf91ad22fd88666afc31d7a0e025f179835f622676fd2a03c18` |
| 两包内的 `markion.exe` | `bf98d16e8d8aede9b02e07ccccc47e617c68c90da8d465bf6345a426e44f7c1c` |
| 两包各 233 个资源的 SHA-256 清单 | `4bdb8ee812e82aa05e935b209dc779ec8240ab4ddaf7ce681bee33300b9cc8e6` |
| 交付存档 `Windows-x86_64-2026-12-18-89c0a89.zip` | `a7667a3700cdd022418280c67fd329dc1863bcc70e0225fdf9db3db47451fa90` |

完整报告、逐项结果、脱敏日志、进程记录、原始字节对照及 194 张截图随验收存档单独交付。字节比对摘要中的 `tag` 可对应存档内 `evidence/native/compare.csv` 的同名记录。

## macOS Apple Silicon · 2026-12-18

**未发现仍能复现的 P0 崩溃或数据丢失。仍有 3 项 P0 受阻、两项 P1 修复待新包复测，未放行。** 混合图片标签分栏崩溃、拼音候选窗错位、同步面板输入穿透、取消拼音后残留修改状态已有修复后候选实测。正式版和升级另行验收。

- 上轮 308 项中 305 项通过，3 项受阻。Safari 未给出剪贴板拒绝提示、覆盖日用安装、缺少受信任更新源时的脏稿保护均未获通过。
- 最后实测的 Actions 制品为 9fad38d7。1 MiB 文档跳尾后视口未跟随，保存与撤销完整字节正确。9ae2fabe 的本地候选已见末行，但全选后出现长时间停顿。独立对照不叠加到表内。
- [279429c3](https://github.com/willmove/markion/commit/279429c3bd68871aed6689c312527fc515e08696) 已优化选区及搜索高亮。本地工作区 2670 通过、0 失败，默认忽略 5 项另测通过。2026-12-18 23:41 UTC+8 停止时，[构建](https://github.com/willmove/markion/actions/runs/50328462710) 和 [门禁](https://github.com/willmove/markion/actions/runs/50328462785) 尚无最终结果，新包未实测。

[范围汇总](release-v0.8.0/macos-arm64-candidate-summary.csv) · [全文比较](release-v0.8.0/macos-arm64-byte-checks.csv)

| 范围 | 记录 | PASS | FAIL | BLOCKED | NOT_RUN | SKIP | N/A |
|---|---:|---:|---:|---:|---:|---:|---:|
| macOS arm64 · 各行最后实测，跨候选 | 559 | 548 | 1 | 10 | 0 | 0 | 0 |
| 上轮 308 项未执行 | 308 | 305 | 0 | 3 | 0 | 0 | 0 |
| 仅末次实测 DMG 9fad38d7 · 未继承旧包通过结果 | 559 | 60 | 1 | 10 | 488 | 0 | 0 |
| 上一轮补测后的快照 · 修复前 | 559 | 424 | 2 | 9 | 124 | 0 | 0 |
| 本轮 3cd566a9 实测及阻塞记录 | 216 | 213 | 2 | 1 | 0 | 0 | 0 |
| faf2b616 实测及阻塞记录 | 130 | 127 | 2 | 1 | 0 | 0 | 0 |
| 4b5833fa 实测及阻塞记录 | 111 | 108 | 2 | 1 | 0 | 0 | 0 |
| 78ae0267 实测及阻塞记录 | 55 | 53 | 2 | 0 | 0 | 0 | 0 |
| 末次实测 DMG 9fad38d7 实测及阻塞记录 | 61 | 60 | 1 | 0 | 0 | 0 | 0 |
| 其他平台本机不可执行 | 52 | 0 | 0 | 52 | 0 | 0 | 0 |
| 正式包和升级后置 | 99 | 0 | 0 | 0 | 99 | 0 | 0 |
| 独立 GPUI 对照 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 全部记录 | 711 | 549 | 1 | 62 | 99 | 0 | 0 |
| macOS P0 | 358 | 355 | 0 | 3 | 0 | 0 | 0 |
| macOS P1 | 201 | 193 | 1 | 7 | 0 | 0 | 0 |

各行最后一次实测按包摘要归档。单独计算末次实测 DMG时不沿用旧包通过项。非本机与正式阶段行不影响其他系统维护者提交的实测结果。

macOS 27.2.1 (26B131)，M4，24 GiB，Metal 4，1920 × 1080 1×。独立配置与合成副本，脚本通过 CGEvent 投递系统键鼠事件，使用系统简体拼音。临时签名严格校验通过，Gatekeeper 开启，spctl 拒绝临时签名。正式包、正式升级、公证、签名发布均后置。

[末次实测 DMG 所属提交](https://github.com/willmove/markion/commit/9fad38d7d6bd30ea56404e0050b8047c8f990880) · [候选构建](https://github.com/willmove/markion/actions/runs/50317169115) 通过 · [质量门禁](https://github.com/willmove/markion/actions/runs/50317169059) 通过

| 对象 | SHA-256 |
|---|---|
| markion-macos-arm64.zip | `54d811ddcd17136341d6ce998dd4838439dd2dccea95ca5a3f73b3f9d443f7f3` |
| Markion_0.8.0_aarch64.app.tar.gz | `8ab9a101ec714ef6d1220d0de85181c7a9ce2e8b24968c65618744d17add421b` |
| Markion_0.8.0_aarch64.dmg | `5399c475f91a497f28771fa48be2eaf17e909ab120838b8723f9af949ad67f15` |
| markion | `56a0ab40b1decfbf17b61bfe1d486c735e22c823eed9d02a5c8c0f07ae429bc6` |
| latest-bundle.sha256 | `2ec69942187a8798dbd718107660377478c3671865be6968295fbb8336976eed` |
| latest-resources.sha256 | `e5878178251d0bf5ae5f8d6f3a754a3153e427b416f53c65978a11590ff82e84` |
| markion（本地） | `b730d01370c9bd1501629f82529e5f4094528941fe4c2c8bc4aa9c1e2f4c3e44` |
| `Markion-v0.8.0-macOS-arm64-2026-12-18-89c0a89-main-9fad38d7.zip` | `c5902acc0abc562da29603e07c6a459914989a73dee279d9f7e7b67f77c3d32a` |

逐项结果、缺项明细、脱敏日志、截图和比较证据在本地 ZIP 单独交接。未对外上传。
