# Markion 第七阶段 · 持续写作与跨平台体验

请在 `willmove/markion` 自主推进下一阶段。从第六阶段最终交接提交及远端真实状态出发，优先解决长时间写作、连续输入、滚动与导航中可直接感知的问题。保留 main、现有开发工作区和全部分支。只推送本轮独立分支，不合入 main，不发版、不建标签、不改发布资产。

## 开始前

1. 核实 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin`、`git ls-remote --heads origin` 和远端开放、已关闭及最新合入 PR。检查祖先及 squash 等效关系。第六阶段分支为 `codex/experience-phase6`，起点 `b7e985456e77b1fd358e71e8b68a3620aa1094e2`，应用测量点 `49b231055aa4d373f24363952ac2adda10bbb229`。最终交接还含归档与证据，请按已核对的最终提交继续。
2. 若第六阶段已经合入，从最新主干建独立工作区。否则从核实过的第六阶段远端建立 `codex/continuous-writing-phase7`。用 `git worktree add --no-track -b`，按用户工作区路径偏好安放，遵循桌面工作区关联要求。同名分支或目录已存在时先核查，禁止覆盖。主干有独有提交时先评估差异及集成风险，只在独立开发分支处理。
3. 阅读 [AGENTS](../AGENTS.md)、[路线图](lightweight-workspace-roadmap.md)、[验收记录](verification/experience-phase6.md)、[前后对照](verification/experience-phase6/compare.html)、[实机分布](verification/experience-phase6/performance.md)、[原始数据](verification/experience-phase6/raw)、[复测方法](../scripts/phase6/README.md) 和 [第五阶段未决项](lightweight-workspace-phase6-handoff.md)。依照 OpenSpec 探索、提案、设计、增量规范、可测试任务、实现、严格校验和归档流程执行。稳定规范只通过归档同步。

## 体验与实测优先级

1. 固定同一份稿件、视口、字号、显示刷新率和输入法，再补做新安装默认值比较。交替运行两个版本。分别测单次按键和成组快速输入，标出输入事件、提交、首次可见变化、慢帧和输入队列积压。复核 100 KiB 中部的尾延迟、1 MiB 末端与保存耗时。区分等待驱动、文件落盘、系统投递和应用工作。保留失败样本、P50、P95、最大值、样本数与校验和。
2. 优先在 Apple Silicon、Windows 和 Linux 可用真机上验证连续滚动、首尾跳转、批量粘贴、中文候选、长表格与代码块、缩放后跨行移动、保存冲突和重复撤销。对大文档连续修改后滚动到底，测延迟展开范围的代价、峰值与私有驻留。复核 1、10、30 个标签的前后台闲置和多轮大图打开关闭。缺少的机器、输入法或授权单列。
3. 按测试结果选最影响写作的少数问题处理。保留清晰默认值、主题、显式字号、可逆设置、按版本共享、延迟失效保护和原文可恢复性。对导航入口和范围按钮做实际读屏与键盘验证。用同一内容留存界面对照，覆盖深浅主题、低宽高、不同缩放与长语言标签。确认可点击控件在组字、模式切换、撤销和恢复会话后仍可用。
4. 仅用自有合成资料。开发体验版与正式版数据保持隔离，勿擅自批准系统权限。若已有 Markion Preview，构建到新的输出目录。不同构建默认共用体验版配置，比较时使用独立临时配置并保护用户草稿。

## 交付

运行 `cargo fmt --all --check`、`cargo build --locked --bin markion`、`cargo clippy --workspace --locked`、`cargo test --workspace --locked --no-fail-fast`、外部测试、MarkNice 完整性校验、`git diff --check` 及 `openspec validate --all --strict --no-interactive`。修复实机与测试暴露的问题，更新指南、验收与性能文档。归档后复查。推送前复核远端和 PR，限定新分支，核对本地、上游和远端 SHA。以中文提供可直接试用的结果、前后差异、性能改善与回退、覆盖限制及下一阶段接续提示词。
