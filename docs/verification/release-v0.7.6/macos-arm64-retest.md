# Markion v0.7.6 macOS Apple Silicon 专项复测

> 此处记录本地构建。后续 [Windows 候选包复验](378644a/windows.md)和[跨平台发布进度](../release-v0.7.6-preflight.md)单独跟踪。

2026-12-16，Asia/Shanghai。**首轮发现的 3 个界面问题和 1 个 DOCX 结构问题均在本地构建上通过复测。** [原候选包](https://github.com/willmove/markion/actions/runs/49485293933) 来自 `ec21493`。后续提交 [5088339](https://github.com/willmove/markion/commit/5088339a9bad3ef3f5a11158874e879232351296) 已包含四项直接修复。本次以该提交为基础，补修了后台检查晚于保存冲突返回时仍可能丢失重做的问题。

## 实机与构建

- Apple M4，24 GiB，macOS 27.2.1（26B131）arm64，1920 × 1080，Microsoft Word 16.115.3。通过系统键鼠事件操作实际窗口，截屏核对，另用文件全量比对和 OOXML 解析验证结果。
- 使用 Rust 1.100.1 运行 `cargo build --release --locked`，用 cargo-packager 0.11.8 生成应用，使用 `hdiutil` 制作和校验临时 DMG。只读挂载后用 `ditto` 复制到临时 Applications，卸载映像，校验应用签名和资源。应用为本地临时签名，未公证。
- 独立 HOME、CFFIXED_USER_HOME、XDG 目录和临时目录。预置关闭自动保存与启动更新检查。全新会话启动后能编辑，正常退出码 0。日用安装的主程序测试前后摘要相同。日志提示缺少 JetBrains Mono 字体。

| 文件 | SHA-256 |
| --- | --- |
| 首轮 Markion_0.7.6_aarch64.dmg | `cffe24e4489714440a04cc121d521e265b55bba33d7af675c3a54267b20f11a9` |
| 复测 Markion_0.7.6_aarch64-local-retest.dmg | `1ff222cf6bdfc15b06285f91a2ea86d1730eaa954f5d5d1b763bde5e18e6dbd3` |
| 复测 Markion.app/Contents/MacOS/markion | `2e4813cb6f054fca9ee7d4b9881206e4a04d5a6ffc8bf255739e536400b77dbf` |

## 冲突与阅读位置

**MAC-076-01 通过。** 打开仅含 `Baseline` 和换行的文档，在行尾输入 `076`，从外部将原件改为 `EXTERNAL-NEW` 和换行。按 ⌘S 后分别在两份独立样本上取消冲突提示、选择 Save a Copy 后取消选址。按 ⌘Z，等待 5.1 秒，再按 ⇧⌘Z。首轮两条路径都自动载入外部文本，无法重做。本次均恢复为 `Baseline076`，再保存副本，两份副本各 12 字节，外部原件各 13 字节，逐字节匹配。

另用含中文、表情、组合字符及空行的文档修改首尾两处。外部改写后依次取消冲突提示、取消选址，局部撤销并重做，最后确认保存副本。退出后整文件比对通过。

| 文件 | 字节 | SHA-256 |
| --- | ---: | --- |
| Conflict.md，外部原件 | 56 | `56ef454eb978ab7f38b5b80fd34a6c68f42d904dfcd2eb0c26c97efc06875655` |
| Conflict-copy.md，本地编辑 | 57 | `936092c8f3f81d5f2ae5ed228fe1ce9e91a3c47b75360776fb3857f48404ed39` |

在 `5088339` 上，GPUI 测试 `late_unchanged_check_cannot_clear_a_save_conflict` 先保留一次“磁盘未变”的真实检查结果，等外部改写、保存冲突和取消结束后再投递。旧结果清除了冲突，撤销后下一轮检查把 `Baseline` 换成了 `EXTERNAL-NEW`。本次为每个标签记录保存冲突次数，手动保存或自动保存发现新冲突后丢弃较早的检查结果。该测试已通过，也验证了原件恢复原始内容后，新的检查仍能清除冲突。

**MAC-076-02 通过。** 打开 500 段的 Scroll.md，按 ⌘R 进入阅读模式。先滚至 0187，切到 Input 后返回。再滚至 0283，切到 Table 后返回。首轮两次都回到 0001，本次顶部分别保持在 0187、0283。原文 24,516 字节，退出后与输入一致。

## 内置 Word 导出

对三份导出文件的副本在 Word 中更新域并选择“更新整个目录”。另对原始 DOCX 校验 ZIP、XML、目录域、正文起点、脚注引用与定义、关系和内容类型。两份 Markdown 输入及三个供 Word 打开的副本均未改变。

**MAC-076-03 通过。** 选择 Built-in writer 和 Standard，开启目录、关闭独立封面。首轮两份文档都在首个正文标题前多出 YAML 标题。本次标题仍在文档属性中，正文从首个 Markdown 标题开始。打开 Report 封面复查，标题保留在封面和页眉。三份正文和目录均无 YAML 键值。

| 导出文件 | 更新后的完整目录 | 页底脚注 |
| --- | --- | --- |
| Builtin-NoCover.docx | 导出 QA、列表与结构、公式与图表 | 1 导出脚注。 |
| Builtin-076.docx（Report） | 导出 QA、列表与结构、公式与图表 | 1 导出脚注。 |
| Builtin-Two.docx | 双脚注验收、春季记录、秋季记录 | 1 东侧注释 EAST-01，内容终点甲。2 西侧注释 WEST-02，内容终点乙。 |

**MAC-076-04 通过。** TwoNotes.md 先引用 east 再引用 west，文末先定义 west 再定义 east。首轮 Word 显示正确，文件内引用顺序为 2、1。本次 `word/document.xml` 引用为 1、2，`word/footnotes.xml` 正数 ID 对应 1 东、2 西。与 Word 可见编号、注释全文和末尾标记一致。

## 自动检查和边界

- `cargo test --workspace --locked --no-fail-fast` 共 2,573 项通过，0 项失败，5 项忽略。首次运行有 6 项路径断言受 macOS 临时目录别名影响，复跑使用解析符号链接后的 TMPDIR。另修正一项快捷键测试，macOS 验证 Command，其他平台验证 Ctrl，产品快捷键未改。
- `cargo fmt --all -- --check` 通过，`cargo clippy --locked --workspace` 退出码 0，有警告。MarkNice 的 29 个打包文件通过 verify-bundle。
- 按 [CI 固定版本](../../../.github/workflows/quality.yml) 使用 OpenSpec 1.13.0 全量严格校验通过。本机 1.14.1 将长需求警告计为失败，单独校验原始 `5088339` 也有相同的 78 项失败。
- 只复测此次问题相关路径。首轮已通过的中文输入、表格粘贴和 MarkNice 浏览器 Word 导出本次未重跑。未在实机强制控制后台返回时序或触发自动保存冲突。未测 Intel、其他系统、正式签名包或更新链路。截图、样本、DOCX 和日志仅保存在本机。
