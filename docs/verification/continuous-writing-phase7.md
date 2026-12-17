# 第七阶段验收 · 持续写作与跨平台体验

2026-12-17　开发分支 `codex/continuous-writing-phase7`　[前后对照](continuous-writing-phase7/compare.html) · [性能报告](continuous-writing-phase7/performance.md) · [复测步骤](../../scripts/phase7/README.md) · [后续交接](../lightweight-workspace-phase8-handoff.md)

## 先试这两件事

1. 在合成稿 [Sprint.md](continuous-writing-phase7/samples/Sprint.md) 按 ⌘P，输入 s，再依次按 ⌘3、⌘2、⌘1。可在当前文档标题、命令、文件间切换。按钮也能点击，检索词还在。Esc 返回正文。Windows 和 Linux 的对应键是 Ctrl 加数字，实机情况见下表。
2. 用复测脚本生成的 mixed-1024.md 和同目录 tile.png 试写。在开头连写几行，向下滚过独立图片，跳到文末输入，再撤销、保存并打开文件检查。性能记录还区分了滚动前后的私有驻留、首次显示尾部内容和文件同步时间。

界面延续上阶段的版心、主题、字号和可逆设置。本轮可见改动集中在快速打开面板。输入、滚动和保存的变化要在操作中比较。

## 基线与交付边界

