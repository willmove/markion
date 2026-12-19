# Markion v0.8.0

This release makes it easier to stay oriented in long drafts, pick up where you left off and check a document before sharing it.

## Changes

- Press Ctrl+P or ⌘P to open files and tabs. Type `#` to jump to a heading or `>` to run a command. Pin workspaces and resume reading after a restart.
- Try a distraction-free writing layout, preview typography changes and search across settings. In the Compact menu, Exit now sits below Help.
- Typing near the end of a long draft is more responsive. Source and Split views now follow the caret after keyboard navigation and paint selections and search highlights only where visible.
- Autosave waits for IME composition to finish. Cancelling input preserves undo history and the saved state. Switching between images and documents no longer crashes Split Preview.
- Before exporting PDF or DOCX, review missing images and jump to the source to fix them. MarkNice shows when the snapshot was taken and whether it includes unsaved edits.

**Compatibility** No manual migration is required. Both macOS DMGs are Developer ID signed and notarized. Drag Markion to Applications and open it normally. The Windows installer lacks Authenticode signing and may trigger SmartScreen.

**Downloads** Windows x64 (NSIS or ZIP), macOS Apple Silicon and Intel (DMG), Linux x86_64 (DEB, RPM, AppImage or pacman). On Arch or Omarchy, run `sudo pacman -U markion-0.8.0-1-x86_64.pkg.tar.zst`.

**Verification** Workspace tests and all [11 release jobs](https://github.com/willmove/markion/actions/runs/50412790057) passed. The Windows portable build passed long-draft and table save/undo checks. The macOS long-draft retest, remaining native, browser, WeChat and Office checks and signed upgrades are unverified under [exception V080-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.0-preflight.md).

[Full comparison](https://github.com/willmove/markion/compare/v0.7.7...v0.8.0)

---

# Markion v0.8.0（中文说明）

本版让长文编辑、回到上次阅读位置和分享前检查文档更方便。

## 更新

- 按 Ctrl+P 或 ⌘P 快速打开文件、切换标签，输入 `#` 跳到标题，输入 `>` 执行命令。还可以固定工作区，重启后从上次阅读的位置继续。
- 新增专注写作布局、排版预览和跨分类设置搜索。紧凑菜单中的「退出」移到了「帮助」下方。
- 改善长文末尾连续输入的响应速度。源码和分栏视图在键盘跳转后会跟随光标，只绘制可见区域的选区和搜索高亮。
- 自动保存会等输入法组词结束。取消输入时保留原有撤销记录和保存状态。修复图片与文档标签切换时分栏预览可能崩溃的问题。
- 导出 PDF 或 DOCX 前可检查缺图并跳回原文修正。MarkNice 会显示快照时间，并提示是否包含未保存的修改。

**兼容性** 无需手动迁移。两种 macOS DMG 均通过 Developer ID 签名和 Apple 公证，拖入「应用程序」后正常打开即可。Windows 安装程序未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载** Windows x64（NSIS 或 ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux x86_64（DEB、RPM、AppImage 或 pacman）。Arch 或 Omarchy 用户可运行 `sudo pacman -U markion-0.8.0-1-x86_64.pkg.tar.zst` 安装。

**验证** 工作区测试及 [11 个发布作业](https://github.com/willmove/markion/actions/runs/50412790057)全部通过。Windows 正式便携版的长文和表格保存、撤销实测通过。macOS 长文复测、其余实机及浏览器、微信、Office 检查和签名升级按[本次例外 V080-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.0-preflight.md)保留待验状态。

[完整变更对比](https://github.com/willmove/markion/compare/v0.7.7...v0.8.0)
