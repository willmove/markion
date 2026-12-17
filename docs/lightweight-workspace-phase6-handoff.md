# Markion 第六阶段 · 原生平台补验与输入尾延迟

请完整阅读本交接并作为本轮执行要求。在 `willmove/markion` 自主完成第六阶段可执行的设计、开发、测量、原生实机验证、修复、文档、Git 提交和推送。保护现有工作区和用户文件。不要合入 main、不要发布、建标签、改写历史或操作已有发布资产。不要上传私人文档、发布文章或联系未授权的外部参与者。

## 起点与工作方式

1. 先运行 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin`、`git ls-remote --heads origin`。核查开放及已关闭 PR、祖先关系、等效 squash、代码和规范。第五阶段分支为 `feat/native-validation-phase5`，第四阶段交接 `386d23f`，应用测量点 `918c042`。其后还在开发分支集成了主干 `1112821` 的 HTML 截断修复及 `90d962d` 的重建记录，分别见 `451d179` 和 `0dca89c`。应以最终交接及最新远端为准。
2. 有第六阶段分支或 worktree 时先核实能否接续。第五阶段若已合入则从最新 `origin/main` 开始，否则以核实后的第五阶段远端为基线，采用 `git worktree add --no-track -b feat/native-tail-latency-phase6 <新目录> <基线>` 建独立工作区。若主干有独有提交，在开发分支单独集成后再测。不得覆盖他人改动。
3. 阅读 [AGENTS](../AGENTS.md)、[路线图](lightweight-workspace-roadmap.md)、[第五阶段验收](verification/native-validation-phase5.md)、[性能报告](verification/native-validation-phase5/performance.md)、[详细分布](verification/native-validation-phase5/summary.csv)、[原始记录](verification/native-validation-phase5/raw)、[复测协议](../scripts/phase5/README.md)、[内存诊断](memory-retention.md)、[MarkNice](marknice-workspace.md)、[第四阶段交付](verification/delivery-performance-phase4.md)和 [UOS 归类](verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)。对照第五阶段三个归档 trace-native-workloads、bound-unclaimed-image-retention、reduce-local-edit-work。
4. 使用项目与 CI 固定工具链。运行 `openspec list` 和 `openspec list --specs`，先读相关现行规范和既有变更。探索后按独立任务执行 `openspec new change`、`openspec instructions`，完成提案、设计、规范增量和任务，严格校验后实施、逐项勾选。只归档本轮完成项，归档前后严格验证，不直接编辑稳定规范。

## 第五阶段基线与下一轮优先级

- 第五阶段 macOS Apple M4 完成 2,633 项默认测试和 5 项另跑的外部检查，归档后 OpenSpec 严格校验 131/131。首字符和撤销 248/248 通过。**优先在 Windows 和 Linux 真机建立各自的同机基线**，复用 `scripts/phase4/fixtures.py` 的混排稿、双语交付稿、目录与独立会话。不能用 macOS 或模拟结果代表另一平台。检查 Windows 输入法和原生导出、Linux X11/Wayland 输入法，区分 UOS Fcitx5 加搜狗跨进程行为和真实 XIM 缺陷。
- 0 和 15,000 篇目录分别至少 30 次首字符与撤销逐字节核验，区分冷缓存、预热、同窗。100 KiB 和 1 MiB 文首、中间、文末分别测输入、退格、组字确认、粘贴、保存、撤销和窗口实际变化。交替运行基线与候选，记录 P50、P95、最大值、样本数、系统与校验和。优先复核 1 MiB 文首输入到绘制 24.98 → 27.95 ms、窗口 46.73 → 50.04 ms，及 100 KiB 尾部回退。文末绘制 21.46 → 16.83 ms，窗口 48.66 → 43.60 ms。整体没有证明改善 20%。先分离系统投递、视图迁移、布局和绘制再优化，保留按版本共享、过期任务保护、冲突和恢复机制。
- 1、10、30 标签前后台各 5 分钟，逐区间核实焦点。测系统功耗与私有驻留，单列无法读取的指标。复核 30 标签前台重绘由 4 到 14。三轮不同大图关闭后缓存已清零，静置 30 秒的物理占用仍约 180 MiB，私有驻留由 124 升到 167 MiB。延长到分钟级，区分活动分配、缓存、分配器及图形驱动。对照重复打开的 CPU 和解码成本，保留共享图片与待完成任务的保护。
- 复测中文停顿、撤销、自动保存、冲突、CRLF、查找、目录末项、改键、沉浸、相对链接返回、收藏和阅读位置。覆盖 800 和 1280 窗宽、100% 至 150% 缩放、长标签、实际读屏、减弱动效。先评估原生辅助功能树的编辑区缺口。记录缺少的硬件和经授权的真实作者试用条件。
- 同稿核对 Word 公式编辑回存、目录、脚注复用和分页，检查内置 PDF 的 Mermaid 源码降级，以及 MarkNice 的会话隔离和复制边界。验证缺图、目标失效、只读、取消和重试。保持本地处理，不向第三方发送文件。

执行 `cargo fmt --all --check`、`cargo clippy --workspace --locked`、`cargo test --workspace --locked --no-fail-fast`、`cargo build --locked --bin markion`、`cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace`、`git diff --check`、`openspec validate --all --strict --no-interactive`，另列外部测试。更新验收、指南和路线图。推送前复核远端和 PR，限定第六阶段分支并验证 SHA。以中文提供完整验收、性能对照、未决风险与下一阶段接续提示词。
