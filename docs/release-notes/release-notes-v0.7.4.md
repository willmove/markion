# Markion v0.7.4

Markion 0.7.4 opens configuration and source-code files, adds writing formats with a live Mermaid preview and HTML, ODT and EPUB import, and keeps the Visual Edit viewport still.

## Changes

- Open configuration, project and source-code files such as `.env`, `.gitignore`, Dockerfiles, Makefiles, XML, Python, Rust, TypeScript and shell scripts with syntax highlighting. Turn on **Show code files** in the Files panel or in **Preferences → General** to list code files, and Save As keeps the file's extension for non-Markdown tabs.
- Edit `.mdx` and `.qmd` as Markdown, open LaTeX, Typst, BibTeX and Graphviz sources with highlighting, and preview `.mmd`/`.mermaid` files as a live rendered diagram beside the source. Logs, CSV, reStructuredText and AsciiDoc files now open as highlighted source instead of passing through the Markdown renderer.
- Choose **File → Import Document (.html / .odt / .epub)…** or drop `.odt` and `.epub` files on the window to open them as Markdown drafts.
- Clicking or drag-selecting inside code blocks and paragraphs taller than the window no longer moves the viewport, with typewriter mode on or off. [#154](https://github.com/willmove/markion/issues/154)
- Update dialogs follow the selected theme, wrap and scroll long details, and wait for an open unsaved-changes confirmation. [#153](https://github.com/willmove/markion/issues/153)

**Compatibility:** Existing documents and preferences upgrade in place. Files that previously rendered as Markdown, such as CSV and logs, now open as highlighted source, and **Show code files** starts off. Importing HTML, ODT or EPUB merges adjacent lists of the same type into one list. Both macOS DMGs are Developer ID signed and Apple notarized. Drag Markion to Applications and open it normally. Windows NSIS may trigger SmartScreen because it has no Authenticode signature.

**Downloads:** The attached assets provide Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), and Linux x86_64 (DEB/RPM/AppImage/pacman). On Arch/Omarchy, run `sudo pacman -U markion-0.7.4-1-x86_64.pkg.tar.zst`.

**Verification:** 2,538 workspace tests passed and 5 were ignored. Tag CI passed native packaging, both notarized macOS installed-app checks, AppImage startup, updater signature checks, and OSS publication. On the final Windows package, real mouse and keyboard input kept the viewport still in tall code blocks and paragraphs, update dialogs followed light and dark themes, a real Pinyin edit in a table cell saved and undid byte-for-byte, and nine file formats and four imports opened as described. A copy of v0.7.3 accepted the signed v0.7.4 update and staged the installer. The release-specific exception covers the remaining manual platform, package-install, upgrade-installation and interoperability cases. [Verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.4-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/v0.7.3...v0.7.4

---

# Markion v0.7.4（中文说明）

Markion 0.7.4 支持直接打开配置与源码文件，新增写作格式、Mermaid 实时预览以及 HTML、ODT、EPUB 导入，并让可视化编辑的视口保持稳定。

## 更新

- `.env`、`.gitignore`、Dockerfile、Makefile、XML 以及 Python、Rust、TypeScript、Shell 等配置与源码文件可直接打开并语法高亮。在文件面板或**首选项 → 常规**中开启**显示代码文件**即可列出代码文件；非 Markdown 标签页另存为时保留原扩展名。
- `.mdx`、`.qmd` 按 Markdown 编辑；LaTeX、Typst、BibTeX、Graphviz 源码高亮打开；`.mmd`/`.mermaid` 文件在源码旁实时渲染图表。日志、CSV、reStructuredText 和 AsciiDoc 文件改为高亮源码显示，不再经过 Markdown 渲染。
- 选择**文件 → 导入文档（.html / .odt / .epub）…**，或将 `.odt`、`.epub` 文件拖入窗口，即可转为 Markdown 草稿。
- 在高出窗口的代码块与段落中点击或拖选不再移动视口，打字机模式开启或关闭均适用。 [#154](https://github.com/willmove/markion/issues/154)
- 更新对话框跟随所选主题，长详情自动换行并可滚动，并会等待已打开的未保存确认框关闭后再显示。 [#153](https://github.com/willmove/markion/issues/153)

**兼容性：** 现有文档和偏好设置支持直接升级。CSV、日志等此前按 Markdown 渲染的文件现在以高亮源码打开，**显示代码文件**默认关闭。导入 HTML、ODT 或 EPUB 时，相邻的同类型列表会合并为一个列表。两个 macOS DMG 均使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后正常打开。Windows NSIS 未使用 Authenticode 签名，可能出现 SmartScreen 提示。

**下载：** 附件提供 Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）和 Linux x86_64（DEB/RPM/AppImage/pacman）。Arch/Omarchy 使用 `sudo pacman -U markion-0.7.4-1-x86_64.pkg.tar.zst` 安装。

**验证：** 工作区测试 2,538 项通过、5 项忽略。标签 CI 的原生打包、两个已公证 macOS 安装包的启动检查、AppImage 启动、更新包签名验证和 OSS 发布均通过。在最终 Windows 包上，真实键鼠输入在高代码块与长段落中保持视口稳定，更新对话框跟随明暗主题，真实拼音表格编辑的保存与撤销逐字节一致，9 种文件格式和 4 次文档导入均按说明打开；v0.7.3 副本接受了 v0.7.4 的签名更新并暂存了安装包。其余人工平台、安装包安装、升级安装及互操作用例按本次例外保留未验证状态。[验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.4-preflight.md)。

**完整变更对比：** https://github.com/willmove/markion/compare/v0.7.3...v0.7.4
