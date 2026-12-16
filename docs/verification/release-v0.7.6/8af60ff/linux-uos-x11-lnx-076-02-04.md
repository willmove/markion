# Markion v0.7.6 · UOS X11 脚注、候选窗和阅读链接复验

2026-12-16，**LNX-076-02、03 和 04 在 DEB 和 AppImage 上的 44 项复验全部通过。** 本轮 8af60ff 原始记录中另 10 项检查有 2 项记为 LNX-076-07（当时暂按 P0 阻断待查）；**后续跨工具包实机调查已确认 LNX-076-07 属本机 Fcitx5 + 搜狗系统正常行为并解除阻断，同时修复了排查中发现的 GPUI X11 XIM IC 泄露与焦点同步真实缺陷（见下文补充结论）。** 保留原始 8af60ff CSV 统计不变。[逐项结果](linux-uos-x11-lnx-076-02-04-results.csv) · [证据索引与 SHA-256](linux-uos-x11-lnx-076-02-04-evidence.json) · [原 OpenSpec 归档](../../../../openspec/changes/archive/2026-12-16-fix-linux-word-ime-and-preview-links/tasks.md) · [XIM 生命周期修复归档](../../../../openspec/changes/archive/2026-12-16-fix-x11-xim-focus-lifecycle/tasks.md)

| 本次实测 | 通过 | 失败 | 受阻 | 未执行 |
| --- | ---: | ---: | ---: | ---: |
| 私有根 DEB | 25 | 1 | 0 | 0 |
| FUSE AppImage | 27 | 1 | 0 | 0 |
| 合计 | 52 | 2 | 0 | 0 |

统计限于 CSV 的 54 条专项变体。OS_INPUT 44 通过、2 失败，CLI_CHECK 8 通过。核验 35 个实测进程，137 次全文字节比较中 135 次一致，2 次不符均为下述跨窗口用例。GPUI_TEST、原包对照、环境排查和 CI 另记，没有将其计作实机通过。保留 [030af93 原始 62 组记录](../030af93/linux-uos-x11.md) 及其他平台结论。

## LNX-076-07 · 未提交的拼音进入另一进程（已定性为 OS/IME 正常行为，解除阻断）

**原始 8af60ff 现场保留，后续实机归因已取消 Markion P0 阻断。** 本次新增发现，旧版亦可复现。两份文件均为合成空白 Markdown，各用独立进程和配置。

1. 先启动 B，再启动 A，两者均进入 Source。A 中用 Fcitx5 搜狗中文键入 `niha`，显示候选，等待约 850 ms，不选词。确认两文件均为 0 字节。
2. 通过 X11 激活 B，按 Enter、Ctrl+S。切回 A，按 Esc、Ctrl+S。
3. 原脚本预期 A 仍为空，B 只有换行 `0a`。实际 A 为空，B 写入 `6e 69 68 61`（`niha`）。切到 B 后先按 Esc 再按 Enter 的两次对照均只写入换行。

DEB、AppImage、原始 030af93 AppImage 和本地构建均出现相同行为。两个 xterm 406 窗口各运行 `cat` 时，B 按 Enter 后也显示了 `niha`。

现场位于 `{deb,image}-focus-{enter,cancel}-{A,B}/ev/`。查看 A 的 `before.png`、B 的 `focused.png` 和 `after.png`，以及 `second.expected`、`second.raw` 与两端的 `input.log`。对照位于 `base/focus-type-B`、`local/focus-type-B` 和 `xterm-B/ev/second.png`。

### 后续归因与真实 XIM 缺陷修复（2026-12-16）

在本机同一 UOS 25 X11 会话下查询 Fcitx5 生效配置并补做原生工具包交叉对照：

