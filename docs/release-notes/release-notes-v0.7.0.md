# Markion v0.7.0

This release introduces a calmer Compact interface, gets writing and restored sessions to the active document sooner, makes Mermaid diagrams easier to inspect, and refines editing preferences and platform reliability.

## Changes

- **Compact interface, clearer workspace.** Compact mode is now the default for fresh and migrated preferences while an explicit Standard layout choice is preserved. Menus, document tabs, sidebar controls, Outline and Preferences share a streamlined row; Paragraph and Format commands are separated, tabs have softer connected styling, and macOS extends the translucent backdrop through the title bar and secondary panes.
- **Start writing sooner.** A new session opens a blank editable draft with direct access to the examples gallery and Markdown tour. Launching a single file can hide Files until needed, and session restoration opens the active tab first while other tabs load asynchronously in their saved order.
- **Mermaid diagrams fit and stay useful.** Diagrams scale to the document column in Visual Edit, Split Preview and Read; a hover magnifier opens a scrollable full-size view. Viewport-driven rendering and cache-aware retention prevent unchanged diagrams from flickering back to loading under memory pressure.
- **More control over inline editing.** Punctuation-adjacent bold is enabled by default without changing source bytes, and the automatic selection formatting toolbar is opt-in and follows the actual selection. Display-formula insertion works from the ordinary block menu, long formula drafts wrap and scroll, and a Unicode-adjacent asterisk typing crash is fixed.
- **Better localized and Linux experiences.** Bundled guides and templates now have complete English, German, Spanish, French, Japanese, Korean and Traditional Chinese editions alongside Simplified Chinese. Ubuntu can associate the running window with the Markion icon, and Linux CJK text keeps legible italic/oblique styling through upright font fallback and synthesized slant.

**Compatibility:** No migration is required. Existing explicit layout and preference choices are retained. Both macOS DMGs are Developer ID signed and Apple notarized; drag Markion to Applications and open normally. Windows NSIS has no Authenticode signature, so SmartScreen may prompt.

**Downloads:** Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), Linux x86_64 (DEB/RPM/AppImage/pacman `.pkg.tar.zst`); see the attached assets. On Arch/Omarchy, run `sudo pacman -U markion-0.7.0-1-x86_64.pkg.tar.zst`.

**Verification:** Windows workspace tests passed (**2,461 passed / 0 failed / 5 ignored**), as did all four native packaging jobs, AppImage smoke, updater signing, both macOS signing/notarization pipelines and the Intel installed-app smoke. The final arm64 DMG and packaged app passed local signature/notarization checks and native callback replay. GitHub did not assign an arm64 runner to the tag smoke job in three attempts, so the Release was published manually from the successful tag artifacts; the tag workflow is not claimed as fully green. Real OS IME/browser/Word interoperability and previous-version signed upgrade chains were not executed. [Details](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.0-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/v0.6.5...v0.7.0

---

# Markion v0.7.0（中文说明）

本版本带来更沉静的紧凑界面，让新写作与会话恢复更快进入当前文档，改进 Mermaid 图表查看体验，并完善编辑偏好与平台可靠性。

## 更新

- **紧凑界面，工作区更清晰。** 新配置和缺少布局字段的旧配置默认使用紧凑模式，已明确选择的标准布局保持不变。菜单、文档标签页、侧栏控件、大纲与首选项共享精简的一行；段落与格式命令分组，标签页采用更柔和的衔接样式，macOS 的半透明背景贯穿标题栏与次要面板。
- **更快开始写作。** 新会话打开可立即输入的空白草稿，并可直接进入示例画廊与 Markdown 导览。打开单个文件时可按需隐藏文件树；会话恢复优先打开活动标签页，其余标签页按保存顺序异步加载。
- **Mermaid 图表适配并可放大。** 图表在可视化编辑、分割预览与阅读模式中适配文档栏宽，悬停放大镜可打开可滚动的大图。按视口调度渲染并优先保留可见缓存，避免未修改图表在内存压力下反复闪回加载状态。
- **行内编辑更可控。** 标点附近粗体规则默认启用且不改变源文字节；自动选区格式工具栏改为按需启用，并跟随实际选区。普通块菜单可正确插入独立显示公式，长公式草稿支持换行与滚动，并修复了多字节字符旁输入星号导致的崩溃。
- **本地化与 Linux 体验更完善。** 除简体中文外，内置指南和模板新增完整的英语、德语、西班牙语、法语、日语、韩语与繁体中文版本。Ubuntu 可正确关联运行窗口与 Markion 图标；Linux 中文等东亚文字在斜体/倾斜样式下通过正体字体回退与合成倾斜保持可读。

**兼容性：** 无需迁移，已明确保存的布局与偏好选择保持不变。两个 macOS DMG 均使用 Developer ID 签名并通过 Apple 公证，拖入「应用程序」后正常打开。Windows NSIS 没有 Authenticode 签名，可能出现 SmartScreen 提示。

**下载：** Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）、Linux x86_64（DEB/RPM/AppImage/pacman `.pkg.tar.zst`），见附件。Arch/Omarchy 运行 `sudo pacman -U markion-0.7.0-1-x86_64.pkg.tar.zst` 安装。

**验证：** Windows 工作区测试通过（**2461 passed / 0 failed / 5 ignored**），四个原生打包作业、AppImage 冒烟、更新签名、两个 macOS 签名/公证流程及 Intel 安装启动均通过。最终 arm64 DMG 与打包应用通过本地签名/公证检查和原生回调回放。GitHub 三次均未给标签冒烟作业分配 arm64 runner，因此本 Release 使用成功的标签产物手动发布，不声明标签工作流全部通过。真实操作系统 IME/浏览器/Word 互操作与旧版本签名升级链未执行，详见[验证记录](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.7.0-preflight.md)。

**完整变更对比：** https://github.com/willmove/markion/compare/v0.6.5...v0.7.0
