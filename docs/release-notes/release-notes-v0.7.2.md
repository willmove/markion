# Markion v0.7.2

Markion 0.7.2 makes Word import faster to start by opening reviewed conversions as editable drafts, and fixes blank Visual Edit documents and Compact window dragging.

## Changes

- **Review, then write immediately.** Choose **File → Import Word (.docx)** or drop DOCX files onto the editor or preview pane. Review each conversion report, then continue in a new unsaved Markdown tab without choosing a destination first. Multiple dropped Word files are reviewed in drop order.
- **Keep imported content together.** Supported PNG, JPEG, GIF and WebP images are embedded in the draft and saved with the Markdown. Save suggests the original Word filename. If inline images would exceed the 16 MiB Markdown limit, the existing new-file workflow with a sibling `.assets` directory remains available.
- **Fix blank drafts and Compact window movement.** Empty Visual Edit documents show their insertion prompt correctly. Compact windows can be dragged from empty tab-bar space, while double-clicking that space still opens a blank tab. [#147](https://github.com/willmove/markion/issues/147) · [#148](https://github.com/willmove/markion/issues/148)

**Compatibility:** Existing documents and preferences require no migration. Both macOS DMGs are Developer ID signed and Apple notarized; drag Markion to Applications and open it normally. Windows NSIS has no Authenticode signature, so SmartScreen may prompt.

**Downloads:** Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), Linux x86_64 (DEB/RPM/AppImage/pacman `.pkg.tar.zst`); see the attached assets. On Arch/Omarchy, install with `sudo pacman -U markion-0.7.2-1-x86_64.pkg.tar.zst`.

**Verification:** The Windows workspace suite passed 2,496 tests, with 5 ignored. Tag CI passed the quality gate, all four native builds, both macOS installed-app checks, AppImage launch, and verification of all seven updater signatures. GitHub and OSS manifests, signatures and package digests match. The final Windows portable build passed resource checks, native launch and a nine-observation callback replay. Unavailable manual desktop, interoperability and previous-version upgrade cases remain explicitly unrun. [Verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.2-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/v0.7.1...v0.7.2

---

# Markion v0.7.2（中文说明）

Markion 0.7.2 让 Word 导入在确认报告后直接进入可编辑草稿，并修复空白可视化编辑文档和紧凑窗口拖动问题。

## 更新

- **确认后即可写作。** 选择**文件 → 导入 Word（.docx）**，或将 DOCX 文件拖到编辑区或预览区。查看转换报告后，直接在新的未保存 Markdown 标签页中继续，无需先选择保存位置。多个拖入的 Word 文件按拖入顺序依次确认。
- **导入内容随文档携带。** 支持的 PNG、JPEG、GIF 和 WebP 图片嵌入草稿，并随 Markdown 一起保存。保存时建议使用原 Word 文件名。如果内嵌图片会超过 16 MiB 的 Markdown 限制，仍可使用新文件及同级 `.assets` 目录的保存流程。
- **修复空白草稿与紧凑窗口移动。** 空白可视化编辑文档正确显示输入提示。紧凑窗口可从标签栏空白处拖动，双击该区域仍会新建空白标签页。[#147](https://github.com/willmove/markion/issues/147) · [#148](https://github.com/willmove/markion/issues/148)

**兼容性：** 现有文档和偏好无需迁移。两个 macOS DMG 均使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后正常打开。Windows NSIS 未使用 Authenticode 签名，可能出现 SmartScreen 提示。

**下载：** 附件提供 Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）、Linux x86_64（DEB/RPM/AppImage/pacman `.pkg.tar.zst`）。Arch/Omarchy 使用 `sudo pacman -U markion-0.7.2-1-x86_64.pkg.tar.zst` 安装。

**验证：** Windows 工作区测试 2,496 项通过、5 项忽略。标签 CI 的质量门禁、四个原生打包作业、两个 macOS 安装后启动检查、AppImage 启动检查和七个更新包的签名验证均通过。GitHub 与 OSS 的清单、签名及软件包摘要一致。最终 Windows 便携版通过资源检查、原生启动和九组应用输入/绘制回调复测。缺少环境的实机桌面、互操作和旧版本升级项目明确保留为未运行。详见[验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.2-preflight.md)。

**完整变更对比：** https://github.com/willmove/markion/compare/v0.7.1...v0.7.2
