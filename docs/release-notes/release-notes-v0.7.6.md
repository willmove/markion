# Markion v0.7.6

Markion 0.7.6 adds customizable Word publication layouts and improves editing, input, document recovery, and export reliability across desktop platforms.

## Changes

- Built-in and browser-based Word export now offer Standard, Report, and Compact presets, adjustable typography and tables, custom covers, contents and page fields, captions, Office Math, and landscape sections for wide diagrams.
- Word export preserves document metadata, footnote order, tables, equations, and diagrams more reliably. MarkNice preview, HTML, print, and Word output now handle front matter and footnotes consistently.
- Visual Edit preserves reading position, selections, conflict redo, and relative-link behavior. Fixes cover unclosed-fence crashes, nested code ownership, CRLF caret placement, multi-click selection, and repeated DOCX notes.
- Clipboard and input handling are more robust: Word bold survives rich-text paste, native panels keep paste out of background documents, and X11 XIM now synchronizes focus, candidate position, and input-context cleanup correctly.
- Word import and export receive additional layout and interoperability controls, including document-specific covers, table pagination, repeating headers, and editable numbering.

**Compatibility:** Existing documents and preferences carry over with no migration required. Both macOS DMGs are Developer ID signed and Apple notarized; drag Markion to Applications and open it normally. The Windows NSIS installer lacks Authenticode signing and may trigger SmartScreen.

**Downloads:** Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), Linux x86_64 (DEB/RPM/AppImage/pacman `.pkg.tar.zst`); see the attached assets. On Arch/Omarchy, install with `sudo pacman -U markion-0.7.6-1-x86_64.pkg.tar.zst`.

**Verification:** All 11 tagged workflow jobs passed on `ac27f07`, including workspace tests, four native builds, both notarized macOS installed-app launches, AppImage startup without a host Vulkan driver, seven updater signatures, GitHub publication, and OSS mirroring. All 18 Release assets and 21 OSS objects were verified, including both update manifests and matching signatures. Under release-specific exception **V076-EX-01**, the remaining native desktop/interoperability matrix and final-package/previous-version upgrade cases stay pending and are disclosed in the [verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/v0.7.5...v0.7.6

---

# Markion v0.7.6（中文说明）

Markion 0.7.6 新增可自定义的 Word 出版排版，并改进各桌面平台的编辑、输入、文档恢复和导出可靠性。

## 更新

- 内置及浏览器 Word 导出新增标准、报告和紧凑预设，支持字体与表格调整、自定义封面、目录与页码域、题注、Office 数学公式，以及宽图自动使用横向页面。
- Word 导出更可靠地保留文档元数据、脚注顺序、表格、公式和图表；MarkNice 的预览、HTML、打印及 Word 输出统一处理前言元数据和脚注。
- 可视化编辑改进阅读位置、选区、冲突重做和相对链接行为，修复未闭合围栏崩溃、嵌套代码归属、CRLF 光标定位、多击选择和 DOCX 重复脚注等问题。
- 剪贴板与输入更稳健：保留 Word 富文本粗体，避免原生面板粘贴误写后台文档，并修正 X11 XIM 的焦点同步、候选窗定位和输入上下文清理。
- Word 导入与导出增加更多排版及互操作控制，包括文档独立封面、表格分页、重复表头和可编辑编号。

**兼容性：** 现有文档和偏好设置可直接沿用，无需迁移。两种 macOS DMG 均通过 Developer ID 签名和 Apple 公证，拖入「应用程序」后正常打开即可。Windows NSIS 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载：** Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）、Linux x86_64（DEB/RPM/AppImage/pacman `.pkg.tar.zst`），见附件。Arch/Omarchy 使用 `sudo pacman -U markion-0.7.6-1-x86_64.pkg.tar.zst` 安装。

**验证：** `ac27f07` 标签工作流的 11 个作业全部通过，包括工作区测试、四个原生构建、两种 macOS 公证安装启动、无宿主 Vulkan 的 AppImage 启动、七份更新签名、GitHub 发布及 OSS 镜像。已核验全部 18 个 Release 附件和 21 个 OSS 对象，包括两套更新清单及一致的签名。依据本次发布例外 **V076-EX-01**，其余实机／互操作矩阵及正式包／旧版升级用例保持待验，并在[验收记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6-preflight.md)中披露。

**完整变更对比：** https://github.com/willmove/markion/compare/v0.7.5...v0.7.6
