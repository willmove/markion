# Markion v0.9.0

Markion keeps your place as you switch between writing and reading, and brings Mermaid diagrams into Word and PDF exports.

**Updated build** — This release was rebuilt from [0b37199b](https://github.com/willmove/markion/commit/0b37199b2a35bcdf56b5671e5427dd26f1affc84) to fix drag selection with hidden Markdown markers. If you installed the first v0.9.0 build, download and reinstall the matching package below. The version number is unchanged, so the updater may not offer the fix.

## Changes

- Return from Read to your previous selection or choose **Edit here** to resume writing at a different passage.
- Visual Edit keeps text in place as the caret moves. You can drag across formatted text and copy, cut or replace it without picking up hidden Markdown markers. Right-click for selection commands or use the block handle to edit a whole block.
- In left-aligned, centered and right-aligned table cells, clicks, arrow keys and selection highlights now follow the displayed text, including wrapped lines.
- With image embedding enabled, the built-in DOCX exporter turns supported Mermaid flowcharts, sequence, class, state and ER diagrams into editable Word shapes. Wide diagrams can use a landscape page while the following text returns to portrait.
- The built-in PDF exporter fits supported Mermaid diagrams onto a page as vectors. If rendering fails, the diagram source stays readable.

**Upgrading** — Markdown files need no conversion. Syntax markers stay hidden by default, including with older preferences. Enable **Show syntax markers while editing** in Preferences to reveal them at the caret. Changes made in Word stay in the DOCX.

**Downloads** — Windows x64 (NSIS or portable ZIP, no Authenticode), macOS Apple Silicon and Intel (Developer ID signed and notarized DMGs), Linux ARM64 and x86_64 (DEB, RPM or AppImage). On macOS, drag Markion to Applications and open it normally. On Arch or Omarchy x86_64, use `sudo pacman -U markion-0.9.0-1-x86_64.pkg.tar.zst`.

**Verification** — The local Windows suite had 2,759 passes and 7 ignored tests. [Release checks](https://github.com/willmove/markion/actions/runs/52943243438) covered five native builds, both Mac launches, both Linux AppImages and ten updater signatures. The maintainer waived the remaining device, input method, external app and upgrade checks for v0.9.0 only.

[Windows table tests](https://github.com/willmove/markion/blob/v0.9.0/docs/verification/release-v0.9.0/table-retest.md) · [Mac selection tests](https://github.com/willmove/markion/blob/v0.9.0/openspec/changes/archive/2026-12-31-fix-visual-inline-drag-boundaries/verification.md) · [Writing benchmarks](https://github.com/willmove/markion/blob/v0.9.0/docs/verification/visual-writing/README.md) · [Full comparison](https://github.com/willmove/markion/compare/v0.8.3...v0.9.0)

---

# Markion v0.9.0（中文说明）

Markion 在读写切换时保留编辑位置，导出 Word 和 PDF 时也能保留 Mermaid 图表。

**同版更新**　此版本已基于 [0b37199b](https://github.com/willmove/markion/commit/0b37199b2a35bcdf56b5671e5427dd26f1affc84) 重新构建，修复隐藏 Markdown 标记时的拖选问题。已安装首批 v0.9.0 的用户，请重新下载下方对应安装包并安装。版本号未变，应用内更新可能不会提示。

## 更新

- 从阅读模式返回时保留原来的编辑选区，也可在其他段落右击并选择**从这里编辑**。
- 可视化编辑时，移动光标不会打乱排版。拖选带格式的文字后复制、剪切或替换，不会误选隐藏的 Markdown 标记。右键可操作选区，块首菜单可编辑整个内容块。
- 修复表格光标错位。左对齐、居中、右对齐单元格及折行文字中，鼠标定位、方向键移动与选区高亮都跟随显示文字。
- 开启图片嵌入后，内置 DOCX 导出可将支持的 Mermaid 流程图、时序图、类图、状态图和 ER 图转换为可在 Word 中编辑的图形。宽图可单独横排，后文自动恢复纵排。
- 内置 PDF 导出会将支持的 Mermaid 图表按比例缩放到单页，放大时仍保持矢量清晰度。渲染失败时保留可读源码。

**升级提示**　Markdown 文件无需转换。沿用旧配置时，语法标记默认隐藏。如需在光标处显示，请在首选项开启“编辑时显示语法标记”。在 Word 中所做的修改仅保存在 DOCX 中。

**下载与安装**　Windows x64 提供 NSIS 安装包和便携 ZIP，无 Authenticode 签名。macOS 提供 Apple Silicon 和 Intel 两款 DMG，均经 Developer ID 签名和 Apple 公证，拖入“应用程序”后正常打开即可。Linux ARM64 和 x86_64 提供 DEB、RPM、AppImage。Arch 或 Omarchy x86_64 可执行 `sudo pacman -U markion-0.9.0-1-x86_64.pkg.tar.zst`。

**验证范围**　Windows 本地测试 2,759 项通过、7 项忽略。[发布检查](https://github.com/willmove/markion/actions/runs/52943243438)覆盖五项原生构建、两款 Mac 安装启动、两种架构的 Linux AppImage 和十份更新签名。其余尚未完成的实机、输入法、外部应用和升级验证，经维护者授权仅在 v0.9.0 中豁免。

[Windows 表格复测](https://github.com/willmove/markion/blob/v0.9.0/docs/verification/release-v0.9.0/table-retest.md) · [Mac 拖选复测](https://github.com/willmove/markion/blob/v0.9.0/openspec/changes/archive/2026-12-31-fix-visual-inline-drag-boundaries/verification.md) · [长文性能测试](https://github.com/willmove/markion/blob/v0.9.0/docs/verification/visual-writing/README.md) · [完整变更对比](https://github.com/willmove/markion/compare/v0.8.3...v0.9.0)
