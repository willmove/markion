# Markion v0.7.6 Windows 专项复验

> 本文及下载链接对应历史候选 ec21493。最新验收情况见[跨平台发布进度](../release-v0.7.6-preflight.md)。

2026-12-15，Asia/Shanghai。**三个问题均在新候选包通过复验。** 本轮覆盖保存冲突、异常退出恢复和 Word 导出。保留[首轮失败现场](../release-v0.7.6-preflight.md)和[首轮结果](results.csv)。没有豁免其他验收项，也没有打标签或正式发布。

## 构建与下载

[main 提交 ec21493](https://github.com/willmove/markion/commit/ec214932b25bdeace6a29c70e999998f40202528) 沿用 0.7.6，上一稳定版为 v0.7.5。[OpenSpec 归档](../../../openspec/changes/archive/2026-12-15-fix-conflict-actions-and-word-content/tasks.md) 的四项任务已完成。远端构建只取该提交，Windows 本地验收记录未纳入构建。跟踪文件与提交一致，另有未跟踪的本地报告 release-v0.7.6-preflight.md 和 release-v0.7.6/。

[质量 CI](https://github.com/willmove/markion/actions/runs/49485291826) 和 [release.yml 手动运行](https://github.com/willmove/markion/actions/runs/49485293933) 对应同一提交。四个原生构建、两种 Mac 架构的安装启动检查及 Linux 无 GPU、无宿主 Vulkan 驱动的 AppImage 启动检查通过。已下载并核对四个外层 ZIP 及十个包的 SHA-256。标签检查、更新签名与元数据、OSS 镜像和正式发布作业均跳过。

| 登录 GitHub 后下载 | 解压后用于实测的文件 |
| --- | --- |
| [macOS Apple Silicon](https://github.com/willmove/markion/actions/runs/49485293933/artifacts/16854091498) | Markion_0.7.6_aarch64.dmg |
| [macOS Intel](https://github.com/willmove/markion/actions/runs/49485293933/artifacts/16852969588) | Markion_0.7.6_x64.dmg |
| [Linux x86_64](https://github.com/willmove/markion/actions/runs/49485293933/artifacts/16853048846) | AppImage、DEB、RPM 或 Arch 的 .pkg.tar.zst |
| [Windows x64](https://github.com/willmove/markion/actions/runs/49485293933/artifacts/16853917432) | 便携 ZIP 或 NSIS 安装器 |

建议在北京时间 2026 年 12 月 29 日 15:20 前下载。[文件名、摘要、过期时间和构建作业](ec21493/candidate-packages.json) 可用来区分同名旧包。两个 DMG 已完成 Developer ID 签名、公证及装订，.app.tar.gz 供更新使用。macOS 和 Linux 尚待实机交互验收。

## Windows 实测结果

使用 GitHub 便携包，在 Windows 11 Pro x64 build 26300 上通过 computer-use 26.1209.41427 操作实际窗口。Intel Arc 140T 驱动 32.0.101.9150，2560×1440，168 DPI。浏览器为 Edge 159.0.4402.55，查看器为 Word 16.0.20625.20206。所有输入均为合成文档。

| 问题 | 复验方法和结果 |
| --- | --- |
| WIN-076-01 · P0 · D04 | 打开 Baseline，行尾追加 076，外部将原件改为 EXTERNAL-NEW，然后按 Ctrl+S。四个系统按钮有独立编号。Esc 取消保留编辑和快照。两次 Tab 后按空格打开另存为，取消选址仍保留编辑和快照。再次聚焦保存副本并按回车，确认后原件仍为 EXTERNAL-NEW，Conflict-076-copy.md 为 Baseline076，均逐字节匹配，快照清零。独立样本分别验证明确覆盖后原件为 Baseline076，明确重载后编辑器与磁盘均为 EXTERNAL-NEW。 |
| WEB-076-02 · P1 · X05 | 由候选包进入 MarkNice 工作区，在 Edge 开启封面、两级目录、页码和题注后导出 Word。正文与目录均无 YAML。报告共四页，在 Word 全选并按 F9 更新整个目录后只有「列表与结构」「公式与图表」两项。 |
| WEB-076-03 · P1 · X05 | 同一文件中，Word 第四页显示脚注编号 1 和「导出脚注。」。解包确认引用与 word/footnotes.xml 对应，关系和内容类型正确。脚注正文按纯文本写入，链接保留显示文字，富文本样式不保留。重复引用按出现次数分别创建脚注。 |

异常退出恢复 D07 也通过。仅在核对候选进程、测试文档和恢复快照后中断测试进程。恢复后编辑器含 Baseline076，磁盘仍为 Baseline。手动保存后文件哈希与预期一致，快照清零。内置导出 X01 与首轮内置 DOCX 逐字节相同。两种 DOCX 均有一张表、两张图、两个公式及一条原生脚注，Markdown 原件仍为原来的 670 字节。

[本轮逐项记录](ec21493/results.csv) 共 16 条尝试，14 条 PASS，2 条 BLOCKED。原生窗口回放首次缺测试数据，补齐后 9 条观察通过。另一个阻塞项是缺少独立 Windows 测试账户或可回滚的虚拟机，未执行 NSIS 安装、升级和卸载。解包核对程序及 176 个资源与便携版完全一致。以上只统计本轮尝试，不计算完整矩阵通过率。

## 可核查材料与范围

- [按钮、磁盘内容、DOCX 结构、截图摘要和自动检查](ec21493/evidence.json) 对应仓库下 target/tmp/release-v0.7.6/rc2/。原始截图和导出文件在 win01/evidence/ 与 win01/probes/，未随报告上传。实际运行 verified-win/portable/Markion/markion.exe，SHA-256 为 d322ad87c015063e9a7efc109f51536679cf296239e7f827fd850739613d6b68。各运行分别重定向 profile/roaming/Markion 和 profile/local/Markion，后者含 Logs 和 Recovery。冲突、覆盖、重载及恢复的进程号见证据文件。
- 两项 Rust 冲突回归用例在修复前均失败，修复后通过。MarkNice 浏览器自测通过 15 个主题，覆盖 YAML、目录、字面量和转义、重复引用、脚注内容及未闭合分隔符。cargo check --workspace 及 scripts/check-quality.ps1 通过。保留已有编译警告。工作区 54 组共 2,566 项通过、0 失败、6 忽略。补跑两项 DOCX、两项网络及一项桌面透明度测试通过，透明度同时验证回退模式。缺少 XeLaTeX，未跑 Pandoc PDF。另核验 29 个固定资源和 144 篇示例，OpenSpec 归档后严格校验 130 项通过。
- 这次只复验受影响的功能及相邻路径。未重新执行[全部实机矩阵](../../testing/README.md)，首轮其他未测或阻塞范围保持原状态。最终标签包、安装升级与线上更新验证尚未进行。

## macOS 和 Linux 实机复验提示词

> 请在本机使用 willmove/markion 的 GitHub Actions 运行 49485293933、提交 ec21493 对应的 Markion v0.7.6 候选包。在隔离环境中记录系统、架构、包名与 SHA-256。macOS 用 Finder 从 DMG 安装并记录首次启动和签名提示，Linux 记录包格式、桌面、X11 或 Wayland 及输入法。用临时笔记测试中文输入与撤销、表格粘贴、滚动与标签切换。重点验证未保存时外部改写原件，取消保存副本后本地编辑仍在，确认后外部原件不变且副本含全部本地编辑。再用含 YAML、两节标题和命名脚注的文档分别从内置和 MarkNice 导出 Word，确认目录和正文无元数据，脚注有编号和内容。返回实测结果、未测原因及失败复现。不要覆盖日用安装、使用真实笔记、修改仓库、打标签或发布。
