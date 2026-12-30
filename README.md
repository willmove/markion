<a id="english"></a>

<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>Write naturally. Own your Markdown.</strong><br>A fast, native desktop Markdown editor built with Rust + GPUI — no Electron, no embedded WebView, from everyday notes to publication.</p>

<p align="center"><strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>Download</strong></a> · <a href="#highlights">Highlights</a> · <a href="#performance">Performance</a> · <a href="#recent-updates">Recent updates</a> · <a href="docs/user-guide.md">User guide</a></p>

![Markion on Windows: rendered Markdown, tasks and a table between the file tree and independent right outline](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Actual Windows capture, v0.6.0 development build · <a href="docs/images/README.md">Screenshots and sample workspace</a></sub></p>

<a id="highlights"></a>

## Why Markion

| ⚡ Native Rust + GPUI speed | ✍️ True Visual Edit, 4 seamless modes | 📁 Local-first, plain Markdown always |
| --- | --- | --- |
| GPU-accelerated desktop app with zero Electron or WebView overhead. Region-local incremental updates keep edits at **0.64 ms P50** on 100 KiB and responsive even on **1 MiB** documents. | Edit directly in rendered Markdown — tables, code blocks, LaTeX math, Mermaid diagrams, task lists, `/` commands and block menus — or switch instantly to Source, Split Preview or Read without losing your place or undo history. | Ordinary local `.md` files on disk, no account and no lock-in. Independent resizable right **Outline** alongside your **File Tree**, plus plain text, config files, JSON/YAML/TOML, source code and an in-app **Examples & Templates** gallery. |

| 📄 Word, HTML, ODT & EPUB import; built-in multi-format export | 🎨 Crafted for focus & comfort | 🔒 Privacy-first optional extensions |
| --- | --- | --- |
| Import local `.docx` files with headings, lists, tables, formatting and Word equations converted to LaTeX, and bring in `.html`, `.odt` and `.epub` documents as Markdown drafts; export directly to **PDF, Word (DOCX), HTML, LaTeX and PNG/JPEG** with no external converter, or use the local **MarkNice** workspace for WeChat publishing. | Built-in and custom themes, per-surface fonts and spacing in **Preferences → Appearance**, Focus and Typewriter modes, custom shortcuts and **8 UI languages**. | Built-in **Git Backup & Sync** with version history and conflict recovery, plus an optional **AI Agent** using your own API keys or local models (**off by default**). |

<a id="install"></a><a id="安装"></a>

## Download and start writing

| Platform | v0.8.3 downloads |
| --- | --- |
| **Windows x64** | [Installer](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [Portable ZIP](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman (Arch/Omarchy)](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

If `uname -m` prints `aarch64`, download a Linux ARM64 package.

[All releases and verification](https://github.com/willmove/markion/releases)

- **Windows:** run the installer or extract the ZIP. No Authenticode signature yet; SmartScreen may require **More info → Run anyway**.
- **macOS:** choose the Apple Silicon or Intel DMG for your Mac, drag Markion to Applications, then double-click to open. Both DMGs are Developer ID signed and Apple notarized. [First-launch details](docs/user-guide.md#install).
- **Linux:** make the AppImage executable (`chmod +x markion*.AppImage`) and run it, or install DEB/RPM/pacman. On Arch Linux and Omarchy, run `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`. Without FUSE, use `--appimage-extract-and-run`.

Open any Markdown file or folder to begin, or explore **Help → Examples and Templates** right inside the app. When opening the bundled folder directly on disk, **copy the entire examples folder, including images, before editing**. [Getting started](assets/examples/README.md).

<a id="editing-modes"></a><a id="编辑模式"></a>

## One document, four ways to work

| Mode | Best for |
| --- | --- |
| **Visual Edit** · default | Write in rendered Markdown; directly edit prose, tables, code blocks, math and diagrams. |
| **Source** | Full, exact control of Markdown syntax. |
| **Split Preview** | Source and rendered preview side by side, with optional synchronized scrolling. |
| **Read** | A clean, distraction-free, non-editing reading view. |

Pick a mode from the top bar. **Read** opens a temporary reading view. **Return to editing** restores your previous editing mode and selection, unless you navigated to a new location. Right-click a passage with an exact source mapping to **Edit from here**.

- Visual Edit keeps heading, list, quote and inline markers hidden while you move the caret, select or copy text. Turn on **Show syntax markers while editing** in Preferences to inspect markers at the caret. Click a block handle for [quick actions](docs/verification/visual-writing/images/grip.png) and hover over any icon for its name.
- In Visual or Read, open the mode menu to preview an 800 px column, 44 em, full width or your existing custom measure. Apply saves the choice. Escape discards the preview. Detailed typography includes line spacing shared with Source.
- Right-click text for selection actions. The named block submenu acts on the paragraph under the pointer. The block handle offers text, H1–H6, lists, movement and duplication. **Insert** retains H1–H5 and inserts tables below the target.
- Find is under **Edit → Find**. The menu shows the effective binding if you changed the [default shortcuts](docs/keyboard-shortcuts.md).

<p align="center"><img src="docs/verification/desktop-ui/images/standard.png" width="860" alt="Markion on Windows with the standard menu and reading controls"></p>
<p align="center"><sub>Windows desktop · <a href="docs/verification/desktop-ui/images/object.png">Context menu</a> · <a href="docs/verification/desktop-ui/images/dark.png">Dark reading view</a></sub></p>

<a id="documents-and-workspace"></a><a id="文档与工作区"></a>
<a id="markdown-editing-and-preview"></a><a id="markdown-编辑与预览"></a>
<a id="themes-languages-and-preferences"></a><a id="主题语言与偏好设置"></a>
<a id="export"></a><a id="导出"></a>
<a id="word-import"></a><a id="word-导入"></a>

| From first draft to delivery | Included |
| --- | --- |
| **Technical & academic writing** | GFM tables with column equalization and matrix paste, syntax-highlighted code with optional folding and formatting, LaTeX math, Mermaid diagrams, footnotes, callouts and a linked outline. |
| **Bring existing work** | Local DOCX import (preserving structure, styling and formulas), HTML/ODT/EPUB import to Markdown drafts, plus rich-text paste from Word, Google Docs or the web. [Word import](docs/word-import.md) |
| **Export and publish** | Markdown, styled/plain HTML, LaTeX, DOCX, PDF, PNG/JPEG and a local MarkNice workspace for WeChat publishing. [Publishing](docs/marknice-workspace.md) |
| **Mermaid in Word** | Choose the built-in DOCX exporter with image embedding enabled. In desktop Word, click inside a flowchart, sequence, class, state or ER diagram to edit its shapes, text and connectors. Sequence messages move independently of participant headers. ER multiplicities appear as text such as `0..*`. Other readers and diagrams outside the editable mapping can display an SVG or PNG picture. Word edits stay in the DOCX. |
| **Images and assets** | Paste, drop, organize/copy/download locally or upload through PicGo and custom commands. [Image guide](docs/image-handling.md) |
| **Make it yours** | Themes, per-surface fonts, line/paragraph spacing and code-block options in **Preferences → Appearance**; focus/typewriter modes and custom shortcuts. |
| **Optional connected tools** | Git-backed Backup and Sync with file history; AI Agent with your own key or local models (**off by default**). [Sync](docs/git-sync.md) · [AI](docs/ai-agent-guide.md) |

<a id="performance"></a><a id="性能"></a>

## Performance you can inspect

**Historical Windows release-build measurements · 2026-11-11.** Intel Core Ultra 5 225U, ~31 GiB RAM; 100 localized edits per size. This compares **model processing** across document sizes, excluding UI layout/paint and GPU presentation.

| Mixed Markdown | Initial model build | Edit P50 | Edit P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

In a separate **1080-system-key-event** run on a 1 MiB document, application callback → caret paint was **26.63 ms P50 / 33.14 ms P95**. It excludes hardware/OS delivery and GPU presentation. These measurements predate v0.7.2. [Method, raw data and reproduction](docs/performance.md).

<a id="current-limitations"></a><a id="当前限制"></a>

## Know before you start

- Markdown stays canonical; unsupported or byte-ambiguous syntax uses conservative source editing. GFM merged cells and image pixel cropping are unsupported. [Coverage and remaining gaps](docs/visual-editing-quality.md).
- Built-in PDF/DOCX need no external converter; optional Pandoc falls back to built-in export. Fidelity varies by format. The MarkNice browser workspace follows its pinned editor skin; Word import is session-local, never writes back, and requires **Copy MD** or an explicit Markdown save to bring work back. Its Word export and themed print-to-PDF differ from native export; Markdown/PDF/image import and sample actions are unavailable there.
- The native window title displays the active file name after the Markion brand. Windows installers, installed macOS `.app` bundles, Linux AppImages, and Linux DEB/RPM/pacman installations (via `pkexec`) support Minisign-verified in-app updates; non-updatable launches fall back to a browser download. Update verification is separate from OS code signing.
- **8 README and 8 UI languages:** English, Simplified/Traditional Chinese, Japanese, Korean, French, German and Spanish. Choose your UI language in **Preferences → General**.

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## Recent updates

Highlights from the latest published release (**v0.8.3**)

| Highlight | What it means for your writing |
| --- | --- |
| **Fence language menu** | Search and pick a fence language in Visual Edit (including Plain text and Mermaid), or type a custom tag. |
| **Mermaid source** | Label fences `mmd` or `mermaid-source` to show highlighted Mermaid source instead of a diagram. Four outer backticks can include the inner fences in a copyable example. |
| **Inline code wrapping** | Hyphenated inline code keeps continuous background and natural spacing on each wrapped line, without inner padding or seams at hyphens. |

[v0.8.3 release notes](docs/release-notes/release-notes-v0.8.3.md) · [All releases](https://github.com/willmove/markion/releases) · [Project status and verification](docs/project-status.md)

<a id="development"></a><a id="开发"></a>

## Build and contribute

Markion's source tree uses GPUI 0.3.0 and `gpui_platform` from the standalone project. The View menu and document tabs expose labels, state, and activation to desktop assistive technology. [GPUI homepage](https://gpui.rs) · [Upstream repository](https://github.com/zed-industries/gpui)

Install Rustup and your platform's build tools, then run these commands from the repository root. Rustup uses the version declared in `rust-toolchain.toml`. [Build prerequisites](docs/user-guide.md#development) · [CI build recipes](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

<a id="license"></a><a id="许可证"></a>

[User guide / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [Report a bug](https://github.com/willmove/markion/issues) · [Release process](docs/release-process.md) · [MIT license](LICENSE)

<a id="simplified-chinese"></a>

**[阅读完整简体中文介绍 →](README.zh-CN.md)**
