# Markion v0.9.0 跨主机候选验收

将候选提交的完整 SHA 和对应的 GitHub Actions 打包运行编号交给各机的 Codex。两机均执行共同任务和本平台专项，独立留存脱敏证据。版本号和两项修复已纳入本轮提交，勿再应用旧的 versions.patch 或 candidate.patch。

## 共同任务

请在 willmove/markion 做 v0.9.0 **发布前候选验收**。只测试和记录，不修改产品、提交、推送、打标签、触发工作流、发布、镜像或授权例外。不要读取签名私钥、改生产更新源、操作日常安装和配置、使用真实云端账号或触碰已有进程。

1. 确认 origin 指向 willmove/markion，执行 `git fetch --no-tags origin main`，以任务指定的完整 SHA 为准，核对该提交属于 origin/main。用 `git worktree add --detach <全新目录> <完整SHA>` 建立独立工作树，核对 HEAD 和干净状态。若无仓库，先将 https://github.com/willmove/markion.git 克隆到新目录。保留原工作区和既有改动。在候选工作树阅读 AGENTS.md、docs/release-process.md、docs/testing/{README,human-runbook,codex-runbook}.md、相关用例和 docs/marknice-workspace-release-evidence.md。对照 v0.8.3 查看本次变化。
2. 按下文核对本次 main 推送对应的分支包。等待制品时可先进行源码检查。执行 `cargo metadata --no-deps --format-version 1 --locked`，核对 12 个成员、Cargo.lock 和 packager.toml 均为 0.9.0。运行 `cargo test --locked --bin markion table`。分支包尚不可用时可用 `cargo build --release --locked --bin markion` 做预检，记录二进制 SHA-256。包就绪后必须用对应制品另开一轮，优先验证 R01。
3. 执行 `python3 scripts/test-gpui-check.py`、`python3 scripts/check-gpui.py --fetch`、`cargo check --workspace --locked`、`cargo fmt --all -- --check`、`cargo clippy --workspace`、`cargo test --workspace --locked`、`cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace`、`openspec validate --all --strict --no-interactive` 和 `git diff --check`。有 pwsh 时运行 scripts/verify-examples.ps1 和适用的包验证脚本。使用仓库 Rust 工具链、Python 3.11+ 和 OpenSpec 1.13.0。记录版本、日志与忽略项。
4. 运行 python3 docs/testing/fixtures/prepare.py check，随后用同一脚本执行 prepare --output <全新run> 和 verify --run <run> --working。保留 fixture-manifest.json 哈希、release-report.md 和 results.csv。合成数据、隔离 profile、测试专用本地 Git 和 AI mock。先做 P01，核对实际配置写入路径，再按 D/E/R/W/X/G/A/P 展开适用 P0/P1。安装、覆盖、卸载只在专用测试账户或可还原 VM 做，缺环境则先解包检查。区分安装、解包和开发构建。每次关键编辑都独立构造预期，保存后用 prepare.py compare 比较全文，再一次 Undo、保存并比较基线。
5. 重点实测旧 stable_visual_inline 两值升级后的默认隐藏和“编辑时显示语法标记”开关持久化，标题起始处、拖选复制、真实输入法在正文和表格末格的组合与撤销、选区右键与块首菜单、读写往返与“从这里编辑”、窄窗、长文、未保存退出保护。用 07-exports.md 和混合图表验证内置 PDF 矢量图、分页与中文标签。内置 DOCX 启用图片嵌入，检查五类可编辑图、宽图横向页面和后文恢复纵向、图片与源码回退。将本目录下 mermaid-qa.md 复制到 run 内使用。按 X01、X03、X05、X06 分开记录桌面 Word、其他查看器、真实 DOCX 来源、默认浏览器、微信粘贴与打印 PDF。
6. 逐变体报告环境、包与哈希、用例、方法、实际操作/观察、证据路径和所有失败尝试。CLI、回放、截图不能代替真实输入。缺环境记 BLOCKED，未执行记 NOT_RUN。P0 失败立即保留最小复现并明确阻断。正式 P06/P07、签名升级和公开下载保留待测，不继承旧版例外。退出本次启动的实例，确认基线与用户环境未受影响。返回中文摘要及脱敏报告、CSV、日志与证据索引的本地路径，列出已测/失败/待测、缺少设备和下一步，不外发。

