# Markion v0.7.6 签名候选实机验收 · macOS arm64 · 030af93

> 后续进展见 [M4 本地修复复验](../macos-arm64-05-10.md)。MAC-076-05 至 10 已通过该专项。下文保留原签名包当时的结论和统计。

2026-12-16 11:19–12:03，Asia/Shanghai。**暂停发布。** Apple M4 上的签名包通过身份与系统分发检查，六项历史问题在本轮指定路径均通过。另有四项 P0、两项 P1，涉及进程崩溃、后台文件误写、CRLF 损坏、Word 粗体丢失、浏览器导出内容缺失和查找状态过期。没有获批例外。发现 P0 后停止普通发布准备，仅继续隔离验收、复现和留证。

[发布进度](../../release-v0.7.6-preflight.md) · [逐项结果](macos-arm64-results.csv) · [62 组覆盖和剩余分支](macos-arm64-coverage.csv) · [证据索引](macos-arm64-evidence.json) · [候选清单](candidate-packages.json) · [上轮 Mac](../macos-arm64-retest.md) · [本轮 Windows](windows.md) · [验收规则](../../../testing/README.md) · [两项修复归档](../../../../openspec/changes/archive/2026-12-16-fix-word-selection-and-relative-links/tasks.md)

## 结果口径

| 范围 | PASS | FAIL | BLOCKED | NOT_RUN |
| --- | ---: | ---: | ---: | ---: |
| 全部登记行 | 294 | 18 | 33 | 117 |
| P0 用例行 | 157 | 16 | 19 | 71 |
| P1 用例行 | 137 | 2 | 14 | 46 |
| OS_INPUT | 280 | 15 | 27 | 0 |
| CLI_CHECK | 13 | 3 | 2 | 0 |
| GPUI_TEST | 1 | 0 | 0 | 0 |
| HUMAN | 0 | 0 | 4 | 0 |
| CALLBACK_REPLAY | 0 | 0 | 0 | 0 |

462 行包含独立操作、重复复现、定位受阻和计划分支。未执行的 117 行不指定方法，其中 115 行属于候选阶段，另两行是最终标签 P06/P07。剩余分支按场景登记，未穷举所有组合。**62 组中 6 组有失败，54 组部分覆盖，2 组未执行。** 不以触达 60 组表示完整通过。按 [用例模板](../../../testing/templates/results.csv) 保留优先级，R07 崩溃行升级为 P0。E13 组按 P0 统计，实际发现限于显示，缺陷定为 P1。18 条失败归并为下文六项缺陷。

先验 P01，随后按 D、E、R、W、X、G、A、P 执行，再回到高风险分支补测。Swift 工具用 CGEvent 发送真实系统键鼠事件，查看候选窗口、系统面板及外部应用，核对 PID、磁盘、会话和屏幕。一次文本提交与逐键事件分开。命令行启动、包检查、XML 和仓库测试单列。没有人工手持鼠标通过记录。

## 构建、环境和隔离

