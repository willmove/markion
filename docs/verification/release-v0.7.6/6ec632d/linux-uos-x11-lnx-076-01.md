# Markion v0.7.6 Linux X11 崩溃修复复验

2026-12-16，Asia/Shanghai。**LNX-076-01 在修复构建的 DEB 与 AppImage 上通过专项复验。** 两个输入从命令行和文件树均可打开，末尾代码可编辑。旧包崩溃时另一个标签的未保存修改也能找回。另见下文两项独立的 P1 显示问题。正式发布仍暂停。

[逐项结果](linux-uos-x11-lnx-076-01-results.csv) · [哈希、进程与文件对照](linux-uos-x11-lnx-076-01-evidence.json) · [旧包现场](../030af93/linux-uos-x11.md) · [OpenSpec 归档](../../../../openspec/changes/archive/2026-12-16-fix-visual-unclosed-fence-definition-overflow/tasks.md)

## 构建和环境

- [main 修复提交 6ec632d](https://github.com/willmove/markion/commit/6ec632d3770d153d5555705dfc8f301d695ba022)。推送后本地与远程一致，开始新包复测前工作区干净。[质量检查](https://github.com/willmove/markion/actions/runs/49716267673)通过。使用[分支打包运行](https://github.com/willmove/markion/actions/runs/49716267952)的 [Linux x86_64 归档](https://github.com/willmove/markion/actions/runs/49716267952/artifacts/16961872830)，归档 SHA-256 与 Actions 的 `19719ae89191bf16668916a1db4ec8a1c227a4039410499c239e27043af94acd` 一致。无发布标签。
- Windows、Linux 和两个 macOS 打包作业均通过，AppImage 在 CI 的无 GPU、无 Vulkan 驱动环境下通过启动检查。此次分支运行跳过 macOS 安装启动、签名更新、正式发布及 OSS 镜像作业。
- UOS 25 x86_64，内核 6.18.57-061857-generic。玲珑 Deepin 25 运行时连接真实 DDE/KWin X11 桌面，缩放 125%，AMD RADV GFX1150。用 xdotool/XTEST 向核过进程和配置路径的窗口输入，截图核对显示，并比较整个文件。两种包分别执行。每次独立 HOME、XDG 目录和网络命名空间，仅有回环设备。
- DEB 经 dpkg 1.22.6 在独立根安装并运行，AppImage 从 FUSE 挂载点运行。逐进程读取 `/proc/<pid>/exe` 与对应包内程序比对，运行日志均报 0.7.6。两包的可执行文件哈希不同。四种包各自的 231 个资源文件都匹配仓库。RPM 和 pacman 只验内容，本机未安装。独立根卸载 DEB 后，47 份合成文档及配置哈希保持不变。未动宿主安装。
- 原始证据位于本机 `~/Downloads/Markion-0.7.6-LNX-076-01-VFK94cFE/`。CSV 的路径相对于此目录。各场景的 `ev/` 保存操作记录、截图、PID 与文件对照，`config/markion/` 保存配置和会话，`cache/markion/` 保存日志和恢复文件。首次 DEB 窗口因测试脚本路径多一个斜杠未通过焦点校验，主动关闭后在新目录重测，保留 `harness-duplicate-slash/`，未计产品结果。

## 结果与复现

32 个新包场景产生 36 条 OS_INPUT 判定。28 条 P0 崩溃、保存和恢复检查全部通过。另有 8 条 P1 显示检查失败，其中 4 条与嵌套脚注的崩溃复验共用窗口。55 次全文比较均相等。这里的分母仅覆盖本次专项，原候选的 62 组统计保持不变。

| 操作 | 实际结果 |
| --- | --- |
| 11 字节最小样本、1,011 字节[原始样本](../../../testing/fixtures/sources/04-rendering.md) | 两包分别直接打开，切换阅读与视觉编辑。代码末尾插入 q 后保存为 12 和 1,012 字节。一次撤销再保存，均与基线完全一致。 |
| 打开 A.md 后从树中单击 B.md | 两种样本都正确激活。以原始样本为 B 时，A 中未保存的 q 可独立保存和撤销，B 未改。 |
| 强制中断与恢复 | 两包分别确认快照后终止专用 PID，重启时恢复。保存前磁盘仍为 11 字节，保存后精确为 12 字节，快照退役。 |
| 旧 AppImage 崩溃后改用新 DEB | 先在 A 输入 q 并等快照落盘，再从文件树打开原始样本 B。旧进程 2415457 复现 1019/1011 越界。新进程 2425836 直接重开 B，恢复 A 后仅 A 增加 q，B 未变。 |
| 扩展变体 | 补闭合围栏、移除定义、移除正文、中文脚注、CRLF 链接和波浪号围栏、数学围栏、脚注内闭合及未闭合围栏都不再越界。脚注内的 67 字节闭合例在旧 AppImage 上另复现 101/67 越界，退出码 101。 |
| 软件 Vulkan | 仅在测试 AppImage 进程中指定不存在的 ICD。自动重启后实际加载包内 lavapipe，日志选中 llvmpipe，原始样本可打开和切换模式，字节不变。 |

## 自动检查

五项新增回归和一项既有测试通过。工作区 2,584 项通过，另跑全部 5 项默认忽略测试通过。Pandoc 和 XeLaTeX 仅解压到隔离目录。格式、Clippy（有既有警告）、29 个 MarkNice 文件、素材、归档后 130 项严格 OpenSpec 检查和 Git 空白检查通过。旧版与新版各自运行 1,760 组源码范围探测，使用相同输入和断言。

| 库构建 | 正常完成 | 切片越界 | 引用范围调试断言 |
| --- | ---: | ---: | ---: |
| 030af93 调试 | 40 | 1,560 | 160 |
| 6ec632d 调试 | 1,600 | 0 | 160 |
| 030af93 Release | 200 | 1,560 | 不启用 |
| 6ec632d Release | 1,760 | 0 | 不启用 |

探测验证派生过程和 UTF-8 范围可切片。显示结论来自实机截图。测试脚本及输出在本机证据目录的 `probe.rs`、`matrix-*`、`workspace2.log` 和 `ignored.log`。

## 独立待修问题

**LNX-076-05，P1，引用内列表前缀重复。** 用以下内容打开文件，再补上引用内闭合围栏复测。预期前缀只显示一次。两个包都在代码下方额外显示一行 `> -`，磁盘内容未变。旧 AppImage 同样可见。调试构建还会触发 `build_visual_blocks` 的引用范围重叠断言，Release 未见进程退出。见 `{deb,image}-quote-{open,closed}/ev/visual.png`。

~~~~markdown
> - ```
>   x
~~~~

**LNX-076-06，P1，脚注内的代码正文重复。** 使用以下样本，再删除闭合围栏复测。预期正文 x 只在代码中显示一次。两包的视觉编辑均在链接 go 后附加 x，随后又显示代码中的 x。阅读模式只显示一次。两种输入均未改写文件。见 `{deb,image}-nested{,-closed}/ev/{visual,read}.png`。

~~~~markdown
[ref]: https://example.org

[^b]: [go][ref]

    ```
    x
    ```
~~~~

两项显示问题留待单独的 OpenSpec 变更。此次无须手工重复 LNX-076-01 的 UOS X11 路径。Wayland、其他发行版、其余 P0/P1 和最终标签产物 P06/P07 未据此放行。
