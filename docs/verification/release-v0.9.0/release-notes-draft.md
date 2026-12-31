<!-- Candidate copy only. Update both verification sections and confirm signing before using as release notes. -->
# Markion v0.9.0

Markion keeps your place as you move between writing and reading, and brings Mermaid diagrams into Word and PDF exports.

## Changes

- Switch to Read and resume editing at your previous selection, or choose **Edit here** on a passage to continue there.
- Visual Edit keeps headings, lists, quotes and inline formatting steady as you move the caret or select text. Right-click for selection commands or use the block handle for structural edits.
- Table clicks and arrow keys now place the caret at the displayed text in left-aligned, centered and right-aligned cells.
- With image embedding enabled, the built-in DOCX exporter creates editable Word shapes for supported flowcharts, sequence, class, state and ER diagrams. Wide diagrams can use a landscape page while the following text returns to portrait.
- The built-in PDF exporter scales supported Mermaid diagrams to fit a page as vectors. If rendering fails, the source stays readable.

**Upgrading** — Markdown files need no conversion. Even with an older preference file, markers stay hidden by default. Enable **Show syntax markers while editing** in Preferences to reveal them at the caret. Edits made in Word stay in the DOCX.

**Planned downloads** — Windows x64 (NSIS/ZIP, no Authenticode), macOS Apple Silicon and Intel (DMG), Linux ARM64 and x86_64 (DEB/RPM/AppImage). On x86_64 Arch or Omarchy, use `sudo pacman -U markion-0.9.0-1-x86_64.pkg.tar.zst`.

**Candidate verification** — Windows workspace tests passed. The Windows portable build passed the table caret retest. Native acceptance, upgrades and final signatures remain open. After Developer ID signing and notarization are confirmed for both DMGs, drag Markion to Applications and open it normally. [Test record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.9.0-preflight.md)

[Full comparison](https://github.com/willmove/markion/compare/v0.8.3...v0.9.0)

---

# Markion v0.9.0（中文说明）

Markion 在读写切换时保留编辑位置，导出 Word 和 PDF 时也能保留 Mermaid 图表。

## 更新

- 进入阅读后可返回原来的编辑选区，也可在段落上右击，选择**从这里编辑**，就地续写。
- 可视化编辑时，移动光标或选择文字不会展开标题、列表、引用和行内格式标记。右键优先操作选区，块首菜单集中处理整块编辑。
- 修复表格光标错位。左对齐、居中和右对齐单元格中，鼠标点击和方向键定位都与显示文字对齐。
- 在内置 DOCX 导出中开启图片嵌入后，支持的流程图、时序图、类图、状态图和 ER 图可在桌面版 Word 中编辑。宽图可单独横排，后文恢复纵排。
- 内置 PDF 导出会将支持的 Mermaid 图表按比例缩放到单页，放大仍清晰。渲染失败时保留可读源码。

**升级提示**　Markdown 文稿无需转换。使用旧配置升级后，语法标记默认隐藏。需要在光标处展开时，请在首选项开启**编辑时显示语法标记**。在 Word 中的修改只保存在 DOCX 中。

**计划提供**　Windows x64（NSIS/ZIP，无 Authenticode 签名）、macOS Apple Silicon 和 Intel（DMG）、Linux ARM64 和 x86_64（DEB/RPM/AppImage）。x86_64 Arch 或 Omarchy 可使用 `sudo pacman -U markion-0.9.0-1-x86_64.pkg.tar.zst`。

**候选验证**　Windows 工作区测试已通过。Windows 便携版通过表格光标定位复测。实机验收、升级和正式签名验证尚未完成。待确认两款 DMG 均通过 Developer ID 签名和 Apple 公证后，将 Markion 拖入“应用程序”并正常打开。[验收记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.9.0-preflight.md)

[完整变更对比](https://github.com/willmove/markion/compare/v0.8.3...v0.9.0)
