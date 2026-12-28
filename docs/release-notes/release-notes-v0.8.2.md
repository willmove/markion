# Markion v0.8.2

Markion now runs natively on ARM64 Linux desktops and can recover from more graphics failures at startup.

## Changes

- **Linux ARM64** — Choose a DEB, RPM or AppImage for your desktop. In-app updates select signed packages for the installed architecture and format.
- **Startup recovery** — If Wayland is unreachable or a graphics driver crashes or stalls before the first frame, Markion can try X11 or another renderer while keeping the file you opened.
- **Virtual desktops** — On CPU-only systems, Markion prefers OpenGL when the software options rank equally. It remembers a working configuration and provides `markion --diagnose` to [troubleshoot startup](https://github.com/willmove/markion/blob/v0.8.2/docs/linux-gpu-troubleshooting.md) without opening a window.

**Compatibility** No data migration is required. Both macOS DMGs are Developer ID signed and notarized. Drag Markion to Applications and open it normally. Windows packages lack Authenticode signing and may trigger SmartScreen.

**Downloads** Windows x64 (NSIS or ZIP), macOS Apple Silicon and Intel (DMG), Linux ARM64 and x86_64 (DEB, RPM or AppImage). On x86_64 Arch or Omarchy, run `sudo pacman -U markion-0.8.2-1-x86_64.pkg.tar.zst`.

**Verification** Workspace tests and [native builds and launch checks](https://github.com/willmove/markion/actions/runs/52223164921) passed. On Apple Silicon, the signed DMG passed Pinyin input, table editing, save and undo checks. Remaining desktop and IME cases, browser, WeChat and Office workflows, Pandoc exports, Finder first launch after download and previous-version upgrades are not fully verified. [Results and exception V082-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.2-preflight.md)

[Full comparison](https://github.com/willmove/markion/compare/v0.8.1...v0.8.2)

---

# Markion v0.8.2（中文说明）

Markion 现已原生支持 Linux ARM64 桌面，启动时遇到图形驱动故障也能自动尝试其他渲染方式。

## 更新

- **Linux ARM64**　新增 DEB、RPM 和 AppImage，应用内更新会按处理器架构和安装格式选择对应的签名包。
- **启动恢复**　如果无法连接 Wayland，或图形驱动在首帧显示前崩溃、卡住，Markion 会尝试可用的 X11 或其他渲染方式，继续打开指定文件。
- **虚拟桌面**　仅能使用 CPU 渲染时，同等条件下优先选择 OpenGL。Markion 会记住可用的配置，也可运行 `markion --diagnose` 在无窗口时[排查启动问题](https://github.com/willmove/markion/blob/v0.8.2/docs/linux-gpu-troubleshooting.md)。

**兼容性** 无需迁移数据。两种 macOS DMG 均已通过 Developer ID 签名和 Apple 公证，将 Markion 拖入「应用程序」后正常打开即可。Windows 包未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载** Windows x64（NSIS 或 ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux ARM64 和 x86_64（DEB、RPM 或 AppImage）。x86_64 的 Arch 或 Omarchy 用户可运行 `sudo pacman -U markion-0.8.2-1-x86_64.pkg.tar.zst` 安装。

**验证** 工作区测试及[原生构建与启动检查](https://github.com/willmove/markion/actions/runs/52223164921)通过。Apple Silicon 签名正式包已实测拼音输入、表格编辑、保存与撤销。其余桌面和输入法用例、浏览器／微信／Office 互操作、Pandoc 导出、浏览器下载后经 Finder 首次启动及旧版升级未完整验证。[实测记录与本版例外 V082-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.2-preflight.md)

[完整变更对比](https://github.com/willmove/markion/compare/v0.8.1...v0.8.2)
