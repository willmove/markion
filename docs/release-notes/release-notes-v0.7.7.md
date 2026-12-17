# Markion v0.7.7

This patch makes opening complex Markdown documents and exporting deeply nested lists more reliable.

## Changes

- If another instance stops responding during startup, Markion limits the wait and opens the requested files locally.
- Large HTML blocks, repeated headings and paragraphs with images require fewer scans. Extreme HTML table spans are capped at 1,000 rows or columns to prevent crashes.
- LaTeX export handles deeply nested lists without exhausting the call stack.

**Compatibility** No migration is required. Both macOS DMGs are Developer ID signed and notarized. Drag Markion to Applications and open it normally. The Windows installer lacks Authenticode signing and may trigger SmartScreen.

**Downloads** Windows x64 (NSIS or ZIP), macOS Apple Silicon and Intel (DMG), Linux x86_64 (DEB, RPM, AppImage or pacman). On Arch or Omarchy, run `sudo pacman -U markion-0.7.7-1-x86_64.pkg.tar.zst`.

**Verification** All [11 release jobs](https://github.com/willmove/markion/actions/runs/50031739324) passed. Apple Silicon tests covered Pinyin, save and undo, and LaTeX export of a 10,000-level list. The remaining manual platform, browser, WeChat, Office and upgrade checks are covered by [one-time exception V077-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.7-preflight.md).

[Full comparison](https://github.com/willmove/markion/compare/v0.7.6...v0.7.7)

---

# Markion v0.7.7（中文说明）

本次补丁提升了打开复杂 Markdown 文档和导出深层列表时的稳定性。

## 更新

- 启动时若其他实例无响应，Markion 会在有限等待后直接在本机窗口打开指定文件。
- 减少大型 HTML 块、重复标题和图文混排段落的重复扫描。HTML 表格单元格的行、列跨度上限均为 1,000，避免异常数值引发崩溃。
- 修复了导出深层嵌套列表到 LaTeX 时可能因调用栈耗尽而崩溃的问题。

**兼容性** 无需迁移。两种 macOS DMG 均通过 Developer ID 签名和 Apple 公证，拖入「应用程序」后正常打开即可。Windows 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载** Windows x64（NSIS 或 ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux x86_64（DEB、RPM、AppImage 或 pacman）。Arch 或 Omarchy 用户可运行 `sudo pacman -U markion-0.7.7-1-x86_64.pkg.tar.zst` 安装。

**验证** [11 个发布作业](https://github.com/willmove/markion/actions/runs/50031739324)全部通过。Apple Silicon 实机已验证拼音输入、保存与撤销、一万层列表的 LaTeX 导出。其余跨平台实机、浏览器、微信、Office 和升级检查按[本次例外 V077-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.7-preflight.md)保留待验状态。

[完整变更对比](https://github.com/willmove/markion/compare/v0.7.6...v0.7.7)
