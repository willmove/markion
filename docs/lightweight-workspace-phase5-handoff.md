# Markion 第五阶段 · 跨平台验证与长文性能

请完整阅读本交接，并在 `willmove/markion` 自主推进第五阶段。先确认远程和 PR，再使用独立 Git Worktree。保留已有工作区和他人的修改。严格遵循当前 `AGENTS.md` 与 OpenSpec 流程，完成可执行的设计、开发、原生验证、测量、修复、文档、提交推送和下一轮交接。不发布版本，不向 main 合入，不移动既有标签或改写分支。

本次验收包含 2,627 项工作区测试及 5 项另跑的外部检查，全部通过。归档后 OpenSpec 严格验证 130/130。macOS 首字符和撤销 248/248 通过。1 MiB 文末外部输入 P95 从 21.46 到 20.50 ms，回调至光标从 18.11 到 18.49 ms。未达到 20% 讨论目标。候选关闭大图和图表后物理占用约 195 MiB，高于打开前的约 40 MiB。请复核短稿尾延迟和不同资源下的长期驻留。

## 从什么状态继续

第四阶段分支为 `feat/delivery-performance-phase4`，由第三阶段 `429470472dee81198fd247fb11e26d36f24cb1ef` 和主干 `ac27f07920f09821d30c12eb72ed310844753d44` 在 [77f951a](https://github.com/willmove/markion/commit/77f951ac54d4a4eb1ed32d0c5f47e3f6f0bd28a5) 汇合。第四阶段测量的应用提交为 [952372f](https://github.com/willmove/markion/commit/952372fc7d7269624d276153bc19482a1dcbb717)，其后有验证工具、实测记录及归档。主干后来新增的 v0.7.6 验证文档提交 `8abecced29c227724e57f23ec820c6383324bbcd` 已在 `9fc2cd6` 集成。先核实交接提交和远端最新内容，不能只停在应用提交。

1. 执行 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin` 和 `git ls-remote --heads origin`。核对 PR、历史、等效 squash、规范和代码。若有第五阶段远端或 worktree，优先接续。若第四阶段已合入，从最新 `origin/main` 开始。否则从已核实的第四阶段远端建立新分支，在新分支内单独集成最新主干。建议使用 `git worktree add --no-track -b feat/native-validation-phase5 <新目录> <基线>`。
2. 阅读 [AGENTS](../AGENTS.md)、[路线图第 3.5 节至第 6 节](lightweight-workspace-roadmap.md)、[第四阶段验收](verification/delivery-performance-phase4.md)、[性能表与原始样本](verification/delivery-performance-phase4/performance.md)、[内存诊断](memory-retention.md)、[MarkNice 工作区](marknice-workspace.md)及前三阶段验证。复核 [UOS 归类及复测环境](verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)。对照第四阶段归档 `review-document-delivery`、`explain-marknice-handoff`、`measure-native-writing-costs`。
3. 按工具链文件与 CI 固定版本构建。执行 `openspec list`、`openspec list --specs`，阅读相关现行规范。先探索，再为每项独立变更用 `openspec new change`、`openspec instructions` 建立提案、设计、增量要求和任务。严格校验后实现，逐项勾选。归档前验证，归档后全量复验。不要直接编辑稳定规范。

## 优先顺序与验收

- 在可用的 Linux、Windows 原生桌面复用 `scripts/phase4/fixtures.py` 和相同探针。实际测量和模拟分开报告。先建同机基线再改代码。补足真正冷缓存启动、实际显示呈现、私有内存及整机能耗口径。每种目录至少 30 次首字符，正文与撤销逐字节核验，记录 P50、P95、最大值、样本数、环境、输入输出校验和。1、10、30 标签前后台各 5 分钟，核实焦点，保留大图和图表三轮开闭后的变化。
- 重点分段分析 1 MiB 文首、中间、文末的连续输入和退格尾延迟。与 100 KiB 同时比较，分开记录按键、组字确认、粘贴、模型、绘制、保存和撤销。先定位热点，限制最坏情况。保留版本缓存、旧任务失效保护、文件冲突及恢复策略。20% 仅供讨论，不能以单项微基准替代交互结论。
- 用同一份中英文稿复测 Word、PDF 和 MarkNice。核查真实 Word 客户端的公式、目录、脚注复用与分页，内置 PDF 的图表降级，浏览器会话与富文本复制边界。缺图、失效目标、只读文件、取消与重试都需验证。禁止向外部上传私人文件或发布文章。
- 回归中文输入法停顿和撤销、CRLF、自动保存与冲突、查找、目录末项、改键、沉浸退出、相对链接返回、收藏与阅读位置。覆盖 800 和 1280 窗宽、100% 至 150% 缩放、长标签语言、读屏与减弱动效。列明未获得的设备与真实作者交叉试用条件。未授权不联系外部参与者。

运行 `cargo fmt --all --check`、`cargo clippy --workspace --locked`、`cargo test --workspace --locked --no-fail-fast`、`cargo build --locked --bin markion`、资源包校验、`git diff --check` 和 `openspec validate --all --strict --no-interactive`。将外部依赖测试单列。更新验收表、路线图和指南。推送前重新核对远端变更，只推送本阶段开发分支，核对 SHA。中文交付完整验收、对照报告、风险与下一阶段提示词。
