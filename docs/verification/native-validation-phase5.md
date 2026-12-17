# Markion 第五阶段验收 · 跨平台验证与长文性能

2026-12-17 · [性能结论](native-validation-phase5/performance.md) · [完整明细](native-validation-phase5/tables.md) · [原始记录](native-validation-phase5/raw) · [第六阶段交接](../lightweight-workspace-phase6-handoff.md)

## 基准和集成

- 起点为 `origin/feat/delivery-performance-phase4` 的 [386d23f](https://github.com/willmove/markion/commit/386d23f8a4f52dd9acd751ff0186e7e2a7d3cecd)。开始时远端主干 `8abecced` 已在其历史中，主干与第四阶段独有提交为 0 和 44。查过历史、等效内容和 PR，没有第四阶段已合入的依据，也没有可接续的第五阶段分支或 worktree。
- 使用独立 Git worktree 和 `feat/native-validation-phase5`，保留原工作区。先对照现行规范，创建并校验三个变更，计划提交 `7f4cf3b` 先于实现。对照[前三阶段](efficient-navigation-phase3.md)、[第四阶段交付](delivery-performance-phase4.md)、[内存诊断](../memory-retention.md)和[浏览器边界](../marknice-workspace.md)。
- 原生对照绑定应用提交 `918c042`。工作期间主干新增 HTML 标签扫描修复及重建记录，在开发分支分别以 `451d179`、`0dca89c` 接收至 `90d962d`。主干自带的 `fix-html-tag-scan-infinite-loop` 保持原状。没有向主干合并、创建 PR、发布、打标签或改写远端历史。

## 变更与取舍

| OpenSpec 变更 | 已实现和验证 |
| --- | --- |
| `trace-native-workloads` | 复用第四阶段合成输入。原生编辑、窗口变化和模型实验分开运行。按进程采集私有页和分配分类。只在临时副本增加渲染器打点 |
| `bound-unclaimed-image-retention` | 最后一个使用者释放时淘汰至少 8 MiB 的位图，即默认 64 MiB 预算的八分之一。3072 像素测试图缩至 2048 后占 16 MiB。容量淘汰返回图像句柄交给 GPUI 释放。小图、共享、未完成和迟到任务保留原有策略 |
| `reduce-local-edit-work` | 按版本缓存全局语法判断和预览计数。通过共享区段的分配身份确认首尾，连续切片匹配变化区域。新增中文、CRLF、重复编辑、引用及围栏退化、首尾标识与全量结果等价测试 |

聚焦测试包含 32 项 source_mapped 和 50 项 preview_image。候选在集成前通过 2,631 项工作区测试。集成后新增两项 HTML 截断回归。打开[含未闭合标签的文件](native-validation-phase5/integrated-window.png)，快速打开可响应，系统拼音停顿后提交“采用”，保存、撤销并再次保存，字节还原。编辑版本、过期任务检查、外部写入保护及恢复策略沿用现有约束。

## 真实桌面和自动化结果

桌面为 macOS 27.2.1，Apple M4。使用独立配置与合成文件，通过系统事件和原生窗口检查。测试结束时输入源为系统简体拼音。

| 场景 | 结果与证据 |
| --- | --- |
| 启动 | 两版各 124 次，0 和 15,000 篇目录，首字符和撤销 248/248 按字节核对。无真正冷缓存数据 |
| 持续输入 | 100 KiB 与 1 MiB 各取首、中、末。每位置 30 次按键、30 次退格，另测粘贴、中文确认、保存、撤销。独立观察 WindowServer 720 次画面变化。文末改善，文首和短稿有回退，未达到全面改善 20% 的讨论目标 |
| 空闲与开闭 | 1、10、30 标签前后台各约 300 秒。12 组 720 个区间均核对起止焦点，失败的整批单列。三轮大图和图表复测，同路径和不同资源分开。解码像素降至零，物理占用、重新解码耗时及私有驻留仍有风险 |
| 中文与安全保存 | 拼音 caiyong 组字停顿 1.85 秒，超过 1 秒自动保存阈值，磁盘仍空。确认“采用”后保存，一次撤销回空文件。外部改写后取消冲突提示，磁盘哨兵未被覆盖。可视化、源码与分栏三模式插入并撤销后 CRLF 逐字节一致 |
| 目录与导航 | 800 宽 150% Ink 和 1280 宽 100% Paper。万篇目录检索并打开[末项](native-validation-phase5/nav-last.png) note-09997.md。拼音候选取消、确认和[同名路径选择](native-validation-phase5/nav-ime.png)定位到路径 B。标题 42 重启恢复偏移 5,025。查找与切换标签、相对链接与返回、收藏、移除失效收藏、关闭阅读位置均复核。文首增加 54 字节后锚点移至 5,079 |
| 长标签与辅助功能 | 800 宽 125% 德语，改绑 [Cmd+J 快速打开](native-validation-phase5/de-remap.png)，Esc 退出沉浸写作，检查导出对话框。原生检查框 AX 树有两个静态文本与四个按钮，编辑区仅见窗口、组和三个按钮。无法据此确认读屏可用。隔离偏好未让系统开启减弱动效，未更改系统设置 |

## 同一份中英文稿的三个出口

输入 SHA-256 和生成文件见[校验记录](native-validation-phase5/raw/outputs.json)。稿件为 CRLF，两次引用同一脚注，含图片、缺图、公式、Mermaid、跳级标题和 60 条数据。未保存版本在开头插入 xyz。另用保留一级标题的原文打开目录开关。

- **Word**。验证[缺图、取消和继续](native-validation-phase5/word-review.png)。取消保存面板后无文件，重新导出 ZIP 校验通过，包含 1 个 OMML、1 个实际脚注、复用的 NOTEREF 域、61 个表格行及两份内嵌媒体。真实 Microsoft Word 16.115.3 打开目录版，检查无外部关系后更新整个目录。[第 1 页目录](native-validation-phase5/mac-word.png)指向第 2 页，范围为标题 1 至 2，三级附录未被列出。[第 2 页](native-validation-phase5/word-p2.png)可见公式、同号脚注引用、图表与缺图替代。[脚注与续表](native-validation-phase5/word-p3.png)、[第 4 页](native-validation-phase5/word-p5.png)确认跨页表头及尾行。自动另存为 PDF 的 AppleEvent 超时，分页使用真实窗口复核，未做公式编辑回存。目录版 SHA-256 为 `4307cbdaa4d89dd0aad7f497ab461314e7a925b94dccf323fff5d60ee02fa815`。
- **内置 PDF**。原生[只读目标报错](native-validation-phase5/pdf-readonly.png)保留锁定文件，移开后重试成功。集成后另在确认覆盖期间将目标换成目录，[安全失败](native-validation-phase5/invalid-error.png)，原文件和目录内哨兵字节不变，改正目标后重试得到 3 页。Poppler 验证主样本 3 页 A4、嵌入字体、中文、脚注及顺序完整的 60 行。内置 PDF 的 Mermaid 显示源码，不承诺图表渲染。原文与目录版 Word 的页数不要求一致。
- **MarkNice**。原生[交接提示](native-validation-phase5/mn-review.png)列出两个本地图片问题，逐项定位。Chromium 160.0.8195.19 在本机回环地址复测未保存快照、刷新还原、取消保留剪贴板、富文本确认复制及编辑后重新计数。复制的 HTML 不含本地图片、资源地址或回环链接，原稿不变。自检覆盖 15 主题、格式、导出、皮肤、Word 与 PDF，测试屏蔽 6 个非回环请求，页面错误 0。未上传私人文件、未发布文章。

## 质量检查和未获得条件

Rust 与 Cargo 1.100.1，OpenSpec 1.13.0。`cargo fmt --all --check`、`cargo clippy --workspace --locked`、`cargo build --locked --bin markion`、`git diff --check` 均通过。Clippy 有既有警告。`cargo test --workspace --locked --no-fail-fast` 在 54 组结果中通过 2,633 项，0 失败，5 项默认忽略。另用 Pandoc、XeLaTeX 和公开测试资源执行 `-- --ignored`，DOCX、PDF、引擎回退、远程图片、GitHub 更新检查共 5 项通过。`verify-bundle` 验证 MarkNice 29 个文件、6,800,543 字节。验证工具见[复测说明](../../scripts/phase5/README.md)。

缺少可用的 Windows 和 Linux 原生桌面，无跨平台实测结论。[UOS 既有归因](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)将 LNX-076-07 跨进程组字归入 OS/IME 行为，保持解除阻断，独立的 XIM 修复仍需在对应环境回归。未获得冷缓存环境、外接功率计、光学输入延迟装置、实际读屏及减弱动效试用条件。未联系外部作者。没有把模拟、代码断言或旧主机数据计作本轮原生测试。

## 归档与交接核对

OpenSpec 1.13.0 对全部项目严格验证，归档前 134/134，归档后 131/131。三个变更经 CLI 归档并同步规范，见 [测量](../../openspec/changes/archive/2026-12-17-trace-native-workloads/tasks.md)、[图像](../../openspec/changes/archive/2026-12-17-bound-unclaimed-image-retention/tasks.md)和[长文](../../openspec/changes/archive/2026-12-17-reduce-local-edit-work/tasks.md)。保留其余提案。

归档提交 `a59b008` 后重新执行格式、构建、Clippy、工作区测试、外部检查及资源包校验，结果与集成后相同。以归档后的脚本重新生成汇总，1,044 项分布与提交中的 CSV 逐字节相同，原始文件及截图校验通过。推送前核查主干 `90d962d` 已是本分支祖先，没有开放 PR，也没有第四、五阶段同名来源 PR。最终开发分支 SHA 和远端回读结果以交接消息为准。
