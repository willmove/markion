# Markion v0.8.3

Markion makes it easier to pick a code block's language and share Mermaid examples, and keeps inline code backgrounds clean when lines wrap.

## Changes

- **Fence language menu** — In Visual Edit, click the arrow next to a code block's language label to search or browse languages (including Plain text and Mermaid), or type a custom identifier. Choosing a language replaces only its token and keeps any extra fence options after it.
- **Mermaid source examples** — Label a fence `mmd` or `mermaid-source` to show syntax-highlighted Mermaid source instead of drawing a diagram (`mermaid` fences still render diagrams). Use four outer backticks to include the literal ```` ```mermaid ```` fences in a copyable example. Other Markdown readers may show `mmd` as plain text.
- **Inline code wrapping** — Inline code containing hyphens keeps continuous background and natural glyph spacing when it wraps, with padding and rounded corners only at the span edges.

**Compatibility:** No data migration is required. Both macOS DMGs are Developer ID signed and notarized. Drag Markion to Applications and open it normally. Windows packages lack Authenticode signing and may trigger SmartScreen.

**Downloads:** Windows x64 (NSIS or ZIP), macOS Apple Silicon and Intel (DMG), Linux ARM64 and x86_64 (DEB, RPM or AppImage). On x86_64 Arch or Omarchy, run `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`.

**Verification:** Local workspace tests (2,731 passed, 0 failed, 5 ignored) and the [native build, launch and signing checks](https://github.com/willmove/markion/actions/runs/52437219413) (attempt 1, all jobs successful) passed, and both public DMGs matched their native launch hashes and notarization checks. On Apple Silicon, candidate and final packages were checked with real keyboard and mouse input for Pinyin composition in body and last table cell, table row/cell edits and Undo/Redo, four-mode and Read-only boundaries, dirty-quit Cancel/Don't Save protection, language menu choices, Mermaid source and Copy output, and inline code wrapping/mapping. Other desktop and IME cases, clean installs and previous-version upgrades, external browser/WeChat/Office workflows, and the real-source DOCX matrix were not fully verified; one non-reproduced first-attempt table IME non-composition and active source-reveal inline-code shading were observed and disclosed. [Results and scoped exception V083-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.3-preflight.md)

[Full comparison](https://github.com/willmove/markion/compare/v0.8.2...v0.8.3)

---

# Markion v0.8.3（中文说明）

Markion 让选择代码块语言、分享 Mermaid 示例更方便，并让行内代码折行时的背景保持连续。

## 更新

- **代码语言菜单** — 在可视编辑中点击代码块语言标签旁的下拉箭头，即可搜索或浏览语言列表（含纯文本和 Mermaid），也可直接输入自定义标识。选择语言只替换语言标识本身，保留后面的其他围栏参数。
- **Mermaid 源码示例** — 把代码块标为 `mmd` 或 `mermaid-source` 即可显示高亮源码而不绘制图表（`mermaid` 围栏仍正常渲染图表）。外层使用四个反引号，可在示例中展示并一起复制 ```` ```mermaid ```` 围栏本身。其他 Markdown 阅读器可能把 `mmd` 当作纯文本代码显示。
- **行内代码折行** — 含连字符的行内代码折行后每行片段背景连续、字距自然，内边距和圆角只保留在行内代码两端。

**兼容性：** 无需迁移数据。两种 macOS DMG 均已通过 Developer ID 签名和 Apple 公证，将 Markion 拖入「应用程序」后正常打开即可。Windows 包未使用 Authenticode 签名，可能触发 SmartScreen 提示。

**下载：** Windows x64（NSIS 或 ZIP）、macOS Apple Silicon 和 Intel（DMG）、Linux ARM64 和 x86_64（DEB、RPM 或 AppImage）。x86_64 的 Arch 或 Omarchy 用户可运行 `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst` 安装。

**验证：** 本地工作区测试（2731 通过、0 失败、5 默认忽略）及[原生构建、启动与签名检查](https://github.com/willmove/markion/actions/runs/52437219413)（第 1 次运行全部作业成功）通过，两份公开 DMG 与原生启动任务哈希一致并通过公证复核。在 Apple Silicon 上，已用真实键鼠对候选包与正式包实测正文和表格末格拼音输入、表格行/格编辑与撤销重做、四模式与只读边界、脏文档退出取消/不保存保护、语言菜单选择、Mermaid 源码与复制结果、行内代码折行与源码映射。其他桌面和输入法用例、干净安装与旧版升级、浏览器／微信／Office 外部互操作、真实来源 DOCX 矩阵未完整验证；另如实披露了一次未复现的表格拼音首次未组合事件及聚焦源码态行内代码分段底色观察。[实测记录与本版例外 V083-EX-01](https://github.com/willmove/markion/blob/main/docs/verification/release-v0.8.3-preflight.md)

[完整变更对比](https://github.com/willmove/markion/compare/v0.8.2...v0.8.3)
