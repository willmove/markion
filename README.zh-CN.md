<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>专注表达，掌控你的 Markdown。</strong><br>基于 Rust + GPUI 打造的原生桌面 Markdown 编辑器——无 Electron、无内嵌 WebView，从日常笔记、技术文档到文章发布一站完成。</p>

<p align="center"><a href="README.md">English</a> · <strong>简体中文</strong> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>立即下载</strong></a> · <a href="#highlights">核心亮点</a> · <a href="#performance">实测性能</a> · <a href="#recent-updates">近期更新</a> · <a href="docs/user-guide.md#simplified-chinese">使用指南</a></p>

![Windows 上的 Markion 正在编辑海岸观察笔记，文件树和大纲之间显示对齐表格与任务清单](docs/images/v0.9.0/zh-CN/edit.png)

<p align="center"><sub>Markion v0.9.0 Windows 便携版实机截图 · <a href="docs/images/README.md">截图来源与示例文档</a></sub></p>

<a id="highlights"></a>

## 为什么选择 Markion

| ⚡ Rust + GPUI 原生桌面应用 | ✍️ 真正的可视化编辑，四种模式无缝切换 | 📁 本地优先，文件始终属于你 |
| --- | --- | --- |
| 利用 GPU 绘制界面，编辑时只更新受影响的区域。[查看 Windows 性能实测](#performance)。 | 直接编辑排版后的正文、表格、代码、公式和图表，在可视化编辑、源码、分栏预览和阅读之间切换。选中文字可操作选区，点段首手柄可移动整段。 | 文稿以普通 `.md` 文件保存在本地，无需账户。左侧文件树与右侧大纲可同时打开，也能浏览文本、代码文件，或从**示例与模板**开始写作。 |

| 📄 学术级 Word 导入、HTML/ODT/EPUB 导入与免依赖多格式导出 | 🎨 为专注与美感打磨 | 🔒 隐私优先的可选扩展 |
| --- | --- | --- |
| 本地导入 `.docx`，保留标题书签、列表层级、表格与 Word 数学公式（自动转为 LaTeX），`.html`、`.odt`、`.epub` 文档可导入为 Markdown 草稿；无需外部转换器即可原生导出 **PDF、Word（DOCX）、HTML、LaTeX、PNG/JPEG**，并内置本地 **MarkNice** 公众号排版工作区。 | 内置与自定义主题，在**首选项 → 外观**中精细调整各编辑平面的字体、行距与段距；提供专注模式、打字机模式、自定义快捷键与 **8 种界面语言**。 | 内置 Git 驱动的**备份与同步**（支持版本历史与冲突恢复），以及支持自备 API Key 或本地模型的 **AI Agent**（**默认关闭**）。 |

<a id="install"></a><a id="安装"></a>

## 下载，即刻开始

> **已安装首批 v0.9.0？** 请重新下载对应安装包并安装，以修复拖选带格式文字时误选隐藏标记的问题。两批版本号相同，应用内更新可能不会提示。

| 平台 | v0.9.0 下载 |
| --- | --- |
| **Windows x64** | [安装程序](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x64-setup.exe) · [便携 ZIP](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x86_64.rpm) · [pacman（Arch/Omarchy）](https://github.com/willmove/markion/releases/download/v0.9.0/markion-0.9.0-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_aarch64.rpm) |

运行 `uname -m` 查看架构。若结果为 `aarch64`，请选择 Linux ARM64 安装包。

[GitHub 发布页](https://github.com/willmove/markion/releases/tag/v0.9.0) · [SHA-256 校验和](docs/verification/release-v0.9.0/sha256sums.txt) · [最终核验报告](docs/verification/release-v0.9.0/verification.md)

- **Windows**　运行安装程序或解压 ZIP。Windows 版暂无 Authenticode 签名，打开前请核对 SHA-256 校验和。
- **macOS：**下载与芯片对应的 Apple Silicon 或 Intel DMG，打开后将 Markion 拖入「应用程序」，双击即可启动。两个安装包均已通过 Developer ID 签名和 Apple 公证。[首次启动说明](docs/user-guide.md#安装)。
- **Linux：**为 AppImage 添加执行权限（`chmod +x markion*.AppImage`）后运行，或安装 DEB/RPM/pacman。Arch Linux 与 Omarchy 运行 `sudo pacman -U markion-0.9.0-1-x86_64.pkg.tar.zst`。无 FUSE 时可用 `--appimage-extract-and-run`。

打开任意 Markdown 文件或文件夹即可写作，也可以在应用内通过**帮助 → 示例与模板**直接浏览并试用示例。若直接从磁盘打开内置样例目录，请**先复制整个 examples 文件夹及其中的图片再编辑**。[上手与模板](assets/examples/README.md)。

## 一份文档，四种工作方式

| 模式 | 适合的场景 |
| --- | --- |
| **可视化编辑** · 默认 | 直接编辑排版后的正文、表格、代码块、公式与图表，输入 `/` 打开命令菜单。 |
| **源码** | 精确掌控全部 Markdown 语法。 |
| **分栏预览** | 源码与预览并排，可开启同步滚动。 |
| **阅读** | 干净、无干扰、不可编辑的阅读视图。 |

在工具栏选择**阅读**即可浏览文稿。点**返回编辑**回到之前的编辑模式和选区。阅读中点击大纲或定位搜索结果时，以新位置为准。在能精确定位到源码的正文上右击，选择**从这里编辑**即可从该处续写。

- 在可视化编辑中，点击标题开头、选择或复制正文时，标题、列表、引用和行内格式的标记默认保持隐藏。需要就地查看标记，可打开首选项中的**编辑时显示语法标记**。点块首打开[快捷菜单](docs/verification/visual-writing/images/grip.png)，悬停图标可查看操作名称。
- 在可视化或阅读模式展开模式菜单，可预览 800 px、44 em、全宽和已有的自定义行宽。点**应用**保存，Esc 放弃本次预览。详细排版中的行距也会影响源码。
- 右击正文，先操作已选文字。要改动鼠标下的整段，展开**此段落**或点段首手柄。手柄支持正文、H1–H6、列表、移动和创建副本。右键的**插入**保留 H1–H5 和下方插表。
- 通过**编辑 → 查找**或 Ctrl+F 查找。快捷键已自定义时以菜单显示为准。[快捷键说明](docs/keyboard-shortcuts.md)

<p align="center"><img src="docs/images/v0.9.0/zh-CN/read.png" width="860" alt="阅读模式中的 Mermaid 流程图和末段右键菜单里的“从这里编辑”"></p>
<p align="center"><sub>阅读时右击正文，从该处继续写作 · Windows v0.9.0</sub></p>

| 从构思到交付 | 已有能力 |
| --- | --- |
| **技术与学术写作** | GFM 表格（支持均分列宽与矩阵粘贴）、代码高亮（可选折叠与格式化）、LaTeX 公式、Mermaid 图表、脚注、提示块与可跳转大纲。 |
| **迁入既有内容** | 本地 DOCX 导入（保留结构、格式与公式），HTML/ODT/EPUB 可导入为 Markdown 草稿；粘贴 Word、Google Docs 或网页中的富文本。[Word 导入](docs/word-import.md) |
| **导出与发布** | Markdown、带样式/纯 HTML、LaTeX、DOCX、PDF、PNG/JPEG，以及本地 MarkNice 公众号排版工作区。[发布指南](docs/marknice-workspace.md) |
| **在 Word 中编辑 Mermaid** | 使用内置 DOCX 导出并启用图片嵌入，即可在 Word 里编辑受支持的流程图、时序图、类图、状态图和 ER 图的节点、文字与连线。宽图可以单独横排，后文恢复纵排。其他阅读器可显示备用图片。Word 中的修改仅保存在 DOCX 中。 |
| **在 PDF 中查看 Mermaid** | 内置 PDF 导出将支持的图表按比例缩放到单页，放大后仍保持矢量清晰度。若无法渲染，则保留可读源码。 |
| **图片与资源** | 粘贴、拖入、本地整理/复制/下载，或通过 PicGo、自定义命令上传。[图片指南](docs/image-handling.md) |
| **调整到顺手** | 在**首选项 → 外观**中配置主题、各编辑平面字体、行距/段距及代码块选项；支持专注/打字机模式与自定义快捷键。 |
| **按需连接工具** | Git 驱动的备份与同步及文件历史；支持自备密钥或本地模型的 AI Agent（**默认关闭**）。[同步](docs/git-sync.md) · [AI](docs/ai-agent-guide.md) |

<a id="performance"></a><a id="性能"></a>

## 有据可查的性能

**Windows release 构建历史实测 · 2026-11-11。**Intel Core Ultra 5 225U，约 31 GiB 内存；每种大小 100 次局部编辑。下表对比不同文档大小的**模型处理耗时**，不含界面排版、paint 或 GPU 呈现。

| 混合 Markdown | 首次模型构建 | 编辑 P50 | 编辑 P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

另一轮 1 MiB 文档的 **1080 次系统按键**实测中，应用输入回调 → 光标 paint 为 **P50 26.63 ms / P95 33.14 ms**，不含硬件/系统输入传输与 GPU 呈现。这些数据记录于 v0.7.2 发布前。[测试方法、原始数据与复现命令](docs/performance.md)。

## 开始前了解这些

- Markdown 始终是文档源数据；不支持或无法精确定位的语法保留源码编辑路径。暂不支持 GFM 合并单元格与图片像素裁剪。[覆盖范围与已知缺口](docs/visual-editing-quality.md)。
- 内置 PDF/DOCX 无需外部转换器；可选 Pandoc，失败时回退内置导出，不同格式保真度不同。MarkNice 浏览器工作区沿用固定版本的编辑器外观；Word 导入仅在当前会话生效、不写回 Markion，需**复制 MD**或显式保存 Markdown 带回。其 Word 导出和主题化打印 PDF 有别于原生导出；该工作区不提供 Markdown/PDF/图片导入与样例操作。
- 原生窗口标题栏在 Markion 品牌后显示当前文件名。Windows 安装版、已安装的 macOS `.app`、Linux AppImage 以及 Linux DEB/RPM/pacman（通过 `pkexec` 提权）均支持 Minisign 验证的应用内更新；其余场景回退浏览器下载。更新验证与操作系统代码签名不同。
- **8 种 README 与 8 种界面语言**：英语、简体/繁體中文、日语、韩语、法语、德语和西班牙语，可在**首选项 → 常规**中随时切换。

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## 近期更新

[Markion v0.9.0](https://github.com/willmove/markion/releases/tag/v0.9.0) · 2026-12-31

| 亮点 | 带来的改变 |
| --- | --- |
| **读写切换** | 读完回到原来的编辑选区，也可在另一段右击，选择**从这里编辑**。 |
| **带格式文字的拖选** | 正向或反向拖选后复制、剪切或替换文字，都能保留隐藏的 Markdown 格式标记。 |
| **表格光标定位** | 左对齐、居中、右对齐单元格中的鼠标定位、方向键移动和选区高亮都跟随显示文字，折行后也能准确定位。 |
| **Mermaid 导出** | 支持的图表可在 Word 中逐个编辑图形，也可在 PDF 中以矢量形式完整放入一页。 |

[v0.9.0 完整发布说明](docs/release-notes/release-notes-v0.9.0.md) · [全部历史版本](https://github.com/willmove/markion/releases) · [项目进展与验证记录](docs/project-status.md)

## 构建与贡献

Markion 源码使用独立项目发布的 GPUI 0.3.0 和 `gpui_platform`。视图菜单和文档标签会向桌面辅助技术提供名称、状态和操作。 [GPUI 官网](https://gpui.rs) · [上游仓库](https://github.com/zed-industries/gpui)

安装 Rustup 和平台原生构建工具，再在仓库根目录运行以下命令。Rustup 会使用 `rust-toolchain.toml` 指定的版本。 [构建环境](docs/user-guide.md#开发) · [CI 构建配置](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[完整使用指南](docs/user-guide.md#simplified-chinese) · [常见问题](docs/faq.md) · [反馈问题](https://github.com/willmove/markion/issues) · [发布流程](docs/release-process.md) · [MIT 许可证](LICENSE)
