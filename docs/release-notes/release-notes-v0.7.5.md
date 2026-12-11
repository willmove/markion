# Markion v0.7.5

Markion 0.7.5 gives documents more room in narrow windows and improves file opening, theme switching, and desktop accessibility.

## Changes

- The Files and Outline sidebars shrink as the window narrows. The Outline collapses first, and widening the window restores your layout.
- Opening Markdown from the file manager reuses a running Markion window by default. Files open in separate tabs, and opening a file already in the window focuses its tab. [#156](https://github.com/willmove/markion/issues/156)
- With **Follow system appearance** enabled, choose separate light and dark themes in **Preferences → Appearance**. [#155](https://github.com/willmove/markion/issues/155)
- Markdown thematic breaks render in place in both Visual Edit and Preview, including inside blockquotes.
- GPUI 0.3 exposes names, state, and actions for view modes and document tabs to assistive technology. On Linux, the renderer can use Vulkan or OpenGL and the packaged software Vulkan fallback remains available. [Linux graphics guide](https://github.com/willmove/markion/blob/v0.7.5/docs/linux-gpu-troubleshooting.md)

**Compatibility.** Existing documents and preferences carry over. If you have never chosen a tab-opening preference, files now open in new tabs. To restore reuse of clean tabs, enable **Open documents in current tab**. Drag the Developer ID-signed, Apple-notarized macOS app to Applications and open it normally. The Windows NSIS installer lacks Authenticode signing and may trigger SmartScreen.

**Downloads.** The attached assets provide Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), and Linux x86_64 (DEB/RPM/AppImage/pacman). On Arch/Omarchy, run `sudo pacman -U markion-0.7.5-1-x86_64.pkg.tar.zst`.

**Verification.** The workspace suite passed 2,547 tests, with five ignored. Native packaging, both notarized macOS launches, AppImage startup, signing, and the OSS mirror passed. Save and Undo were checked on the final Windows portable, DEB, and AppImage packages, including real Pinyin input on Windows. Previous Windows and AppImage clients accepted and staged the signed update. Full upgrade installation and remaining desktop and interoperability cases are listed in the v0.7.5 release exception. [Verification record](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.5-preflight.md)

**Full comparison.** [v0.7.4…v0.7.5](https://github.com/willmove/markion/compare/v0.7.4...v0.7.5)

---

# Markion v0.7.5（中文说明）

Markion 0.7.5 让窄窗口为文档留出更多空间，并改进文件打开、主题切换和桌面无障碍支持。

## 更新

- 窗口变窄时，文件与大纲侧栏随之收窄，大纲优先折叠。拉宽窗口后会恢复原来的布局。
- 从文件管理器打开 Markdown 时，默认复用正在运行的 Markion 窗口。多个文件分别打开到独立标签页，已打开的文件会直接切到对应标签页。 [#156](https://github.com/willmove/markion/issues/156)
- 启用**跟随系统外观**后，可在**首选项 → 外观**分别选择浅色与深色主题。 [#155](https://github.com/willmove/markion/issues/155)
- 可视化编辑与预览会在正确的位置显示 Markdown 分隔线，包括引用块内的分隔线。
- 升级到 GPUI 0.3 后，辅助技术可读取视图模式与文档标签的名称和状态，并执行对应操作。Linux 渲染支持 Vulkan 和 OpenGL，发行包仍提供软件 Vulkan 回退。 [Linux 图形排障指南](https://github.com/willmove/markion/blob/v0.7.5/docs/linux-gpu-troubleshooting.md)

**兼容性。** 现有文档和偏好设置可直接沿用。首次使用默认在新标签页打开文件。如需复用无未保存修改的标签页，请开启**在当前标签页打开文档**。macOS 应用已使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后即可正常打开。Windows NSIS 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载。** 附件提供 Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）和 Linux x86_64（DEB/RPM/AppImage/pacman）。Arch/Omarchy 使用 `sudo pacman -U markion-0.7.5-1-x86_64.pkg.tar.zst` 安装。

**验证。** 工作区测试 2,547 项通过、5 项忽略。原生打包、两种公证 macOS 安装包启动、AppImage 启动、更新包签名及 OSS 镜像检查均通过。正式 Windows 便携版、DEB 和 AppImage 均验证了保存与撤销，Windows 还验证了真实拼音输入。旧版 Windows 和 AppImage 客户端均接受并暂存了签名更新。完整升级安装和其余实机与互操作范围见 v0.7.5 单次验收例外。 [验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.5-preflight.md)

**完整变更对比。** [v0.7.4…v0.7.5](https://github.com/willmove/markion/compare/v0.7.4...v0.7.5)
