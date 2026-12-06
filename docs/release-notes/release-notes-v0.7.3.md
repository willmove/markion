# Markion v0.7.3

Markion 0.7.3 adds an option to follow your system appearance and improves scrolling, text selection, and rendering in long or diagram-heavy documents.

## Changes

- Enable **Preferences → Appearance → Follow system appearance** to switch between Paper and Ink with the system. Turning the setting off restores your manual theme. [#151](https://github.com/willmove/markion/issues/151)
- Drag the scrollbar to the end of long documents in Read and Visual Edit. In Visual Edit with typewriter mode enabled, the viewport stays steady while you drag to select visible text and recenters when you resume typing. [#149](https://github.com/willmove/markion/issues/149) · [#152](https://github.com/willmove/markion/issues/152)
- Large Mermaid diagrams render within the raster cache budget. Shared font data and queued rendering reduce peak memory pressure, and SVG labels have better font fallback on Linux. [#150](https://github.com/willmove/markion/issues/150)
- Image previews handle BMP, ICO, TIFF, APNG and SVG files with XML declarations. Quoted code and math keep their quote formatting, and Visual Edit renders images in list continuation lines.

**Compatibility:** Existing documents and preferences upgrade in place. Both macOS DMGs are Developer ID signed and Apple notarized. Drag Markion to Applications and open it normally. Windows NSIS may trigger SmartScreen because it has no Authenticode signature.

**Downloads:** The attached assets provide Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), and Linux x86_64 (DEB/RPM/AppImage/pacman). On Arch/Omarchy, run `sudo pacman -U markion-0.7.3-1-x86_64.pkg.tar.zst`.

**Verification:** 2,515 workspace tests passed and 5 were ignored. Tag CI passed native packaging, both notarized macOS installed-app checks, AppImage startup, updater signature checks, and OSS publication. The final Windows portable build passed a real Pinyin table edit, save, and undo check. The release-specific exception covers the remaining manual platform, signed upgrade, and interoperability cases. [Verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.3-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/v0.7.2...v0.7.3

---

# Markion v0.7.3（中文说明）

Markion 0.7.3 增加跟随系统外观选项，并改善长文档和多图表文档中的滚动、文本选择与渲染。

## 更新

- 在**偏好设置 → 外观 → 跟随系统外观**中开启后，Markion 会随系统在 Paper 和 Ink 之间切换。关闭后恢复手动选择的主题。 [#151](https://github.com/willmove/markion/issues/151)
- 阅读和可视化编辑的滚动条可以拖到长文档末尾。在启用打字机模式的可视化编辑中，拖选可见文本时视口保持稳定，继续输入时恢复居中。 [#149](https://github.com/willmove/markion/issues/149) · [#152](https://github.com/willmove/markion/issues/152)
- 大型 Mermaid 图表在缓存预算内完成栅格化。共享字体数据和渲染队列降低内存峰值压力，Linux 上的 SVG 文字使用更可靠的后备字体。 [#150](https://github.com/willmove/markion/issues/150)
- 图片预览支持 BMP、ICO、TIFF、APNG 和带 XML 声明的 SVG。引用中的代码与公式保留引用样式，可视化编辑能够渲染列表续行中的图片。

**兼容性：** 现有文档和偏好设置支持直接升级。两个 macOS DMG 均使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后正常打开。Windows NSIS 未使用 Authenticode 签名，可能出现 SmartScreen 提示。

**下载：** 附件提供 Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）和 Linux x86_64（DEB/RPM/AppImage/pacman）。Arch/Omarchy 使用 `sudo pacman -U markion-0.7.3-1-x86_64.pkg.tar.zst` 安装。

**验证：** 工作区测试 2,515 项通过、5 项忽略。标签 CI 的原生打包、两个已公证 macOS 安装包的启动检查、AppImage 启动、更新包签名验证和 OSS 发布均通过。最终 Windows 便携版通过真实拼音表格编辑、保存和撤销检查。其余人工平台验收、旧版签名升级及互操作用例按本次例外保留未验证状态。[验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.3-preflight.md)。

**完整变更对比：** https://github.com/willmove/markion/compare/v0.7.2...v0.7.3
