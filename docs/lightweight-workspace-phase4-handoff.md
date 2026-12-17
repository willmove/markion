# Markion 第四阶段 · 交付与性能

请在 `willmove/markion` 自主完成第四阶段的设计、实现、原生验证、修复、文档、提交与推送，持续推进至所有可执行项完成。不发版，不合入 main，不改写已有分支或标签，不复制旧机的配置、目标目录或 Git 元数据。

第三阶段应用验收提交为 [154c416](https://github.com/willmove/markion/commit/154c41698602a986ce9ec0aa8590d8f415e1c4d5)，其后还有验收文档和规范归档。工作区 2,617 项通过，0 失败，5 项默认忽略，其中两项联网检查另跑通过。

## 先确认工作树与接续点

1. 阅读最新 `AGENTS.md`。执行 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin`、`git ls-remote --heads origin`，检查 PR、合并、squash 和归档。按实际内容核实 `feat/efficient-navigation-phase3` 及其第二阶段基线 `acac88b2d79d1885c4d29817675a5d7941948c39`，不要重复合入之前阶段。
2. 优先接续已存在的第四阶段分支与独立工作树。否则使用 `git worktree add --no-track -b feat/delivery-performance-phase4 <新目录> <已核实基线>`。第三阶段已合入则从最新 `origin/main` 继续，尚未合入则从第三阶段远端开始，在新分支内单独集成并验证最新主干。若分支已删除，先核实等价提交。保留原工作区和他人的未提交修改。
3. 先读 [路线图](lightweight-workspace-roadmap.md) 第 3.5、4、5、6 节，[第一阶段](verification/lightweight-workspace-phase1.md)、[第二阶段](verification/comfortable-writing-phase2.md)、[第三阶段](verification/efficient-navigation-phase3.md)及对应 OpenSpec 归档、[性能文档](performance.md)、[内存诊断](memory-retention.md)、[公众号工作区](marknice-workspace.md)。本机重新构建，复核冲突保护、中文组字停顿与撤销、CRLF、查找、沉浸退出、万篇目录末项、改键、相对链接返回、收藏与阅读恢复。若有 UOS X11 搜狗环境，优先复测 [LNX-076-07](verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)。其他平台结果不能关闭该风险。
4. 运行 `openspec list` 和 `openspec list --specs`，先读相关现行规范。每个独立变更通过 `openspec new change`、`openspec instructions` 建立提案、设计、增量规范及任务。严格验证后编码，逐项勾选，验证后归档再全量复验。禁止直接编辑稳定规范。

## 按顺序推进

- 先为 Word、PDF 设计导出前检查。用同一份包含中英文、相对图片、缺失资源、公式、脚注、长表格和 Mermaid 的稿件，检查标题层级与目录、图片可用性、公式可编辑性、降级、分页、字体与宽表格。保留现有入口、快捷键和格式。能定位问题、取消、失败后重试、打开结果或所在目录。验证未保存内容、只读目标、失败恢复及原稿逐字节一致。
- 再完善 MarkNice 公众号预览和交接。明确快照时间、是否含未保存修改、浏览器会话编辑的边界和无法随复制带走的图片。能返回原文定位，保持普通 Markdown、现有保存冲突、恢复与同步语义。用本地夹具，不向外部发布或上传私人文件。
- 最后按路线图第 5 节在可用的 macOS、Linux、Windows 原生环境做对照。用同机同配置优化构建，冷启动、预热和复用分开计时。空目录和 1.5 万篇目录检查首字符至少 30 次，记录首帧、可输入和后台完成。100 KiB 和 1 MiB 混排稿比较首中尾输入、退格、组字、粘贴、保存与撤销。1、10、30 个标签前后台各 5 分钟，记录 CPU、唤醒、重绘、内存、耗电和三轮大图及图表关闭后的变化。报告样本数、P50、P95、最大值和环境。先定位再优化，保留版本缓存和后台失效保护。正确性优先于 20% 的讨论目标。缺少的平台给出可复现命令和待测表，区分原生实测、模拟与未测。

## 验收和交付

核对 Rust 和 CI 固定的 OpenSpec 版本。补充回归，运行 `cargo fmt --all --check`、`cargo test --workspace --locked --no-fail-fast`、`cargo build --locked --bin markion`、`git diff --check` 及 `openspec validate --all --strict --no-interactive`。记录外部工具、跳过项、截图、输入输出校验值与原始样本。更新用户指南、路线图、验收记录及接续文档。仅提交本阶段文件，推前复核远端未被他人更新，使用 `git push -u origin HEAD:refs/heads/feat/delivery-performance-phase4` 并比对 SHA。用中文交付目录、提交链接、验收统计、剩余风险与后续提示词。不要合入 main，不要发版。
