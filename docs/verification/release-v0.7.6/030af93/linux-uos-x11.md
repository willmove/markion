# Markion v0.7.6 Linux 候选包验收 · UOS 25 / X11

2026-12-16，Asia/Shanghai。**暂停发布。** DEB 和 AppImage 在默认可视化编辑模式打开同一份合成文档均崩溃。11 字节即可复现。没有发布例外，也没有修改产品、打标签、推送更新或上传 OSS。

[发布进度](../../release-v0.7.6-preflight.md) · [逐变体记录](linux-uos-x11-results.csv) · [62 组进度](linux-uos-x11-coverage.csv) · [可核对证据](linux-uos-x11-evidence.json) · [包清单](candidate-packages.json) · [Windows 同轮记录](windows.md) · [验收标准](../../../testing/README.md)

| 统计口径 | 通过 | 失败 | 受阻 | 未执行 |
| --- | ---: | ---: | ---: | ---: |
| 374 条已登记检查、尝试和待办范围 | 167 | 13 | 32 | 162 |
| 62 组，按失败、部分覆盖、受阻、未执行归类 | 0 组全部通过，21 组部分覆盖 | 4 组有失败 | 4 组受阻且无通过 | 33 组未执行 |

通过项为 132 条 OS_INPUT、35 条 CLI_CHECK。0 条 HUMAN、CALLBACK_REPLAY 或 GPUI_TEST。没有 SKIP 或 N/A。相同操作可以验证多个断言，待办有按分支合并的行，不能据此计算完整通过率。失败行包含复现次数。崩溃缩减过程的 26 次启动及对照单列在 JSON 的 `reproductions`，只把关键路径计入 CSV。P06/P07 保持 NOT_RUN。

## 阻断发布的崩溃

**LNX-076-01 · P0 · R05 / R07 共用素材。** [原始文件](../../../testing/fixtures/sources/04-rendering.md)来自 prepare.py，工作副本、基线和仓库原件均为 1,011 字节，SHA-256 为 `b74b5191f84280bf74cfb572b2fbaee72d2cc8fe73ecae8d7adc1416fc014063`。首次 DEB 进程 2363088 打开后立即退出，未及切换阅读模式。随即停止常规验收，只复现、保全证据和清理隔离环境。用例表按崩溃提升到 P0。

