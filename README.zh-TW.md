<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>專注表達，掌控你的 Markdown。</strong><br>以 Rust + GPUI 打造的原生桌面 Markdown 編輯器——無 Electron、無內嵌 WebView，從日常筆記、技術文件到文章發布一站完成。</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>繁體中文</strong> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>立即下載</strong></a> · <a href="#highlights">核心亮點</a> · <a href="#performance">實測效能</a> · <a href="#recent-updates">近期更新</a> · <a href="docs/user-guide.md#simplified-chinese">使用指南</a></p>

![Windows 實機截圖：檔案樹、視覺化 Markdown、任務列表與表格，以及獨立的右側大綱](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Windows 實機拍攝，v0.6.0 開發建置 · <a href="docs/images/README.md">截圖說明與示範文件</a></sub></p>

<a id="highlights"></a>

## 為什麼選擇 Markion

| ⚡ Rust + GPUI 原生快感 | ✍️ 真正的視覺化編輯，四種模式無縫切換 | 📁 本地優先，檔案始終屬於你 |
| --- | --- | --- |
| GPU 加速原生桌面應用，告別 Electron 與內嵌 WebView 負擔。區域局部增量更新讓 100 KiB 文件編輯中位數低至 **0.64 ms**，**1 MiB** 長文依然跟手。 | 在渲染後的介面中直接編輯正文、表格、程式碼區塊、LaTeX 公式、Mermaid 圖表與任務清單，搭配 `/` 斜線命令與區塊選單；隨時切換原始碼、分欄預覽或閱讀模式，保留游標、選區與復原歷史。 | 普通本地 `.md` 檔案，無需帳號，絕不鎖定。左側檔案樹與可獨立縮放的右側大綱並排協作，同時支援純文字、設定檔、JSON/YAML/TOML、原始碼與內建範例範本畫廊。 |

| 📄 學術級 Word 匯入、HTML/ODT/EPUB 匯入與免依賴多格式匯出 | 🎨 為專注與舒適打磨 | 🔒 隱私優先的可選擴充 |
| --- | --- | --- |
| 本地匯入 `.docx`，保留標題書籤、清單層級、表格與 Word 數學公式（自動轉為 LaTeX），`.html`、`.odt`、`.epub` 文件可匯入為 Markdown 草稿；無需外部轉換器即可原生匯出 **PDF、Word（DOCX）、HTML、LaTeX、PNG/JPEG**，並內建本地 **MarkNice** 公眾號排版工作區。 | 內建與自訂主題，在**偏好設定 → 外觀**中細調各編輯平面的字型、行距與段距；提供專注模式、打字機模式、自訂快捷鍵與 **8 種介面語言**。 | 內建 Git 驅動的**備份與同步**（支援版本歷史與衝突復原），以及支援自備 API Key 或本地模型的 **AI Agent**（**預設關閉**）。 |

<a id="install"></a>

## 下載，即刻開始

| 平臺 | v0.8.3 下載 |
| --- | --- |
| **Windows x64** | [安裝程式](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [便攜 ZIP](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman（Arch/Omarchy）](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

執行 `uname -m` 確認架構。若結果為 `aarch64`，請選擇 Linux ARM64 套件。

[全部版本與資源校驗資訊](https://github.com/willmove/markion/releases)

- **Windows：**執行安裝程式或解壓 ZIP。暫未提供 Authenticode 簽名，SmartScreen 可能需要選擇**更多資訊 → 仍要執行**。
- **macOS：**下載與晶片對應的 Apple Silicon 或 Intel DMG，開啟後將 Markion 拖到「應用程式」，按兩下即可啟動。兩個安裝檔皆已通過 Developer ID 簽署與 Apple 公證。[首次啟動說明](docs/user-guide.md#安装)。
- **Linux：**為 AppImage 新增執行權限（`chmod +x markion*.AppImage`）後執行，或安裝 DEB/RPM/pacman。Arch Linux 與 Omarchy 執行 `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`。無 FUSE 時可用 `--appimage-extract-and-run`。

開啟任意 Markdown 檔案或資料夾即可寫作，也可以在應用內透過**說明 → 範例與範本**直接瀏覽並試用範例。若直接從磁碟開啟內建樣例目錄，請**先複製整個 examples 資料夾及其中的圖片再編輯**。[上手與模板](assets/examples/README.md)。

## 一份文件，四種工作方式

| 模式 | 適合的場景 |
| --- | --- |
| **視覺化編輯** · 預設 | 在渲染後的 Markdown 中直接編輯正文、表格、程式碼區塊、公式與圖表。 |
| **原始碼** | 精確掌控全部 Markdown 語法。 |
| **分欄預覽** | 原始碼與預覽並排，可開啟同步滾動。 |
| **閱讀** | 乾淨、無干擾、不可編輯的閱讀檢視。 |

隨時切換模式，游標位置、選區與復原歷史完整保留。[快捷鍵](docs/keyboard-shortcuts.md)。

視覺化編輯預設隱藏標題、清單、引言和行內格式的語法標記。選取或複製文字時，標記仍會保持隱藏。需要在游標處查看語法時，請在偏好設定中開啟**編輯時顯示語法標記**。將滑鼠移到[區塊快捷選單](docs/verification/visual-writing/images/grip.png)的圖示上即可查看操作名稱。

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Markion 實機區塊選單：標題層級、列表、區塊操作與行內格式"></p>
<p align="center"><sub>視覺化編輯區塊選單 · Windows 實機拍攝，v0.6.0</sub></p>

| 從構思到交付 | 已有能力 |
| --- | --- |
| **技術與學術寫作** | GFM 表格（支援均分欄寬與矩陣貼上）、程式碼高亮（可選摺疊與格式化）、LaTeX 公式、Mermaid 圖表、腳註、提示塊與可跳轉大綱。 |
| **遷入既有內容** | 本地 DOCX 匯入（保留結構、格式與公式），HTML/ODT/EPUB 可匯入為 Markdown 草稿；貼上 Word、Google Docs 或網頁中的富文字。[Word 匯入](docs/word-import.md) |
| **匯出與發布** | Markdown、帶樣式/純 HTML、LaTeX、DOCX、PDF、PNG/JPEG，以及本地 MarkNice 公眾號排版工作區。[發布指南](docs/marknice-workspace.md) |
| **圖片與資源** | 貼上、拖入、本地整理/複製/下載，或透過 PicGo、自訂命令上傳。[圖片指南](docs/image-handling.md) |
| **調整到順手** | 在**偏好設定 → 外觀**中配置主題、各編輯平面字型、行距/段距及程式碼區塊選項；支援專注/打字機模式與自訂快捷鍵。 |
| **按需連線工具** | Git 驅動的備份與同步及檔案歷史；支援自備金鑰或本地模型的 AI Agent（**預設關閉**）。[同步](docs/git-sync.md) · [AI](docs/ai-agent-guide.md) |

<a id="performance"></a>

## 有據可查的效能

**Windows release 建置歷史實測 · 2026-11-11。**Intel Core Ultra 5 225U，約 31 GiB 記憶體；每種大小 100 次局部編輯。下表對比不同文件大小的**模型處理耗時**，不含介面排版、paint 或 GPU 呈現。

| 混合 Markdown | 首次模型建置 | 編輯 P50 | 編輯 P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

另一輪 1 MiB 文件的 **1080 次系統按鍵**實測中，應用輸入回呼 → 游標 paint 為 **P50 26.63 ms / P95 33.14 ms**，不含硬體/系統輸入傳輸與 GPU 呈現。這些數據記錄於 v0.7.2 發布前。[測試方法、原始資料與重現命令](docs/performance.md)。

## 開始前瞭解這些

- Markdown 始終是文件源資料；不支援或無法精確定位的語法保留原始碼編輯路徑。暫不支援 GFM 合併儲存格與圖片像素裁剪。[覆蓋範圍與已知缺口](docs/visual-editing-quality.md)。
- 內建 PDF/DOCX 無需外部轉換器；可選 Pandoc，失敗時回退內建匯出，不同格式保真度不同。MarkNice 瀏覽器工作區沿用固定版本的編輯器外觀；Word 匯入僅在當前會話生效、不寫回 Markion，需**複製 MD**或顯式儲存 Markdown 帶回。其 Word 匯出和主題化列印 PDF 有別於原生匯出；該工作區不提供 Markdown/PDF/圖片匯入與樣例操作。
- 原生視窗標題列在 Markion 品牌後顯示目前檔案名稱。Windows 安裝版、已安裝的 macOS `.app`、Linux AppImage 與 Linux DEB/RPM/pacman（透過 `pkexec` 提權）均支援 Minisign 驗證的應用內更新；其餘情境回退瀏覽器下載。更新驗證與作業系統程式碼簽名不同。
- **8 種 README 與 8 種介面語言**：英語、簡體/繁體中文、日語、韓語、法語、德語和西班牙語，可在**偏好設定 → 一般**中隨時切換。

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## 近期更新

最新正式版本 **v0.8.3** 的主要更新

| 亮點 | 帶來的改變 |
| --- | --- |
| **程式碼語言選單** | 可視編輯裡可搜尋並選擇程式碼區塊語言（含純文字、Mermaid），也可直接輸入自訂語言標記，只替換語言部分。 |
| **Mermaid 原始碼** | 用 `mmd` 或 `mermaid-source` 標籤可顯示語法高亮原始碼而不繪製圖表；外層用四個反引號可展示並複製含內層圍欄的完整範例。 |
| **行內程式碼折行** | 含連字號的行內程式碼折行後每段背景連續、字距自然，連字號處不再有內邊距或斷裂縫隙。 |

[v0.8.3 完整發布說明](docs/release-notes/release-notes-v0.8.3.md) · [全部歷史版本](https://github.com/willmove/markion/releases) · [專案進展與驗證記錄](docs/project-status.md)

## 建置與貢獻

Markion 原始碼使用獨立專案發布的 GPUI 0.3.0 和 `gpui_platform`。 [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

安裝 Rustup 與平臺原生建置工具後，在儲存庫根目錄執行下列指令。Rustup 會使用 `rust-toolchain.toml` 指定的版本。 [CI 建置配置](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[完整使用指南](docs/user-guide.md#simplified-chinese) · [常見問題](docs/faq.md) · [回報問題](https://github.com/willmove/markion/issues) · [發布流程](docs/release-process.md) · [MIT 授權條款](LICENSE)
