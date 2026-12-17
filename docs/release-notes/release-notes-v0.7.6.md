# Markion v0.7.6

The December 17 rebuild fixes a freeze that could leave Markion unresponsive when opening a file or restoring a session.

**Already using 0.7.6?** Save your work, quit Markion, and download and reinstall the package for your platform below. The version number is unchanged, so Check for Updates will not offer this fix. If you use a portable build, replace it with the new download.

## Changes

- Preview and table parsing now finish even when an HTML or SVG fragment ends partway through a tag. [Rebuild changes](https://github.com/willmove/markion/compare/ac27f07920f09821d30c12eb72ed310844753d44...v0.7.6)
- Word export includes customizable layouts and better handling of tables, equations, diagrams and footnotes.
- Visual Edit preserves selections and reading position more reliably. Other fixes cover unclosed code fences, rich-text paste and X11 input methods.

**Compatibility** — Documents and preferences need no migration. Both macOS DMGs are Developer ID signed and Apple notarized. Drag Markion to Applications and open it normally. The Windows installer lacks Authenticode signing and may trigger SmartScreen.

**Downloads** — Windows x64 (NSIS/ZIP), macOS Apple Silicon and Intel (DMG), Linux x86_64 (DEB/RPM/AppImage/pacman). On Arch/Omarchy, use `sudo pacman -U markion-0.7.6-1-x86_64.pkg.tar.zst`.

**Verification** — [All 11 release jobs](https://github.com/willmove/markion/actions/runs/49966513410) passed on `1112821`, including macOS and AppImage launches and seven signature checks. Both freeze cases passed on the Windows portable build. [Rebuilt package hashes](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6/rebuild-public-verification.json) match across GitHub and OSS. Remaining native, interoperability, final-package and upgrade tests are pending under [exception V076-EX-02](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6-preflight.md).

[Full comparison](https://github.com/willmove/markion/compare/v0.7.5...v0.7.6)

---

# Markion v0.7.6（中文说明）

12 月 17 日重新构建的 v0.7.6 修复了打开文件或恢复上次会话时可能导致窗口无响应的问题。

**已经安装 0.7.6 的用户请手动重装。** 保存工作并退出 Markion，然后从下方重新下载对应平台的安装包并安装。版本号保持不变，应用内「检查更新」不会提示此次修复。便携版用户请用新下载的程序替换旧版。

## 更新

- 即使 HTML 或 SVG 片段在标签中间截断，预览和表格解析也能正常结束。[本次重发差异](https://github.com/willmove/markion/compare/ac27f07920f09821d30c12eb72ed310844753d44...v0.7.6)
- Word 导出支持自定义排版，改进表格、公式、图表和脚注的处理。
- 可视化编辑能更可靠地保留选区和阅读位置，并修复未闭合代码围栏、富文本粘贴和 X11 输入法相关问题。

**兼容性**　文档和偏好设置无需迁移。两种 macOS DMG 均通过 Developer ID 签名和 Apple 公证，拖入「应用程序」后正常打开即可。Windows 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载**　Windows x64（NSIS/ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux x86_64（DEB/RPM/AppImage/pacman）。Arch/Omarchy 用户可运行 `sudo pacman -U markion-0.7.6-1-x86_64.pkg.tar.zst` 安装。

**验证**　`1112821` 的 [11 个发布作业](https://github.com/willmove/markion/actions/runs/49966513410)全部通过，包括 macOS 和 AppImage 启动及七份签名检查。Windows 便携版通过两项挂死复测。GitHub 与 OSS 的[重发包校验值](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6/rebuild-public-verification.json)一致。其余实机、互操作、正式包和升级测试按[本次例外 V076-EX-02](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.6-preflight.md)保留待验状态。

[完整变更对比](https://github.com/willmove/markion/compare/v0.7.5...v0.7.6)
