# Markion v0.7.7 验收记录

2026-12-17，Asia/Shanghai。本次以 GitHub 重发后的 [v0.7.6（1112821）](https://github.com/willmove/markion/commit/1112821b13a3162376471227a193d9433dd5f735) 为基线。测试的 [main 候选 2d8441a](https://github.com/willmove/markion/actions/runs/50019510706) 来自干净提交，包内版本仍为 0.7.6。后续仅更新发布元数据和文档。

[候选实机证据](release-v0.7.7/candidate.json) · [逐项结果与重试](release-v0.7.7/results.csv) · [未覆盖范围](release-v0.7.7/remaining.csv) · [工作区测试摘录](release-v0.7.7/workspace.txt)

## 本次例外 V077-EX-01

维护者在本次任务中授权「如果本机验证OK，就发布新版本到 GitHub，如果需要例外授权，就走例外授权发布。」本机重点复测通过，没有未解决的 P0 失败。仅本版本按此次授权放行未完成的实机矩阵。单台 Apple Silicon Mac 无法替代 Windows、Intel Mac、Linux X11/Wayland 或干净升级环境。只对隔离的应用副本操作，未覆盖日常安装。

- [62 组用例](../testing/README.md)只计已列出的子项。其他平台、安装卸载、浏览器下载与 Finder 首启、真实缩放和输入法组合、恢复、Git、AI、外部服务及其余手动分支保留 BLOCKED 或 NOT_RUN。未完全展开的组按范围列出，不推算全量通过率。
- [MarkNice 浏览器、微信和 Word 互操作](../marknice-workspace-release-evidence.md)、[真实 DOCX 来源资格](../docx-import-compatibility.md)与七条上版签名升级路径未验证。这些环境仍可能存在安装、交互和格式兼容问题。签名、质量、打包、原生启动、发布和镜像门禁不豁免。
- 首次点击长文内锚点后画面未跳转，按住 180 ms 点击后到达目标。重启后同一位置快速单击直接到达目标。保留第一次未命中记录。极端跨度测试只验证有界处理与后续内容，1000 列宽度下紧邻 MAX 的 OK 在当前窗口不可辨认。不承诺极端布局下每个单元格可读。

## 候选实机

macOS 27.2.1 (26B131)，Apple M4，Metal 4，1920 × 1080，60 Hz，1180 × 760 窗口，英文 Paper，系统简体拼音 SCIM.ITABC。Codex 通过 macOS 原生窗口、鼠标、键盘、系统保存面板和进程启动测试。Python 3.15.0 核对独立预期及完整文件。Word 16.115.3、微信 4.2.1 未参与。界面截图只在执行会话中观察，仓库保留脱敏的观察记录、进程时间、源文件和结果哈希。

- 从分支构建的 ad hoc 签名 `Markion_0.7.6_aarch64.dmg` 只读挂载复制，SHA-256 `663cfd2babe4391181270d5af4819c7f614d2af38244904ccafb6497a7de78f9`。应用通过 codesign 严格校验。231 项 assets 的有序哈希表摘要和实际程序 SHA-256 见候选证据。
- 本地运行目录 `target/tmp/release-qa/v077-arm`。素材清单 SHA-256 `ed19e977d4f540a1ff60f4f32149985bf6a59bc2edea6f88db46a7708b886ab2`。在 candidate 下使用独立的 Markion.app、workspace 和 profile。HOME、CFFIXED_USER_HOME、XDG_CONFIG_HOME 和 XDG_CACHE_HOME 仅传入测试进程。确认切换大纲后配置和会话位于 profile/config/markion，日志在 profile/Library/Logs/Markion，缓存根为 profile/cache。关闭自动保存和启动检查。三个候选进程均正常退出。
- [启动和表格](../../openspec/changes/bound-startup-routing-and-table-spans/proposal.md)与[截断标签](../../openspec/changes/fix-html-tag-scan-infinite-loop/proposal.md)复测中，PID 26533 在持有 registry.lock 时记录本地回退，4.643 秒写入指定 SVG 片段的会话。后续九次启动请求在 0.270–0.284 秒内更新活动路径。PID 54750 在残留描述文件场景下打开本地文档。PID 54891 面对 13 个接受连接但不回应的本机端点，仅连接最新的三个，3.490 秒后会话指向 04-rendering.md。时间包含启动和会话写入，不当作性能基准。
- [派生状态](../../openspec/changes/accelerate-derived-state-scans/proposal.md)专项覆盖 350 张混合大小写 HTML 表、3000 个同名标题、两张行内图与 3000 段正文。点击 `#same-2999` 到达 LAST-3000。表格跨行跨列取 64 位整数上限及千万量级，应用继续响应。截断 SVG、表格仍显示字面文本。04-rendering.md 的目录、公式、Mermaid 中文节点、代码、HTML 和脚注可见。
- [LaTeX 导出](../../openspec/changes/bound-latex-list-nesting/proposal.md)使用一行一万个 `- ` 后接 END077 和换行。通过 Export → Export LaTeX 实际生成 370300 字节，标记前后各一万个配对环境。未调用 TeX 排版引擎。
- 可视化正文插入 qa，表格 Alpha 单元格追加 qa，拼音逐键 nihao 后用空格提交「你好」。分别保存比对，再各一次撤销保存比对。测试跨标签切换和四种视图。关闭有未保存修改的合成文档，取消保留编辑，明确放弃后原件未变。示例图库打开每日笔记并通过链接回到应用内索引。

## 发布前自动化

Rust 1.100.1。Cargo metadata、清单及锁文件的 11 个工作区包和打包配置均为 0.7.7。cargo check、fmt、Clippy 通过，保留既有警告。默认 TMPDIR 下六个路径相关断言失败，四个直接显示 /var 与 /private/var 的区别。仅将 TMPDIR 解析为同一目录的物理路径，完整重跑 `cargo test --workspace` 通过 2606 项，0 失败，默认忽略三项导出和两项联网测试。原始日志保留在本地 evidence 目录。

OpenSpec 1.14.1 严格检查将警告计为失败（54 通过、80 失败，394 条警告，无 ERROR），doctor 根目录正常。按 quality.yml 固定的 1.13.0 执行 `openspec validate --all --strict --no-interactive`，134 项全部通过。MarkNice 固定资源 29 项、PowerShell 7.7.1 示例 144 篇与包内 146 个文件、62 组验收素材及工作副本检查通过。

## 正式签名包复测

[标签提交 09ec2409](https://github.com/willmove/markion/commit/09ec24094bd1c3415e6551df4cdb7e8def2b037d) 的 [main 质量](https://github.com/willmove/markion/actions/runs/50031739383)和 [main 打包](https://github.com/willmove/markion/actions/runs/50031739402)均通过。标签运行的 [arm64 构建首次尝试](https://github.com/willmove/markion/actions/runs/50031739324/job/154231009975)因 GitHub 托管构建机容量不足被取消，未执行构建步骤。保留原标签、提交和已成功的作业，重试该作业及其下游步骤。

- [正式 Mac 实机证据](release-v0.7.7/final.json)对应 Apple Silicon DMG，SHA-256 为 `2e48b498271f67eb76ca36aa75c0d6966c5891c6a8d3e3244674667dbc06ae04`。Gatekeeper 开启，DMG 与应用的签名和公证均通过。以同样步骤使用独立的 final 目录，231 项资源的有序哈希表与候选一致。命令行启动复制出的应用，未覆盖 /Applications，也未执行浏览器下载后的 Finder 首启。
- PID 57192 在注册锁被占用时于 5.503 秒内打开指定文档，后续 9 次打开的活动路径更新时间为 0.218–0.278 秒。PID 57560 只连接 13 个无响应端点中最新的三个，3.548 秒后会话指向指定文件。两进程均正常退出。
- 正式包的 [31 条专项记录](release-v0.7.7/results.csv)均通过。候选包 34 条通过、1 次首次点击未命中，已保留重试过程。正式包首次快速点击直接到达 LAST-3000。极端跨度下的相邻单元格可读性限制仍在。拼音上屏、正文、表格保存及撤销均逐字节一致，LaTeX 导出也与候选一致。复核了图库、模板链接、图文顺序、HTML、数学公式、Mermaid 和高亮代码。桌面控制会话曾中断，重新连接后按实际窗口和文件状态继续验证。
- [Windows 便携包检查](release-v0.7.7/windows.json)只覆盖 ZIP 完整性、x86_64 程序架构和资源。与 macOS 检出对比，176 项资源中 31 项字节相同，145 篇 Markdown 只差 CRLF 换行。未在本机运行 Windows 程序。
- 从候选应用资源运行 preview-workspace，在 Codex 内置浏览器（引擎版本未提供）打开自测页，显示 `PASS (15 themes + formatting + exports + skin + word + pdf)`。这是打包资源的浏览器自测，默认浏览器、微信和 Office 真实互操作仍归入上述例外。

## 发布与公开下载校验

[Markion v0.7.7](https://github.com/willmove/markion/releases/tag/v0.7.7) 于北京时间 2026-12-17 19:31 发布为正式版。重试后[标签工作流](https://github.com/willmove/markion/actions/runs/50031739324)的 11 个作业全部成功，包括四个平台构建、质量检查、两种架构的 macOS 安装后窗口启动、无 GPU 的 AppImage 启动、更新签名、发布与 OSS 镜像。已复核最新正式版指向、双语说明及完整版本对比链接。

- [公开资产记录](release-v0.7.7/public-verification.json)列出实际下载的 GitHub 18 个附件和阿里云 OSS 21 个对象。GitHub 全部附件的大小与 SHA-256 符合发布元数据。两端 10 个包和 7 份签名逐一相同，10 个包的哈希与镜像校验表一致。镜像中的打包配置与标签提交一致。
- 两份 `update.json` 的版本均为 0.7.7，4 个平台与 3 个系统包的链接指向各自渠道，签名与对应附件及签名作业结果一致，签名密钥 ID 与上一版一致。七条从上一版安装并升级的路径仍列入 V077-EX-01。
- 从 GitHub 下载的 Apple Silicon 和 Intel DMG 均与相应原生启动作业的 SHA-256 一致。两者分别通过本机 `scripts/verify-macos-release.sh` 的架构、签名、公证和 Gatekeeper 检查。公开的 Apple Silicon DMG 与本次实机复测的正式包逐字节一致。浏览器下载后的 Finder 首启仍待验证。
