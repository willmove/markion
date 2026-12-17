# Markion 第三阶段 · 跨主机执行提示词

请在 `willmove/markion` 完成轻量化路线第三阶段「高效流畅」。自主完成可执行的设计、实现、修复、测试、原生验证、文档、提交和推送。不合入 main，不发版，不改写已有分支或标签。保持主工作区不动。

## 先确认接续点

1. 阅读仓库 `AGENTS.md`。执行 `git remote -v`、`git status -sb`、`git worktree list`、`git fetch origin` 和 `git ls-remote --heads origin`。核实当前远端、在途分支、PR、合并及 squash 情况。第二阶段分支为 [feat/comfortable-writing-phase2](https://github.com/willmove/markion/tree/feat/comfortable-writing-phase2)，应用验收提交为 [b964835](https://github.com/willmove/markion/commit/b9648350dc3610ee71735088e3204402be157f38)，之后另有文档和规范归档。分支已包含第一阶段 `7155b5b` 和主干至 `80e1a6f`。以实际远端和归档内容为准。若第二阶段分支已删除，先检索合并或保留的提交，勿重复合并第一阶段。
2. 优先复用已有第三阶段独立工作树或远程分支。否则在允许的工作树父目录用 `git worktree add --no-track -b feat/efficient-navigation-phase3 <新目录> <已核实的基线>`。第二阶段已合入时从最新 `origin/main` 开始。尚未合入时从 `origin/feat/comfortable-writing-phase2` 开始，只在第三阶段分支内集成最新主干并单独测试。保留两侧改动和未提交工作，不复制其他机器的 `.git`、`target/` 或个人配置。
3. 阅读[路线图第 3、5、6 节](lightweight-workspace-roadmap.md)、[第一阶段](verification/lightweight-workspace-phase1.md)、[第二阶段](verification/comfortable-writing-phase2.md)和这两阶段的 OpenSpec 归档。在本机用新构建复核保存冲突、末项定位、候选停顿、CRLF、查找换页、试排取消和沉浸退出后的首次分栏。遇到阻塞先写复现并单独立项。若有 UOS X11 搜狗拼音环境，优先复测 [LNX-076-07](verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)。Mac 结果不能关闭该风险。能用触控板与 Retina 时，补测惯性滚动、候选窗和选区位置。

## 只实施第三阶段

- 运行 `openspec list`、`openspec list --specs`，先读键盘、工作区、文档恢复、搜索、界面和本地化的现行规范。用 `openspec new change` 与 `openspec instructions` 建立提案、设计、增量规范、任务，严格校验通过后再编码。按任务勾选，验证后归档并复验。禁止直接编辑稳定规范。
- 先统一命令入口，复用现有动作、菜单名称、可用状态和用户改键。检查各平台保留组合与实际生效的快捷键，给冲突可操作的反馈。先核对 Ctrl/⌘+P 的占用，保留现有 PDF、链接、查找、斜杠命令和输入法行为。全键盘可用，Esc 优先处理组字和内层弹窗。
- 再做文件和标题快速切换。支持中文、中英混排和重名区分，显示父路径。键盘可打开末项或取消并还原原焦点与选区。避免逐键扫描磁盘、重建万篇目录或重算正文。复用已有目录投影、版本化 Markdown 派生状态、文本句柄和语法高亮缓存，丢弃过期异步结果。
- 最后实现阅读位置恢复与工作区收藏。重启后回到原段落，覆盖内容变化、移动、删除、失效收藏移除及空工作区。不得覆盖草稿、绕过磁盘冲突或改变同步策略。保持普通 Markdown、四种视图、独立 F7/F8、八种界面语言和深浅色。导出与三平台性能专项留至第四阶段。

## 验收和交付

补充单元及 GPUI 回归，运行 `cargo fmt --all --check`、`cargo test --workspace --locked --no-fail-fast`、`cargo build --locked --bin markion`、`git diff --check` 和 `openspec validate --all --strict --no-interactive`。核对当前工具链和 CI 固定的 OpenSpec 版本。用独立配置和新构建，在 800/1280 宽、125%/150% 和深浅色原生窗口测试中文组字、纯键盘定位、万篇目录输入、重启恢复和原文件字节。分列真实系统输入、模拟、单测和未测项。

更新路线图与用户文档、阶段记录和 OpenSpec 归档，仅提交本阶段文件。推送前核对目标分支没有外部更新，使用 `git push -u origin HEAD:refs/heads/feat/efficient-navigation-phase3`，随后比对远端 SHA。中文报告目录、基线、提交链接、统计、截图与未决项，并提供第四阶段接续提示词。
