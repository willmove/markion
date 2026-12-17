# Markion 第八阶段 · 持续写作尾延迟与多平台验收

请完整阅读本文和第七阶段证据，在 willmove/markion 的独立分支自主推进。第七阶段为 `codex/continuous-writing-phase7`，应用测量提交 `2a8d115a1823916256ab3de22d287c9df704380a`。请以已核对的远端最终交接提交为起点，保留后续规范归档、验证记录与工具。

## 开工

1. 核对 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin`、`git ls-remote --heads origin`、开放与关闭的 PR、最新合入记录、祖先及补丁等价关系。若第七阶段已完整合入，从最新 main 开始。否则以已核实的第七阶段远端为基础。若新提交分叉，先比较再决定如何在独立分支集成。
2. 用 `git worktree add --no-track -b codex/writing-latency-phase8` 建立新工作区并关联对话。遵循用户约定的物理根目录和桌面托管要求。先检查所有路径和分支的占用，保留既有工作区、分支、草稿和应用。只推送新分支，禁止合并 main、打标签、发布或改动发布资产。
3. 阅读 [AGENTS](../AGENTS.md)、[路线图](lightweight-workspace-roadmap.md)、[验收](verification/continuous-writing-phase7.md)、[实机对照](verification/continuous-writing-phase7/compare.html)、[性能分布](verification/continuous-writing-phase7/performance.md)、[原始记录](verification/continuous-writing-phase7/raw)、[复测步骤](../scripts/phase7/README.md) 和 [质量门禁](../.github/workflows/quality.yml)。遵循 OpenSpec 探索、提案、设计、增量规范、任务、实现、严格校验和归档流程，稳定规范只由归档同步。对照 CI 指定版本，单独核对全局新版的历史警告。

## 第七阶段需要追踪的现象

固定设置下，1 MiB 文末密集输入的窗口变化 P95 从 41.91 ms 到 44.57 ms，最大值达到 71.29 ms。100 KiB 中间常规连打的 P95 从 39.41 ms 到 43.01 ms。区分组首键和连续按键，检查事件投递、等待渲染和窗口更新。大图关闭后应用位图计数归零，两版静置 30 秒仍有约 167 MiB 私有驻留。请在相同环境多轮确认，不预设是泄漏。

## 先复现再开发

- 在同一主机固定稿件、窗口、字号、主题、刷新率和输入法，交替运行两个版本，补做新配置对照。复测 100 KiB 中部和 1 MiB 末端的慢帧、连打积压、窗口变化合并和未命中数。单独测量真实换行、候选上屏、多段粘贴、撤销和自动保存同时发生时的延迟。为输入字符设置可辨识的视觉目标，区分内容更新和光标闪烁。验证保存字节和冲突保护。
- 重测带图片长稿。把重复的同一图片换为不同资源，再加入引用式图片、长标题、数据 URI、表格、图表和链接失效场景。测滚动中实际驻留、延迟展开、反向滚动、跳转、关闭后回落和多标签持续写作。分开报告缓存字节、进程驻留和采样峰值。保留原文恢复、权限同步、按版本共享和过期任务防护。
- 优先补齐 Windows、Linux 桌面和 Intel Mac 真机。验证输入法、缩放、跨行光标、存储与冲突、路径及 Ctrl 范围键。用已授权的 VoiceOver、NVDA 和 Orca 检查入口、焦点顺序、输入和选中朗读、取消后焦点。不得擅自授权或开关系统辅助功能。缺失设备、会话或输入法按未验证列出。
- 根据复测选择最影响写作的少数问题。保持本轮可见范围按钮、深浅主题、可逆字号和用户偏好。使用临时配置和自有合成稿。避免覆盖正式版、Markion Preview 或 Markion Writing，体验版需独立身份与数据目录。结束时核对应用、输入法和剪贴板。

## 验收和交付

运行 `cargo fmt --all --check`、`cargo build --locked --bin markion`、`cargo clippy --workspace --locked`、`cargo test --workspace --locked --no-fail-fast`、单独的外部测试、MarkNice 完整性校验、`git diff --check` 和 `openspec validate --all --strict --no-interactive`。实机复核修复，归档后重跑门禁，更新指南和验收记录。保留可复算的原始数据、失败样本、P50、P95、最大值、样本量和校验和。推送前复核远端和 PR，推送后核对本地、上游和远端 SHA。以中文交付可直接试用的结果、实机对照、改善与回退、未决风险及后续接续提示词。