1. 在全新合成目录写入下面三行，UTF-8、LF，最后的 x 后**不加换行**。SHA-256 为 `2291f0faf82e35e0bf41cb85ce28fbfb8413fd1ac710110f54a0f59946a58417`。
2. 用候选包及新配置直接打开此文件，或先打开同目录干净的 A.md，再从文件树单击含此内容的 B.md。无需编辑。
3. 预期正常打开并保留可编辑的未闭合代码块。实际为主线程在 [src/visual.rs 第 3302 行](../../../../src/visual.rs#L3302) 以超出来源字符串长度的范围取切片。未断言上游范围如何产生。

~~~~markdown
[^a]:
```
x
~~~~

| 路径 | PID | 结果 |
| --- | --- | --- |
| 原始文件，DEB / AppImage | 2363230 / 2363298 | 访问结束字节 1019，长度 1011，两个进程退出码 101 |
| 11 字节，DEB / AppImage | 2365021 / 2364658 | 访问结束字节 19，长度 11，两个进程退出码 101 |
| DEB 文件树 | 2365109 | 同一 panic，窗口与进程消失，A、B 原件未改变 |
| DEB 对照 | 2364725 / 2364799 / 2364947 | 为最小样本补闭合围栏、移除脚注定义、去掉围栏正文，分别正常显示并主动关闭 |

首发日志为 `graphics/stderr`，复现日志为 `panic-{deb,image}-{full,minimal}/stderr` 和 `repro-tree/stderr`，对应摘要及现场见 JSON。关闭原始素材的末尾围栏也能正常打开。未观察到文件损坏。进程退出可能危及同窗口的未保存编辑，未使用真实笔记测试。建议先通过单独的 OpenSpec 变更修复，再重跑原例、最小例、带内容或引用的脚注、文件树和恢复场景。

## 构建、环境与隔离

- 仅用 [main 030af9347875642bb7309cebac84371dca87a8d9](https://github.com/willmove/markion/commit/030af9347875642bb7309cebac84371dca87a8d9) 的 [release.yml 手动运行 49703764859](https://github.com/willmove/markion/actions/runs/49703764859)，release profile。[Linux 归档 16957241959](https://github.com/willmove/markion/actions/runs/49703764859/artifacts/16957241959) 为 167,022,963 字节，SHA-256 为 `20efd48a4679a44c9ccbe5a1f39a0cd459248a21c61d0ddfffe01759749af071`。归档 CRC、四个文件名、大小及哈希均匹配。上一稳定版 v0.7.5，尚无最终包映射。
- 验收起点为 main 和 origin/main 的 `c6d2fbbeed957c8b88eaa809fa623ae25e94efe8`，相对候选仅有 6 个文档差异。同步前暂存、未暂存和未跟踪清单均为空。SSH 主机密钥无法确认，改用 GitHub HTTPS 获取 main 并只做快进，未更改 origin。
- 宿主为统信 UOS Desktop 25 Professional（snipe）x86_64，内核 6.18.57-061857-generic，DDE、KWin X11 6.1.38、Xorg 21.1.16、XInput 2.4。执行环境是 Deepin 25 玲珑容器，共用宿主真实 X11 `:0`，2560×1440，Xft 125%，初始客户区 1475×950。未使用 Xvfb 或 XWayland。没有验证原生 Wayland compositor，仅存在套接字不算会话。未改全局缩放、驱动、输入框架或桌面。
- Ryzen AI 9 HX 370，amdgpu 1002:150e，RADV GFX1150。运行时 Mesa 24.3.0-1deepin7，宿主 24.3.0-1deepin9。两包独立启动日志均报告 0.7.6 和 Vulkan 硬件适配器，进程的 DRM 计时非零。XTEST 经 xdotool 3.20160805.1 发送键鼠，输入前按窗口与隔离进程核对。未使用手持鼠标。日志中有 XInput 未找到鼠标指针、XIM 和 .SystemUIFont 警告，实际点击、键入及中文显示可用。
- 本地证据根为 `~/Downloads/Markion-0.7.6-030af93-Deepin-X11-E51yekqx/`，下文及 CSV 的路径相对此目录，其他证据名指向 JSON 同名字段。使用 [prepare.py](../../../testing/fixtures/prepare.py) 创建并 verify --working 核对 160 个文件，清单摘要 `ed19e977d4f540a1ff60f4f32149985bf6a59bc2edea6f88db46a7708b886ab2`。独立工作副本和按场景建立的 HOME、XDG 配置、数据、缓存、状态及临时目录均在该根下。没有使用开发二进制。
- 实际写入 `<场景>/config/markion/{config.toml,session.toml}`、`<场景>/cache/markion/logs/markion.2026-12-16.log` 和 `restore/cache/markion/recovery/`，原始日志为 UTC。大纲开关重启后保留。启动检查偏好关闭，隔离网络命名空间仅有 lo，日志仍记录到期后台查询失败。只准备了本地 Git remote，未操作真实同步、凭据或 AI 服务。
- 结束时已无测试进程。宿主 Markion 0.7.4 可执行文件、日常 config 和 session 摘要、配置与缓存文件名/大小/修改时间清单均与开始时一致。隔离 DEB 根已留存 `installed-deb.tar` 后执行卸载。未改宿主软件包或默认关联。现场和原始截图只在本机，仓库保留脱敏摘要。

## 各包 P01 / P02

| 包和 SHA-256 | 本轮证据 | 边界 |
| --- | --- | --- |
| DEB amd64 0.7.6 · `3876ab4d589462b45eb17520d414f79a98101fd0a0fbd6c0717588e13345cf39` | dpkg 1.22.6 在私有用户命名空间以独立 --root 安装配置，状态 install ok installed，235 项 MD5 校验。PID 2350929、2351087 启动和重开。卸载移除程序、desktop、图标与资源，保留配置及文档 | 独立根仅复制运行时包状态，dpkg 记录其他包缺少文件清单和默认日志只读的警告。宿主系统安装、注册、文件管理器打开和旧版覆盖未验 |
| AppImage · `78089f2e3e1f4983be97eff52e1e24346711f6f39d99d2880c17f634eee09dab` | 宿主现有 libfuse.so.2 加私有用户、挂载和网络命名空间，镜像实际只读挂载，PID 2351256、2351440。可离线打开、保存已有副本、重启和用样例 | 初次缺 FUSE，另两次挂载环境受阻。映射 UID 后草稿选址遇 D-Bus NoReply 且缺 zenity，未证明正常桌面首存。保留镜像，未测删除 |
| RPM 0.7.6-1 · `d0b5e462917ea95634e8cf433465681f60ce6c7e020c494c76072834613cc1db` | 读取 RPM 头、负载、桌面入口及资源 | 无 Fedora/RHEL 环境，安装和 GUI 均 BLOCKED |
| pacman 0.7.6-1 · `966cc3d795f4b8eb28f46b1707cc87c670db289ce632d1e7d6f42226e6d340d1` | 读取 .PKGINFO、启动器、主程序及资源 | Arch 与 Omarchy 分别 BLOCKED，未以 CI 代替 |

DEB 实际程序 `deb/usr/bin/markion` 为 `015b591dd778e83ca0106207db1575182930524d56f33494683d8af6ef298472`。AppImage 的 `<场景>/tmp/.mount_markio*/usr/bin/markion` 为 `51e1ed3bcd21a6a498424ac41ad9ae1443477e07dcbf8bd9a38ec11bb22b4e44`。从 /proc 复核运行程序，二者哈希不同，未互填功能结果。清单仅给 Linux 外层包摘要，程序摘要以实测为准。四包各 231 个 assets 文件的排序清单摘要均为 `f2fbadd58e0b766a739e41795134e1858a56afaa8cf0a2e63dcd65bafda99d55`，与仓库一致。desktop 声明 markion %F、text/markdown 和同名图标，未验证实际默认应用切换。

AppImage 在 PID 2351524 上另测自动回退。只向该启动命令传入 WGPU_BACKEND=vulkan 及指向不存在 ICD 的 VK_DRIVER_FILES、VK_ICD_FILENAMES。日志记录一次重启并使用包内 Mesa lavapipe，映射路径确认载入包内库，窗口中双击选区可见。没有拔除设备或模拟无系统加载器的完整主机。

## 两项 Windows 修复在 X11 上的表现

**WIN-076-04 · E02 核心路径通过。** DEB 和 AppImage 分别以 Visual、Source 测试 LF、CRLF 和无末尾换行。每组从标题、同段其他位置及相同点先单击后等待 620 ms 三种起点双击 hello。共 36 次选区、一次性粘贴 HELLO、保存、一次撤销再保存。全文分别吻合 310、321、309 字节，无后缀残留。每包每模式另用 LF 测第二次按住时移动 2×1 像素、三击整段、主动拖选、Home 后 Ctrl+Shift+Right。逐键输入首次撤销保留 H，第二次恢复原文。未覆盖实体鼠标、跨词回拖和窄窗口折行。

**WIN-076-05 · P02 路径定位和脏编辑保护通过，点击仍有限制。** 分别从只读挂载点和 DEB 资源根复制整套 146 项。用中文空格目录直接打开和从文件树打开每日笔记，再在阅读模式点击「模板目录」，均在当前进程显示同目录 README.md 的「Markion 样例与模板」。未观察到系统编辑器接管。DEB 另测 Case/case、同名和 readme.md 干扰、本地 PNG。两个包均复用未保存的索引，保存前 3560 字节，加 076 后 3563 字节，撤销回到 3560。AppImage 另测明确移至行首、编辑、保存、退出重开再跳转。首次尝试 Ctrl+End 后内容落在开头，保留差异并撤销，未确认该键路由。两套英文内置草稿均能离线跳至英文索引。DEB 索引首存出现选址框，取消成功。复查包内原件未变。

**LNX-076-04 · P1，限 XTEST 输入时序。** 独立副本只保留小写 readme.md，保持模板中的 README.md 不变。在新进程中移动到链接中心，单击一次。DEB 分别设置 10、20、30、40、60、110 ms 的按压间隔，AppImage 100 ms，首次均显示 `Open failed: No such file or directory (os error 2)`，未新建文件。两包不刻意等待即释放时首次均只显示 Read mode。DEB 正常目标和脏索引也各有一次无延时点击未响应，原位置第二次成功。记录 4 条失败，不据此认定实体鼠标也会漏点。

## 历史 Linux 修复及互操作

- **D04 冲突四项通过已测分支。** 将 Baseline 加换行的 9 字节样本末尾追加 076，不保存，外部改为 EXTERNAL-NEW 加换行。Paper 和 Ink 显示完整目标与四个按钮。默认回车、Esc、鼠标取消均保留编辑。Reload 显示外部 13 字节，Overwrite 只写本地 12 字节。取消冲突和取消 DDE 选址后分别撤销，等待约 6.06 和 5.74 秒再 Ctrl+Y，均恢复。最终 Save a Copy 后副本 12 字节，外部原件 13 字节，全文匹配。仅 touch 无误报。自动保存冲突和晚到回调未验。
- **阅读位置通过。** 400 段长文从 SCROLL-091 切到另一标签再返回 10 轮，正文固定区域像素完全一致，原文 26,717 字节未变。另测只读权限错误后恢复写入、干净标签监听、只中断确认过快照的进程再恢复。D07 恢复前磁盘 9 字节，恢复后保持脏状态，保存后 25 字节，快照退休。
- **X01 内置 Word 部分通过。** YAML 标题与作者未混入正文及目录。独立封面开启与关闭各导出一次，两个文件均有 TOC 域、关系和类型，普通上标 2 保留，XML 按首次引用排序。检查 LibreOfficeDev 26.8.0.0.alpha0 无界面渲染的全部 3 页及 2 页。尚未在交互式 Writer 和 Microsoft Word 更新目录域，目录页码仍为占位符。
- **LNX-076-02 · P1，LibreOffice 重复脚注互操作。** 在合成报告中先后引用乙、乙、甲，定义按甲、乙排列。在上述两个 DOCX 中，XML 为 1、1、2，注释 1 乙、2 甲。Writer 渲染均变成 1、2、3，第二处乙误指甲，第三条空白。可用 `export/docs/Report-076.md` 和 `rendered/word-{cover,plain}.pdf` 对照。尚未确定是导出兼容性还是查看器解释问题。
- **E05 中文组合通过，位置异常。** Fcitx5 5.1.12 + 搜狗 10.0.10.0，Visual 输入 nihao 后等约 5.2 秒，空格提交「你好」，撤销、重做分别为 0、6 字节。Source 以数字 1 提交，12 字节撤销至 6。两模式 Esc 取消无残留。**LNX-076-03** 记录 E05 定位断言失败，窗口位于 (88,28)，候选窗在 (780,1212)，两模式均远离插入点。E05 按套件保留 P0 优先级，显示问题暂按 P1 排查，需对照搜狗固定位置偏好及其他应用。无韩文引擎和 IBus。
- **E06 / X01。** 系统浏览器隔离启动退出 133，改用 WebKitGTK MiniBrowser 2.54.0。实际打开两份 HTML 和两页 PDF，PDF 在浏览器确认首页并另用 Poppler 逐页渲染。外部 HTML、表格转 Markdown 后保存 190 字节，图片粘贴生成相对路径，128×128 RGB 逐像素匹配，两次均可一次撤销。Tk 纯文本 Ctrl+V 可用，浏览器 Ctrl+Shift+V 未落入文本，路由待确认。R02 首次预期未计列宽空格，新样本按规范化列宽比对，Tab 加行和撤销为 56、34 字节。

## 门禁和下一轮

[测试素材检查](../../../testing/fixtures/README.md)覆盖 62 组、14 页。cargo fmt --all -- --check 通过。CI 固定的 OpenSpec 1.13.0 在临时目录执行严格校验 130/130 通过。本机 2.2.0 单独执行为 29 通过、101 未过，包含既有长文本警告及 rich-image-snapshot-export 中 CHANGED 段错误，doctor 根目录正常。无 pwsh，离线 Clippy 因缺 gpui_platform 索引项受阻，未在本机重跑 workspace 全套、ignored 或回放。独立核验 29 个 MarkNice 固定文件。已有 CI 和历史记录没有计作本机通过。

1. 修复 P0 前不要继续发布。修复后先换新候选并复测两个包的崩溃样本，再按[覆盖表](linux-uos-x11-coverage.csv)继续数据安全、输入、渲染、文件树、导入导出、Git、AI 及平台分支。专项优先穿插执行，未完整走完 D → P。G/A 交互、窗口边角和全屏、性能长测等仍未执行。
2. 需提供可回滚的桌面安装环境及 Fedora/RHEL、Arch、Omarchy 和真实 Wayland 会话。届时分别核对软件包管理器、文件管理器、窗口、缩放和输入。无需在当前日用桌面覆盖安装或注销。
3. 需人工确认的最小交互为实体鼠标首次点击、候选窗是否随光标、可用 IBus/Fcitx 中韩输入及 Word/Writer 的重复引用与目录刷新。其他可自动化分支继续用新包复跑。最终标签包的 P06/P07 另行验收。
