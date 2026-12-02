# Markion v0.7.1

Markion 0.7.1 adds control over startup and interface size, improves Visual Edit and Mermaid, and brings signed in-app updates to macOS and Linux system packages.

## Changes

- **Start where you want.** In Preferences → General, choose a blank document, the previous session, a specific file or a folder. Explicit command-line paths take priority. Double-click empty space on the tab bar to open a blank tab. [#141](https://github.com/willmove/markion/issues/141)
- **Scale the interface and read controls more easily.** Interface Zoom offers 80%–150%. The blank draft prompt aligns with the writing column, GitHub Dark active controls have stronger contrast, and unsaved-changes confirmations follow the active theme. Linux gains compositor-aware translucency and hover-revealed scrollbars. [#142](https://github.com/willmove/markion/issues/142) · [#143](https://github.com/willmove/markion/issues/143) · [#144](https://github.com/willmove/markion/issues/144) · [#145](https://github.com/willmove/markion/issues/145)
- **Pan enlarged Mermaid diagrams.** Drag to inspect clipped areas. Large diagrams render faster through less font loading and routing work.
- **Edit links and lists more reliably.** In Visual Edit with inline syntax hidden, right-click an existing link and choose the link icon to edit it. The editor fits long values and closes when you click outside. Switch nested list items among bullets, numbering and tasks while retaining descendants. Backspace and Delete use the current selection after structural edits.
- **More signed update paths.** After installing 0.7.1, future updates can run in-app from installed macOS app bundles and on supported Linux DEB, RPM and pacman installations via `pkexec`. The existing Windows NSIS and Linux AppImage update paths remain available.

**Compatibility.** Existing documents and preferences require no migration. macOS and Linux DEB/RPM/pacman users on 0.7.0 or earlier should download and install 0.7.1 to enable the new updater. Both macOS DMGs are Developer ID signed and Apple notarized. Drag Markion to Applications and open it normally. Windows NSIS has no Authenticode signature, so SmartScreen may prompt.

**Downloads.** Use the attached Windows x64 NSIS or ZIP, macOS Apple Silicon or Intel DMG, or Linux x86_64 DEB, RPM, AppImage or pacman package. On Arch and Omarchy, run `sudo pacman -U markion-0.7.1-1-x86_64.pkg.tar.zst`.

**Verification.** The Windows workspace suite passed 2,493 tests, with 5 ignored. Tag CI passed the quality gate, all four native builds, both macOS installed-app checks, AppImage launch, and verification of all seven updater signatures. The final Windows portable build passed a real Pinyin table edit, save, and undo. Unavailable clean NSIS installation, macOS/Linux desktop coverage, signed in-place upgrades, and remaining input and interoperability matrices were skipped under this release's documented exception. [Verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.1-preflight.md).

[Full comparison v0.7.0…v0.7.1](https://github.com/willmove/markion/compare/v0.7.0...v0.7.1)

---

# Markion v0.7.1（中文说明）

Markion 0.7.1 新增启动与界面缩放设置，改进可视化编辑和 Mermaid 图表，并为 macOS 和 Linux 系统软件包提供应用内签名更新。

## 更新

- **自定义启动。** 在「首选项 → 常规」选择空白文档、恢复上次会话、指定文件或文件夹。命令行明确指定的路径优先。双击标签栏空白处即可新建空白标签页。 [#141](https://github.com/willmove/markion/issues/141)
- **缩放界面，提升可读性。** 界面缩放支持 80%–150%。空白草稿提示与正文栏对齐，GitHub Dark 的激活控件对比度更高，未保存更改确认框跟随当前主题。Linux 改进了适配合成器的半透明效果和悬停显示的滚动条。 [#142](https://github.com/willmove/markion/issues/142) · [#143](https://github.com/willmove/markion/issues/143) · [#144](https://github.com/willmove/markion/issues/144) · [#145](https://github.com/willmove/markion/issues/145)
- **拖动查看放大的 Mermaid 图表。** 拖动画布可以查看超出视口的部分。减少字体加载和连线寻路开销，大图渲染更快。
- **更可靠地编辑链接与列表。** 在隐藏行内语法的可视化编辑中，右键点击现有链接并选择链接图标即可编辑。长链接值适配窗口，点击外部即可收起。嵌套列表项可在项目符号、编号和任务样式之间切换并保留子项。结构编辑后，退格和 Delete 会按当前选区生效。
- **更多安装方式支持签名更新。** 安装 0.7.1 后，macOS 中已安装的应用和受支持的 Linux DEB、RPM、pacman 安装可在应用内获取后续更新，Linux 系统包通过 `pkexec` 安装。Windows NSIS 和 Linux AppImage 继续支持应用内签名更新。

**兼容性。** 现有文档和偏好无需迁移。使用 0.7.0 或更早版本的 macOS 和 Linux DEB、RPM、pacman 用户，请下载并安装 0.7.1 以启用新版更新功能。两个 macOS DMG 均使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后正常打开。Windows NSIS 未使用 Authenticode 签名，可能出现 SmartScreen 提示。

**下载。** 附件提供 Windows x64 NSIS 或便携 ZIP、macOS Apple Silicon 或 Intel DMG，以及 Linux x86_64 DEB、RPM、AppImage 和 pacman 软件包。Arch 和 Omarchy 可运行 `sudo pacman -U markion-0.7.1-1-x86_64.pkg.tar.zst` 安装。

**验证。** Windows 工作区测试 2,493 项通过、5 项忽略。标签 CI 的质量门禁、四个原生打包作业、两个 macOS 安装后启动检查、AppImage 启动检查和七个更新包的签名验证均通过。最终 Windows 便携版通过了真实拼音表格输入、保存与撤销复测。Windows NSIS 干净安装、macOS/Linux 桌面、旧版签名原地升级，以及剩余输入和互操作矩阵因环境不足，按本次例外跳过。详见[验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.1-preflight.md)。

[完整变更对比 v0.7.0…v0.7.1](https://github.com/willmove/markion/compare/v0.7.0...v0.7.1)