### 请优先独立复测 R01 表格光标

Windows 首轮发现 V090-R01-01，修复后已在 Windows 复测通过。请用本平台分支包在新 run 的 Visual 模式打开 03-tables.md，定位第一张表末行的右对齐单元格“最后一格”。先截图，在“后”和“一”之间单击，记录光标与文字的相对位置。输入半角 8，保存。独立预期仅把“最后一格”改成“最后8一格”。用 prepare.py compare 比较整份文件。一次撤销再保存，核对原件。新一轮改用方向键定位到同一位置，分别核对插入字节和光标绘制。也抽查左对齐、居中列及右侧内边距。按本机字形选点，不套用 Windows 坐标。记录缩放、字体、截图、完整差异和是否复现。

### 核对候选制品

用 `gh run view <运行编号> -R willmove/markion --json workflowName,event,headBranch,headSha,status,conclusion,jobs` 核对工作流 release、push、main、候选完整 SHA 和本平台作业。若未指定运行编号，用 `gh run list -R willmove/markion --workflow release.yml --event push --branch main --commit <完整SHA>` 查找。使用 `gh run download <运行编号> -R willmove/markion -n <制品名> -D <全新目录>` 下载，记录制品 ID、GitHub 摘要、包与程序 SHA-256。仅取本平台和架构的制品。旧运行 52884804970 使用 0.8.3 且缺少修复，不适用。若制品过期、作业失败或权限不足，说明原因并继续独立项。按包和源码构建分别留档，不能用源码预检代替成品验收。

## macOS 专项

- 识别实际硬件、系统构建号、显示缩放和翻译运行状态。Apple Silicon 取 markion-macos-arm64，Intel 取 markion-macos-x86_64。Rosetta 测试单列，不能覆盖实体 Intel。
- 用 shasum -a 256 核对 DMG、.app.tar.gz 和程序。hdiutil 只读挂载，ditto 复制 Markion.app 到全新测试目录，检查 lipo -archs、codesign --verify --deep --strict 和 codesign -dvv，验证归档实际内容并卸载磁盘映像。分支预期 ad-hoc。保留 Gatekeeper，禁止移除隔离属性。受阻则报告原提示。Developer ID、公证票据、正式 DMG 浏览器下载及 Finder 首启等正式包生成后再测。
- 仅在隔离测试环境启动，记录 HOME、XDG_CONFIG_HOME、XDG_CACHE_HOME 和实际日志目录。实测 Cmd/Option、系统拼音、表格末格、public.html、原生打开/保存面板、全屏和缩放。有桌面 Word 时按 X01 编辑图形、保存重开并核对页面方向。

## Linux 专项

- 报告发行版、uname -m、glibc、桌面、compositor、X11/Wayland、GPU/驱动及输入法。x86_64 取 markion-linux-x86_64，ARM64 取 markion-linux-aarch64。分别检查本架构 DEB、RPM、AppImage，x86_64 另验 Arch/Omarchy 的 .pkg.tar.zst。不同架构、发行版、显示后端和包格式独立记录。
- 先用 sha256sum、file、readelf 核对包和 ELF，检查 glibc 2.31 基线、依赖、启动器、.desktop、图标、示例和 MarkNice 资源。按脚本前提在匹配的隔离系统验证，不能在当前日常系统直接安装、替换驱动或更改服务。区分 AppImage 实际运行与仅解包。
- 为每个 run 指定独立 XDG_CONFIG_HOME、XDG_CACHE_HOME，核对日志、首帧非空白、文档参数、硬件与软件渲染回退、文件选择和取消、缩放与窗口边角、IBus/Fcitx 中文及韩文、剪贴板和粗斜体嵌套。无桌面时保留 CLI 结果，Xvfb 单独标注，不能替代真实 X11 或 Wayland 桌面。