开工时核对了 origin、工作区、本地及远端分支、开放与已关闭 PR、最近合入记录。主干 `90d962d` 是第六阶段 [ed940ec](https://github.com/willmove/markion/commit/ed940ec09a6bda03dd3365b81762332b15aadf66) 的祖先，左右差为 0 / 66。`git cherry` 显示 60 个非合并提交均无主干等价补丁，未见压缩合入。没有开放 PR，最近合入主干的是 [#149](https://github.com/willmove/markion/pull/149)。据此从远端第六阶段最终提交另建独立工作区。保留 main、第五及第六阶段工作区、已有分支和应用。

应用测量点为 [2a8d115](https://github.com/willmove/markion/commit/2a8d115a1823916256ab3de22d287c9df704380a)。工作按 OpenSpec 变更 `sustain-continuous-writing` 执行。定位到额外的滚动问题后先补充验收场景，再修改代码。测量插桩只存在于临时归档副本。开发体验版使用独立的 Markion Writing 标识、配置、会话和合成稿目录，本地临时签名，无公证，不注册文档类型，不自动更新。手动保存仍会写入所打开的文件。没有合入主干、创建标签或发布版本。

## 本机体验版

已用独立目录构建并核验签名，通过系统启动 Markion Writing。打开合成稿后按 ⌘P、s、⌘3，显示 [三个匹配标题](continuous-writing-phase7/writing.png)。退出搜索、添加 x、保存、撤销、再保存均核对文件字节。退出后不带参数重启，恢复 Sprint.md。为方便试用，仅在新配置中预设简体中文和侧栏，另放入两种大小的合成稿。正式对照使用分离的测量配置。测试结束时核对原程序二进制、已检查的配置和会话指纹未变。简体拼音与剪贴板摘要均恢复，未保留剪贴板内容或摘要到仓库。

## 实机记录

| 范围 | 检查和结果 |
| --- | --- |
| Apple Silicon | Mac mini M4，24 GiB，macOS 27.2.1，1920 × 1080，60 Hz。用前台进程检查、合成事件、独立配置和窗口捕获复核。 |
| 输入与撤销 | [Flow.md](continuous-writing-phase7/samples/Flow.md) 在 125% 缩放下向下移一行，保存后 x 位于字节 95。撤销恢复。批量粘贴 2,048 行共 18,432 字节，保存和一次撤销后的文件逐字节核对。多轮输入、保存和撤销见原始记录。 |
| 中文候选 | 系统简体拼音输入 zhongwen，空格确认，落盘为“中文”，撤销后恢复。面板组字时系统可能把数字快捷键交给候选窗。[组字中](continuous-writing-phase7/marked.png) 与 [按键后](continuous-writing-phase7/marked-key.png) 记录该状态，未跳转文件。先确认或取消候选，再切换范围。 |
| 导航 | 验证快捷键、点击、Esc、撤销、退出再开及恢复会话。[点击结果](continuous-writing-phase7/clicked.png) 与 [快捷键结果](continuous-writing-phase7/headings-light.png) 可直接比较。深浅色、德语标签和不同缩放详见对照页。 |
| 长块 | [Blocks.md](continuous-writing-phase7/samples/Blocks.md) 滚过 [250 行表格](continuous-writing-phase7/table.png)，跳至 [400 行 Rust 代码](continuous-writing-phase7/code.png)。验证末尾插入、保存、撤销和再保存。 |
| 冲突 | 外部进程更新临时文件后执行保存，出现冲突弹窗，取消后磁盘仍是外部写入的完整字节。丢弃隔离测试进程。未提交含绝对路径的弹窗截图。 |
| 辅助功能 | macOS AX 可查到“快速打开”“文件 ⌘1”“命令 ⌘2”“标题 ⌘3”，四个按钮的 AXPress 都返回成功。已用系统语音合成检查标签。首次查询只读到 3 个按钮，手动启用 AX 的请求返回 -25205，再查询可见 15 个按钮。VoiceOver 处于关闭状态，未代用户开启。焦点顺序、实际朗读、选中状态提示仍需开启读屏复核。 |
| 覆盖边界 | 未取得 Windows、Linux 桌面和 Intel Mac 的原生测试环境。未验证这些主机的图形后端、中文输入法及读屏。未修改系统授权。 |

## 问题与修复

- 初版范围键被正文标题绑定抢先处理。通过实机和聚焦输入框的回归测试定位，改用面板内的按键上下文，保留外部快捷键和组字保护。
- 普通单行编辑核对旧文前后字节和语法条件，复用未变边界。围栏、引用和跨行等不确定情况沿用完整扫描。仅在有表情候选时定位受限字段。光标已在可用视口内时避开多余跟随。
- 导航布局只保留最近绘制、光标和待定位行，连同身份索引一起过期。滚动内存仍增长后，排查到绘制独立图片时会重新解析全文。改由当前版本的可视块携带直连标记和标题信息，写入前仍检查原文。引用式图片不启用直连缩放。
- 覆盖保存时合并临时文件的内容和权限同步。原子替换、目录同步和冲突检查仍在。注入同步失败验证原件不变、临时文件被清理。

## 质量检查

- `cargo fmt --all --check`、`cargo build --locked --bin markion`、`cargo build --locked --example preview_delivery` 和 `cargo clippy --workspace --locked` 通过。Clippy 仍有警告，包括根库 27 条、主程序 102 条，未按零警告验收。
- `cargo test --workspace --locked --no-fail-fast` 通过 2,642 项，失败 0 项，默认忽略 5 项。单独追加 `-- --ignored` 后 5 项全部通过，覆盖 DOCX、Pandoc / TinyTeX PDF、两条导出路径、外部图片及 GitHub 最新版本查询。
- MarkNice 校验通过，29 个文件共 6,800,543 字节，上游提交 `c009c1ec7e7c92f89afa5a32edcb126b5296bda7`。图片专项默认通过 185 项，其余 1 项在外部测试中通过。
- [中断记录](continuous-writing-phase7/interruptions.csv) 保留了快捷键冲突和中文输入测试后两次未切回 ABC 的问题。关闭候选、核对前台输入源再复测，确认切回 ABC。更改图片绘制后重新捕获三套窗口、标题结果、点击、候选、表格及代码，逐文件与改动前的七期截图比较一致。
- 按 [CI](../../.github/workflows/quality.yml) 的 OpenSpec 1.13.0 严格校验，归档前 132/132。本机全局 1.14.1 也验证了本轮增量。全局新版把历史长需求等警告计入严格失败，分别对交接原件与本轮运行，78 个项目、391 条警告排序后完全一致，错误为零。未修改无关的历史提案或手动改写稳定规范。
- 旧发送器曾在创建事件前计时，有一轮首键未在观察窗内进入回调。[保留的试跑](continuous-writing-phase7/sender-pilot) 与正式样本分开归档。调整打点后从头重跑两版所有输入、保存和跳转场景，按完整匹配对统计。
- [归档任务](../../openspec/changes/archive/2026-12-17-sustain-continuous-writing/tasks.md) 10/10。CLI 同步 chrome-platform、engineering-quality、reliable-file-persistence 三项规范。归档后按 CI 版本严格校验 131/131，1.14.1 的历史警告集仍与原始基线相同。重跑格式、构建、Clippy、默认与外部测试、MarkNice，结果同上。相对交接提交和主干的差异检查均通过。
- 正式记录按两版各 2,279 条配对。重新生成 1,234 组分布与存档逐字节一致，独立校验按键与提交时序、72 组窗口分位数、文件完整性、80 项校验和及对照页 9 种选择组合。完整数据、观察窗和局限见 [性能对照报告](continuous-writing-phase7/performance.md)。