- **归因结论（非 Markion 缺陷）**：本机 Fcitx5 配置为 `ShareInputState = All`、`resetStateWhenFocusIn = No`、`XIM UseOnTheSpot = False`，搜狗引擎（`com.sogou.ime.ng.fcitx5.uos`）在焦点于可输入窗口间切换时保留全局未提交组合 `ni'ha`，且候选窗处于可见状态时按 `Enter` 的语义即为提交原始英文拼音 `niha`。同步骤下，**原生 GTK3（`fcitx5-frontend-gtk3` D-Bus，含 `focus-out` 显式调用 `reset_im_context()`）在 `windowactivate` / 鼠标点击 / `Alt+Tab` 三种切窗方式下、UOS 原生 Qt6（`deepin-terminal` / `fcitx5-frontend-qt6` D-Bus）以及 `xterm`（libX11 XIM）全部保持候选窗可见并在按 `Enter` 后写入 `niha`**。因此原用例预期 `0a` 属于未考虑宿主输入法可见候选态的误判，LNX-076-07 不作为 Markion 缺陷阻断发布；对应验收规范已同步补充至 `docs/testing/cases/editing.md`（E05）与执行指南。
- **排查发现并修复的真实缺陷（GPUI X11 XIM 生命周期）**：通过 `fcitx5 DebugInfo` 排查 8af60ff 发现，vendored GPUI 的 `X11Client` 在启动无焦点窗口时即创建 `ClientWindow = 0` 的无名 IC，每次 `FocusIn` 都重复调用 `create_ic`（造成 Fcitx5 中 IC 泄露，`Alt+Tab` 即可累积多个残余 `markion` IC）且从未调用 `set_focus`，`FocusOut` 也未调用 `unset_focus`（导致 A 失焦后仍停留在 `focus:1`，切到 B 时候选窗滞留 A 坐标或 `Alt+Tab` 落到 `(780, 1212)`）。
- **修复与实机复验**：已在 [fix-x11-xim-focus-lifecycle](../../../../openspec/changes/archive/2026-12-16-fix-x11-xim-focus-lifecycle/tasks.md) 修复 `XimHandler` 与 `X11Client`（延迟到真实窗口获焦后创建单个 IC、跨 `FocusIn`/`FocusOut` 复用 IC、按 `ResetIc → UnsetIcFocus` 与 `SetIcValues(SpotLocation) → SetIcFocus` 同步焦点、切窗/关窗 `DestroyIc`），新增 6 项 `gpui_platform_linux` 单元测试（共 71 项全过）。本机 UOS 25 X11 本地构建复验确认：经历多轮 `windowactivate`、鼠标点击和 `Alt+Tab` 后每进程严格维持 1 个同 UUID 的 `markion` IC（0 泄露，退出后清零），切窗即时完成 `focus:0`/`focus:1` 切换且候选窗立即跟随到 B 光标（`(92, 263) → (832, 263)`，`Alt+Tab` 不再落到底部 `(780, 1212)`），`GTK3 → Markion` 焦点对称，E05 Visual/Source 中文提交、单步撤销、重做与 `Esc` 取消全部逐字节通过。

## 三项修复的实机结果

### LNX-076-02 · X01 重复脚注

两包均通过 Ctrl+Shift+D 和系统另存为对话框，用内置后端导出原始 376 字节 `Report-076.md` 的普通版与封面版。四份源文保持不变。每份单独记录操作、XML 和 Writer 渲染结果。

- `word/document.xml` 仅包含原生引用 1、2。第二次引用乙使用 NOTEREF 指向首个标记的书签 `_MarkionNote1`，缓存上标为 1。标题与脚注书签 ID 无冲突，普通上标 2 保留。`word/footnotes.xml` 的正文注释按乙、甲排列，关系与内容类型完整。
- LibreOfficeDev 26.8.0.0.alpha0 无界面渲染，Poppler 26.05.0 转图并检查。两包共 10 页，对应页面像素图哈希相同。普通版 2 页，封面版 3 页。文档属性为 YAML 标题，独立封面含作者。目录单独成页，正文有两级标题、表格、图片和公式，引用显示 **1、1、2**，页底只有两条注释。目录页码仍是未更新域的占位符，本机未验证 Microsoft Word 交互刷新域。

### LNX-076-03 · E05 X11 候选窗

旧包的面板位于屏幕坐标 (780, 1212)，远离客户区。新包在首个按键转交 XIM 前提供当前插入点。通过 XTEST 逐键输入，独立读取候选窗几何信息，截图比较左上角和最近的光标像素。两包系统 Vulkan 和 AppImage 软件 Vulkan 的段落结果相同。

| 状态 | 候选窗左上角，屏幕像素 | 距光标，像素 |
| --- | --- | ---: |
| Visual Edit 首键、拼音停顿后 | (278, 153) | 1 |
| 提交「你好」后再次组合 | (313, 153) | 1 |
| Source 行尾 | (135, 151) | 2 |
| Source 换行后 | (100, 178) | 1 |

两模式的段落均停顿超过 5 秒，分别用空格和数字 1 选词。代码和空表格单元格停顿超过 4 秒，提交后 100 字节，一次撤销回到 94 字节，重做和取消均符合预期。粗体边界另查定位与取消。实测距离均为 1–2 像素。跨进程切焦点另见 LNX-076-07。

### LNX-076-04 · P02 阅读链接首次点击

两包各复制完整 146 个样例文件到中文空格路径。每包均检查按住 100 ms 的对照，以及 XTEST 按下、松开间无额外延时的首次点击。直接打开和文件树打开 `10-daily-note.md` 后，点击「模板目录」激活同目录 `README.md`，首标题为「Markion 样例与模板」。父目录同名文件和小写文件没有被误选。修改标题、保存、关闭并从文件树重开后结果相同。