| 项目 | 实测 |
| --- | --- |
| 候选 | [main 的 030af9347875642bb7309cebac84371dca87a8d9](https://github.com/willmove/markion/commit/030af9347875642bb7309cebac84371dca87a8d9)，[release.yml 手动签名运行 49703764859](https://github.com/willmove/markion/actions/runs/49703764859)，release profile，[arm64 归档 16955923572](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16955923572) |
| 工作树 | 开始时 main 与 origin/main 均为 `c6d2fbbeed957c8b88eaa809fa623ae25e94efe8`，比候选仅多验收文档。初始 diff、状态及未跟踪清单为空。上一稳定版 v0.7.5，尚无最终标签映射 |
| M4-DMG | Mac mini Mac16,10，Apple M4，24 GiB，arm64，macOS 27.2.1 (26B131)，Darwin 27.2，Metal 4。两屏均为 1920×1080、60 Hz、普通像素密度。窗口 1180×760，缩小到 911×619，全屏 1920×1080 |
| 输入和查看器 | ABC、系统简体拼音 `com.apple.inputmethod.SCIM.ITABC`，Safari 27.2，Microsoft Word 16.115.3、Excel 16.115.2，WPS 12.1.29181，预览 11。未安装 Writer、Pandoc、XeLaTeX、pwsh |
| 执行工具 | Codex、Swift 6.4.4、Python 3.15.0、Git 2.54.0 (Apple Git-157)、gh 2.102.0、Rust 1.100.1、OpenSpec 1.13.0 |

| 文件 | 字节或身份 | SHA-256 |
| --- | --- | --- |
| Safari 下载 ZIP，gh 独立复核 | 58,678,184 | `6462308ef1ca8ec7bc48069ed7f84baa5b0e8e77381054a77545740f43487689` |
| `Markion_0.7.6_aarch64.dmg` | 29,502,608 | `d8d88fa43bf5cfc87205d1b42440d2130ea06d26c95e27847eec361ef10d9c3e` |
| `Markion_0.7.6_aarch64.app.tar.gz` | 29,421,086 | `8dc2ef435880070beeb370c2a4950bdb5b3a06f00839ad5fe7ebcd66b1d11312` |
| 安装后实际主程序，与更新归档内一致 | Mach-O thin arm64，`0x100000c` | `7854343c3cf30d3c31f0d8eccf2861948142dfbc7329e0b8b7029c9971b3abff` |
| `resources.json` | 233 个文件的相对路径与摘要 | `f9d494339f0adbb0d46a2349ecb929fd5274306d676ea070f60a6a2b0baff96b` |
| `fixture-manifest.json` | [prepare.py](../../../testing/fixtures/prepare.py) 生成，28,004 字节 | `ed19e977d4f540a1ff60f4f32149985bf6a59bc2edea6f88db46a7708b886ab2` |

**安装和首启。** Safari 允许 GitHub 下载，默认自动解包，第二次在展开前保留 ZIP。Finder 从挂载的 DMG 复制到 `$QA/Applications/Markion.app`，卸载卷。`$QA` 为仓库下 `target/tmp/release-qa/mac-030af93`。实际路径为 `$QA/Applications/Markion.app/Contents/MacOS/markion`，首启 PID 76961，重启 97049，记录 86 次进程身份校验。Bundle ID `dev.markion.app`，版本 0.7.6，构建号 20261216.024639。卷、安装副本及更新归档内的 Resources 一致，231 个 assets 文件逐个核对。最后重新验证安装签名和资源。

`hdiutil verify`、[分发检查脚本](../../../../scripts/verify-macos-release.sh)、`codesign`、`stapler validate` 和 `spctl` 通过。Developer ID Application 团队 MY2Y7T53XG，应用时间戳 10:46:41，启用 hardened runtime，DMG 和 app 均已装订，系统均判定 Notarized Developer ID。Gatekeeper 开启，quarantine 的 DMG 标志为 `0083`，应用首启前 `0183`，通过后 `01c3`。没有移除属性或降低系统安全设置。

为注入每进程隔离目录，首次由 `open -n --env` 交给 LaunchServices，系统提示来自 Safari，确认打开后可编辑。**Finder 安装已测，Finder 直接双击首启仍受阻。** 大纲偏好和合成笔记重启恢复。Info.plist 声明 md、markdown、mdown 的 Editor/Alternate，指定候选路径的系统打开请求成功。默认处理程序为 Xcode，未改关联。

**数据边界。** 工作目录位于仓库外的独立临时根，归档副本在 `$QA/native/`。按场景隔离 HOME、CFFIXED_USER_HOME、XDG_CONFIG_HOME、XDG_CACHE_HOME、XDG_DATA_HOME、TMPDIR。每个场景的实际配置在 `profile/config/markion`，恢复在 `profile/cache/markion/recovery`，日志在 `home/Library/Logs/Markion` 和 `evidence/`。关闭启动检查，自动保存只在指定分支开启。仅用合成文档、包内样例副本、本地 Git bare remote、回环上传替身和无密钥 AI mock。只中断已校验路径、PID 和隔离目录的候选进程。

日用 `/Applications/Markion.app` v0.7.4 主程序前后 SHA-256 均为 `5dc86591b4c3a58fc91d50060d94961d918ffa371a7bda95fa22a2b026d85c45`。未打开日用文档。日常配置文件的大小与修改时间、缓存和日志元数据未见变化。首启前仓库测试期间，两个空目录 `ai`、`image-operation-recovery` 的修改时间变化。共享 `~/Library/Preferences/dev.markion.app.plist` 的元数据也有变化，最终仅见五个系统面板偏好键，包含上次选址和扩展名显示状态，未回写或重置。跨应用测试后已恢复原剪贴板。测试包、浏览器下载件和合成证据留在本机。

## 六项专项复验

| 编号 | 结论与证据 |
| --- | --- |
| WIN-076-04 · E02 | **通过。** Visual Edit 与 Source × LF、CRLF、无末尾换行 × 从标题段切入、光标已在本段、先单击相同位置，共 18 个主组合。双击 hello，一次提交 HELLO，保存后分别为 310、321、309 字节。18 次整文件与独立预期匹配，18 次单次撤销再保存与原文件匹配，没有残留后缀 |
| WIN-076-05 · P02 | **通过。** 两套各 146 个文件的完整副本。直接打开和文件树打开 `10-daily-note.md`，Read 点击「模板目录」均进入本目录 `README.md`，首标题「Markion 样例与模板」。会话路径和唯一标签核验通过，缺失目标首次点击两次独立复现均有提示 |
| MAC-076-01 · D04 | **通过。** 分别取消冲突提示、取消保存副本选址，撤销后等待 5.2 秒再重做并另存。原件 `EXTERNAL-NEW\n` 13 字节不变，副本 `Baseline076\n` 12 字节。中文、emoji、组合字符和两处编辑对应 53 字节副本。静默自动保存冲突有快照，重做后保留完整编辑。见 `D04-c1/c2/c3/c7` |
| MAC-076-02 · E01 | **通过。** 500 段、25,892 字节长文在阅读模式滚动，切 Input 再返回，继续滚动切 Table 再返回。首个可见段分别保持 0232、0361，垂直位置和文件无异常。另有 D06 三模式双长文历史检查 |
| MAC-076-03 · X01 | **通过。** 标准无封面 DOCX 的 YAML 标题 `Export QA 中文` 或 `META-076` 写入属性，正文和目录从 Markdown 标题开始。Report 封面和页眉保留元数据标题，正文仍从「导出 QA」开始。Word 用副本更新整个目录，核对三份输出 |
| MAC-076-04 · X01 | **通过。** `Two.md` 先引用 east、后引用 west，定义反序。XML 引用 ID 为 1、2，注释分别含 EAST-01 和 WEST-02，Word 和 WPS 均按东一西二显示，中文结尾完整。见 JSON 的 `xml`、`outputs` 和 `Two-`、`X01-wps` 截图 |

**选区边界。** 两模式另测双击按住时移动 1×1 点、三击整段、主动拖动 86 点、反向选区、Shift 点击、Option 词键。轻微移动后替换和一次撤销仍匹配。逐键 Shift 输入 HELLO 后首次撤销留下 H，第二次才回到 hello。该分组与一次提交分开记录。另见 MAC-076-09 的 CRLF 行尾插入失败。

**链接边界。** 中文空格路径和另一目录同名索引分别定位正确。中文副本编辑、撤销、重做为 1123→1126→1123→1126 字节，重开后两条入口仍有效。索引有未保存前缀 076 时再跟随，原标签保留修改，盘上保持 3560 字节，保存为 3563，撤销回 3560。从索引进入第五篇指南可见相对图片，返回未重复开标签。内置英文 Daily note 进入 Markion Examples and Templates，首次保存弹出选址，取消后可回中文副本。

两份单独缺少根索引的副本分别在 PID 10992、11040 打开。第一次点击后约 240 ms 截图均有 `Open failed: No such file or directory (os error 2)`，会话仍指向日记，未创建索引。窗口、会话和监测期常规应用启动日志未见跳转外部编辑器。`P02-missing` 和 `P02-absent` 各保留点击前后截图、源文件及会话。原安装资源未变。

## 新缺陷与复现

以下均为本候选的实测现象。编号延续上轮 Mac 记录，修复需另走 OpenSpec。未改产品代码。

### MAC-076-05 · P0 · E06 · Word 粘贴丢失粗体

在 Word 打开合成 `synthetic.docx`，全选复制到空白 Markdown，在 Visual Edit、Source 各粘贴并保存。Word XML 有 `w:b`，剪贴板 `public.html` 含 `<b style='mso-bidi-font-weight:normal'>bold</b>`。预期 `Alpha **bold**`，实际 `Alpha bold`，两次均为 75 字节，预期 79。纯文本和表格仍在，撤销均恢复空文件。直接导入该 DOCX 保留粗体。证据为 `E06-word2.html`、`word-types.log` 和两份 `E06-word*.raw`。

### MAC-076-06 · P0 · R07 · 打开引用定义与未闭合围栏的文档崩溃

原样打开 `04-rendering.md`，已有窗口 PID 1874 与全新目录单文件启动 PID 3167 均退出。预期异常结构保留为可编辑源码。主线程在 `src/visual.rs:3302:31` 报 `end byte index 1019 is out of bounds for string of length 1011`。下列 18 字节最小样本保留最后一个 LF，独立启动同样报 26 超过 18。

````text
[x]: y

```text
x
````

仅未闭合围栏可打开，原样本副本补结束围栏后 1015 字节也可打开。未见原件改写。保留 `crash` 中三份 stderr 摘要、最小样本和 `markion-2026-12-16-113237.ips`、`113257.ips`、`113325.ips` 对应的三个系统报告。打开请求由命令行发出，崩溃来自实际安装的候选进程。

### MAC-076-07 · P0 · X04 · 导入系统面板的粘贴写入后台文档

打开 `Base.md`，正文 `Baseline\n`。启用 1 秒静默自动保存，文件菜单进入 Word 导入，⌘⇧G 打开“前往文件夹”，确认输入框与选区可见后按 ⌘V 粘贴 QA076，等待 1.7 秒并取消。预期输入只进系统面板，原件保持 9 字节。实际后台变成 `QA076Baseline\n`，14 字节已落盘。另两次分别取消导入报告和选取面板，也看到后台文档改变。撤销可还原，取消本身无法保护原件。普通 ⌘O 对照未观察到同样现象。见 `X04-modal-before/after`、`X04-min`、`X04-auto.raw`、`X04-under` 和 `X04-post`。

### MAC-076-08 · P1 · X05 · 浏览器 HTML 和 PDF 缺脚注正文

用 `07-exports.md` 的等字节副本进入发布与导出，在 Safari 的 MarkNice 预览、另存 HTML 和系统打印另存两页 PDF 中检查。预期元数据与正文分离并保留脚注全文。实际显示 title、author 原文和 `^one`，缺「导出脚注」。Word、WPS 打开浏览器导出的 DOCX 均有脚注。见 `out/web.html`、`out/QA076-Web.pdf`、`X05-pdf.txt`、`X05-html-end`。此项与内置 DOCX 的两项历史复验分开。

### MAC-076-09 · P0 · D09 · 点击行尾空白后插入拆开 CRLF

用 6 字节 `A\r\nB\r\n`。在 Source 和 Visual Edit 分别单击第一行文字右侧空白，ABC 下单按 x，⌘S。预期 `Ax\r\nB\r\n`，实际 `A\rx\nB\r\n`，十六进制 `41 0d 78 0a 42 0d 0a`。一次提交 076 也在 CR 和 LF 之间插入。另在 Source 打开 `line-endings/crlf.md`，点击最后一段行尾外侧输入 076，尾部为 `0d 30 37 36 0a`。五次均可单次撤销还原。Visual 的长样本最后一段、LF 和无末尾换行对照正常。见 `D09-min-{src,visual}-{key,last}`、`D09-crlf-src-last` 及对应撤销记录。

### MAC-076-10 · P1 · E13 · 切换后查找计数过期

先在 `First.md` 查找 `needle`，一行内三处，再 Ctrl+Tab 切到没有匹配的 `Other.md`。预期查找面板和状态栏都显示零处。等待 2.2 秒后面板显示 No matches，底部仍为 3 matches，重新查找才一致。密集单行与大文档切回短文档时还见到旧的 10000 计数。未观察到错误替换或磁盘改写。见 `E13-back3`、`E13-back3-search` 和 `E13-*-back`。

## 其他实测与边界

| 范围 | 主要实测 |
| --- | --- |
| D 数据安全 | 中文空格路径、另存副本、取消及确认覆盖。文件 0444 和父目录 0555，确认当前账户不可写，保存提示权限错误并保持 dirty，恢复权限后写入和撤销均匹配。两标签自动保存，保存、放弃和退出取消。100、300 KiB 两长文在三种编辑模式各切换十轮，独立历史匹配 |
| D 恢复 | 1 秒非静默快照，核实写出后只中断隔离 PID。命名、未命名、外部新内容和路径删除均恢复正文，另存未重建已删原件。逐项、全部、坏项、恢复后再中断、显式丢弃及重启分别检查。选择全部恢复后坏项仍保留 |
| E 输入 | Ctrl+Space 切系统拼音，nihao 候选停留至少 4 秒，Visual、Source、表格和代码块均提交「你好」，逐一验证撤销、重做与 Esc。Safari 的 public.html，Excel 的 3×2 数据和纯文本 TSV，Preview 图片，Word 见失败。列表、任务、引用在 LF、CRLF 和 EOF 续写并撤销。正则捕获的当前及全部替换、只读限制和非法表达式均单列 |
| R 表格和渲染 | 从第二表切入第一表菜单。对合成矩阵中间单元格 e，逐一执行行 7 项、列 10 项，保存后比较全部单元格和对齐标记，每次一次撤销恢复 76 字节。另测末格 Tab、Excel 单元格粘贴、公式、图表、图片和代码编辑。闭合围栏对照不能抵消 R07 崩溃 |
| W 工作区 | 文件树复制、外部创建改名删除刷新、20 个长文件名溢出、键盘切换及 PNG 只读。直接系统打开 PNG 未确认进入图片标签，树内打开另记 |
| X 互操作 | 七种内置导出取消及写入，Safari、Word、WPS、Preview 实际打开相关格式。DOCX 验 ZIP CRC、XML、关系、内容类型、标题与脚注。内置 PDF、PNG、JPEG 中图表为 Mermaid 源码，生成通过范围限于文件和记录的内容，不判图形保真。LaTeX 只验源码。Pandoc 缺失时验证内置回退。图片本地脚本成功、非零退出、多 URL 和超时 |
| G、A | 本地双端推送、拉取、文本冲突、进程中断恢复、历史比较和撤销。AI 仅用本地无密钥 mock，验证工具能力、中文会话、停止、移除选区、润色审阅和应用、限定目录提案、移动与恢复 |
| P 平台 | 八种语言、十四个内置主题和 Typewriter 自定义主题逐一切换，Ink 重启保留。点绿色按钮进出全屏、缩放窗口、最小化和重新打开。两屏同为普通密度，未把窗口大小当作 Retina 或其他显示缩放 |

**P05。** 没有并行编译。依次打开混合文档，Source 输入、保存、撤销、滚动、查找后整文件匹配。进程 RSS（KiB）从空闲 109456 到 100、300、600、1024 KiB 四档的 186464、298032、461584、903408。另一独立文档连续逐键输入 1000 个字母，每 100 键保存和全量核对，10 次匹配。一次撤销回到 4 字节，重做 1004 字节。10 个批次耗时按最近秩 p50 为 4924.78 ms，p95 为 4994.86 ms，含主动按键间隔、保存及比较，不能据此推断单键延迟。关掉五个文档约 1.2 秒后 RSS 722608 KiB，需长时跟踪及同机旧版对照才能判断内存趋势。

## 证据复核和门禁

- 本机 `$QA/native/run/evidence/` 保留截图、输入记录、完整文件、预期和对比日志。`$QA/native/` 下分场景存放复现文件、输出及日志。`$QA/` 下另有归档、安装、验签和门禁日志。该目录位于忽略的 target 中，清理构建目录会影响留证。Git 仅收录脱敏索引和验收记录。
- CSV 中 `evidence` 对应 JSON 的 `refs`。普通值按前缀匹配 `files` 相对路径或 `checks[].id`，`@` 指向对应顶层对象。`processes` 使用已核验的统一程序路径和哈希，配置根相对 `native/`。`checks` 为 357 次自动整文件比较，含定位失败和反例，不能按布尔值直接统计用例。独立截图、XML、矩阵和内容检查另计。
- 定位受阻的原始尝试保留在 BLOCKED，包括 D04 首次点错覆盖、D07 两次选址偏差、D09 的 ⌘↓ 和段落点击位置、E05 首次用输入源接口未出现候选。后续用独立目录、核实后的目标、实际控件坐标或系统输入源快捷键复验。D07 外部变动分支首份副本名含冒号，第二份实际为 `Recovered.md.md`，两份 25 字节正文及原件均另行核对。
- 缺少 pwsh，未宣称运行两个 PowerShell 脚本。分别运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --locked`（退出 0，有警告）、`cargo test --workspace --locked --no-fail-fast`。首次 TMPDIR 在仓库内，3 项 Git 上下文断言失败。改用仓库外独立临时目录后 2577 通过、0 失败、5 忽略。两项 DOCX 和一项 PDF 依赖 Pandoc 等工具，两项依赖外网。测试名见 `gates`。`late_unchanged_check_cannot_clear_a_save_conflict` 另记 GPUI_TEST。
- `cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace` 验证 29 个文件。`openspec validate --all --strict --no-interactive` 通过 130 项。另按清单比较安装资源及八套语言文件。`prepare.py check` 检查 62 组和 14 页，`prepare.py verify --run` 验证基线身份。以上自动化不替代候选程序的原生操作。

## 发布前剩余工作

**仅需人工或额外环境介入的部分**

1. 在可还原的独立 macOS 账户或 VM 从 Safari 下载，Finder 直接双击首启，复核系统提示、默认文件关联、覆盖安装、v0.7.5 数据保留、卸载和隔离断网样例。提供真实 Intel Mac 单独验收 x64，不能复用 M4 结论。
2. 在 Retina 和其他真实缩放档位，用实体鼠标及可用触控板复核双击、拖动、缺失链接首次点击、窗口和浮层。保留实际设备和缩放记录。
3. 提供隔离的微信接收环境、Writer、符合资格的各生产者合成语料及工具依赖。Pandoc、XeLaTeX、PicGo 和同机旧版对照缺失时保留 BLOCKED。不需要真实笔记、云密钥或远程发布权限。

**工程复验仍需继续。** 上述人工事项之外，先为六项缺陷另立 OpenSpec 修复并复测。按覆盖表逐行补齐剩余 D/E/R/W/X/G/A/P 分支，尤其自动保存冲突交叉、编辑边界、导入资源、同步中断和 AI 失效目标。没有豁免。P06、P07 保持 NOT_RUN，待最终签名标签包及公开元数据可用后另验。本轮未改版本、创建标签、发布 Release、投送更新或上传 OSS。
