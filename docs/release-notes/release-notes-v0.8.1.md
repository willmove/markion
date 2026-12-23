# Markion v0.8.1

This update makes long Markdown documents easier to read, lets you continue writing below a table and fixes saving on macOS and startup on Kylin V10.

## Changes

- **Markdown rendering** — Code blocks take up less space, inline code uses a monospaced font, and text after a fenced block keeps its place in a list. Code colors can now follow the app theme.
- **Tables** — In Visual Edit, press Enter in the last cell of a table at the end of a document to start a paragraph below it. Tab still adds a row. Column headers stay visible as you scroll in Visual Edit, Split Preview and Read.
- **macOS Save As** — The Save button responds after selecting a recent folder. Saves stay responsive during folder access prompts, and you can enter a new file path directly from the File menu.
- **Kylin V10** — The x86_64 DEB and AppImage now run on glibc 2.31. We fixed startup crashes and missing text on older Mesa desktops, restored folder selection on older portals and prevented duplicate extensions in UKUI.
- **Editing and saving** — Brief Git operations no longer discard a selected save destination. Editing code or data files no longer triggers Markdown completions, and HTML previews handle incomplete tags more reliably.

**Compatibility** No manual migration is required. Both macOS DMGs are Developer ID signed and notarized. Drag Markion to Applications and open it normally. The Windows installer lacks Authenticode signing and may trigger SmartScreen. Linux desktops without a working file chooser portal need Zenity.

**Downloads** Windows x64 (NSIS or ZIP), macOS Apple Silicon and Intel (DMG), Linux x86_64 (DEB, RPM, AppImage or pacman). On Arch or Omarchy, run `sudo pacman -U markion-0.8.1-1-x86_64.pkg.tar.zst`.

**Verification** Workspace tests and all [release jobs](https://github.com/willmove/markion/actions/runs/51262843815) passed. Table, save and undo checks passed on the Windows candidate. A locked desktop blocked the final retest. The optional XeLaTeX test was skipped. Remaining desktop and IME cases, browser, WeChat and Office workflows, Mac first launch after browser download and seven upgrade paths remain unverified under [exception V081-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.1-preflight.md).

[Full comparison](https://github.com/willmove/markion/compare/v0.8.0...v0.8.1)

---

# Markion v0.8.1（中文说明）

本次更新改进了 Markdown 长文排版，支持在表格后直接换行续写，并修复了 macOS 另存为和银河麒麟 V10 启动问题。

## 更新

- **Markdown 渲染**　代码块排版更紧凑，行内代码使用等宽字体，列表中代码块后的正文能保持正确缩进。代码配色可跟随应用主题。
- **表格编辑与阅读**　在可视编辑模式下，光标位于文末表格的最后一格时，按 Enter 即可在表格下方另起一段，按 Tab 仍可新增一行。可视编辑、分栏预览和阅读模式下，滚动长表格时表头保持可见。
- **macOS 另存为**　修复选择最近使用的文件夹后「保存」按钮点击无效的问题。请求文件夹访问权限时，编辑器仍能响应。也可从「文件」菜单直接输入新文件路径。
- **银河麒麟 V10 兼容性**　x86_64 DEB 和 AppImage 支持 glibc 2.31，修复旧版 Mesa 环境下启动失败、文字显示异常，以及旧版桌面组件无法选择文件夹、UKUI 另存时扩展名重复的问题。
- **编辑与保存**　短暂的 Git 操作不再导致已选保存路径丢失。编辑代码和数据文件时不再触发 Markdown 补全，预览含残缺标签的 HTML 更稳定。

**兼容性** 无需手动迁移。两种 macOS DMG 均已通过 Developer ID 签名和 Apple 公证，将 Markion 拖入「应用程序」后正常打开即可。Windows 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。Linux 桌面缺少可用的文件选择服务时需要 Zenity。

**下载** Windows x64（NSIS 或 ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux x86_64（DEB、RPM、AppImage 或 pacman）。Arch 或 Omarchy 用户可运行 `sudo pacman -U markion-0.8.1-1-x86_64.pkg.tar.zst` 安装。

**验证** 工作区测试及[全部发布作业](https://github.com/willmove/markion/actions/runs/51262843815)通过。Windows 便携候选版已验证表后续写、保存与撤销，正式包因锁屏未复测这些操作。未运行可选的 XeLaTeX 测试。其余桌面和输入法用例、浏览器／微信／Office 互操作、Mac 浏览器下载后首次启动及七条升级路径未完整验证，详见[本版验收例外 V081-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.1-preflight.md)。

[完整变更对比](https://github.com/willmove/markion/compare/v0.8.0...v0.8.1)