未保存索引保持编辑内容，保存前磁盘不变，保存及撤销后分别为 3,561 和 3,560 字节。拖选文字不跳转，随后单击可以打开。仅保留小写 `readme.md` 时，首次点击即显示 `Open failed: No such file or directory (os error 2)`，模板仍为活动文件，两包状态栏截图相同。未观察到系统编辑器接管。另用 GPUI 测试在同一次窗口更新内连续派发两个事件，旧实现失败，修复后通过。

## 产物、环境与边界

基于干净且与远端同步的 `e9950ca`，修复提交 `8af60ffda8772ca98efdc7f1bc47d5d9d8d5af15`。[main 构建 49732187785](https://github.com/willmove/markion/actions/runs/49732187785) · [Linux 归档 16969238454](https://github.com/willmove/markion/actions/runs/49732187785/artifacts/16969238454)。已核对归档对应提交与服务端摘要。两包程序哈希不同，均独立操作。

| 对象 | SHA-256 |
| --- | --- |
| Linux ZIP | `3b4e0f9f9e19da7f29b79fb94f83a05cdda7a62c91bef4dd59dd6482ce6e5d4e` |
| DEB | `a649bd4da7473540eb77d1fb99ea528d71d3c73137b91d58bf151350013a4a8c` |
| DEB 进程 | `fe1c4636ed0f88cbf1ecea282a3fbe8f88d407eaf6fd740471ad9dec0173373b` |
| AppImage | `6f5f02e31358e90e675c3fe989c7302e16c49e5002522cf45a42dfda8f3b6d68` |
| FUSE 挂载进程 | `f365801f3aae2b78fb390560bc195d3c4f0aea3a8a7fc6159f23523538ab91fe` |
| RPM，仅静态核对 | `d2eceb5e8803aaa3d6ae3dc0569b53ca0efd3a93e1fccf3e4e0179fd99c7617e` |
| pacman，仅静态核对 | `ff8bb741dd17a5859a9510370e39c872d9fddaf431694f7cc1dbb8ff77cca2d9` |

- 宿主 UOS Desktop 25 Professional x86_64，内核 6.18.57-061857-generic。玲珑 Deepin 25 运行时连接真实 DDE、KWin 6.1.38、Xorg 21.1.16 的 X11 :0。屏幕 2560 × 1440，缩放 125%。AMD Radeon 890M，amdgpu、RADV GFX1150。Fcitx5 5.1.12、搜狗 10.0.10.0、XIM，xdotool/XTEST。
- 各实例独立 HOME、XDG 配置、缓存、数据和临时目录，进程仅有回环网络。DEB 用私有 dpkg 数据库及根目录安装，235 个清单文件校验通过。卸载后程序、入口和资源移除，962 个测试配置与文档文件哈希不变。未操作日常安装。AppImage 由 FUSE 挂载。初次导出在映射为 UID 0 的命名空间中未获桌面总线响应，未生成文件。保留 UID 1000 重跑后系统对话框可用，计入成功复验，排查日志另存。
- 四格式 231 个资源逐个匹配提交。DEB 与 AppImage 的桌面入口和图标一致。两包各核验 333 个样例相对目标，复测 LNX-076-01 的 11 字节样本和 1,011 字节原文，编辑、保存和撤销均通过。AppImage 另仅对测试进程指定无效 ICD 路径，确认包内 lavapipe 重启和 llvmpipe 日志，没有改动系统驱动。
- 源码验证在独立 XDG 目录下通过 2,589 项，另跑 5 项默认忽略测试和 65 项 Linux 平台库测试均通过。一次未指定 XDG 覆盖目录的复跑有 4 项图片测试失败，独立目录完整复跑与单独重跑这 4 项均通过。保留两次日志，未认定具体原因。格式、Clippy、MarkNice 29 个文件核验通过，Clippy 仍有警告。62 组模板、14 页文档、合成素材、归档后 130 项 OpenSpec 严格校验及 Git 空白检查通过。
- 修复提交的 [quality 49732187780](https://github.com/willmove/markion/actions/runs/49732187780) 及分支打包均成功。CI 的无 GPU、无系统 Vulkan 驱动冒烟测试单独通过。签名、发布和 OSS 作业跳过。
- 本机证据根为 `~/Downloads/Markion-0.7.6-LNX-076-02-04-x0Wh1wav/`。按 CSV 的相对目录查找事件、截图、进程和字节对照，`rendered/` 存放 Writer 输出及逐页图。首次失败与重试见 `diagnostics/`、`image-dialog-user.log` 和 `image-user-qa.log`。

本次没有替换原始候选或执行发布动作。三项原问题在此环境无需重复手测。真实 Wayland、IBus 与韩文输入、RPM 和 Arch/Omarchy 原生安装、Microsoft Word 交互与其他平台仍按原矩阵待验。最终标签产物 P06/P07 待执行。
