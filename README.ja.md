<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>自然に書いて、Markdownを自分の手に。</strong><br>Rust + GPUI製の高速ネイティブデスクトップMarkdownエディター。Electronも内蔵WebViewも不要で、メモから技術文書・記事公開まで完結します。</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>日本語</strong> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>ダウンロード</strong></a> · <a href="#highlights">主な特長</a> · <a href="#performance">実測性能</a> · <a href="#recent-updates">最近の更新</a> · <a href="docs/user-guide.md">使い方</a></p>

![Windows版Markionの実機画面：ファイルツリーと独立した右側アウトラインの間にMarkdown、タスク、表を表示](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Windows実機画面、v0.6.0開発ビルド · <a href="docs/images/README.md">スクリーンショットとサンプル</a></sub></p>

<a id="highlights"></a>

## Markionを選ぶ理由

| ⚡ Rust + GPUIのネイティブ高速動作 | ✍️ 本格ビジュアル編集と4モード切替 | 📁 ローカル完結、標準Markdownそのまま |
| --- | --- | --- |
| ElectronやWebViewを使わないGPUアクセラレーション対応のネイティブアプリ。局所インクリメンタル更新により、100 KiB文書で**編集P50 0.64 ms**、**1 MiB**の長文でも軽快に動作します。 | 表、コードブロック、LaTeX数式、Mermaid図、タスクリスト、`/`コマンドやブロックメニューをレンダリング画面上で直接編集。ソース・分割プレビュー・閲覧へカーソル位置や取り消し履歴を保ったまま即座に切り替えられます。 | 通常のローカル`.md`ファイルのまま保存され、アカウントやロックインは不要。ファイルツリーと独立した幅調整可能な右側**アウトライン**に加え、プレーンテキスト・設定ファイル・JSON/YAML/TOML・ソースコードやアプリ内**サンプルとテンプレート**ギャラリーも備えています。 |

| 📄 Word・HTML・ODT・EPUB取り込み＆単体で多形式書き出し | 🎨 集中と読みやすさのための細部設計 | 🔒 プライバシー重視の任意拡張 |
| --- | --- | --- |
| ローカル`.docx`を見出し・リスト・表・書式・Word数式（LaTeX変換）ごと取り込み、`.html`・`.odt`・`.epub`文書はMarkdown下書きとして読み込みます。外部変換器なしで**PDF、Word（DOCX）、HTML、LaTeX、PNG/JPEG**へ直接書き出せ、WeChat向けローカル**MarkNice**ワークスペースも内蔵。 | 内蔵・カスタムテーマ、**設定 → 外観**での表示面別フォント・行間・段落間隔、集中・タイプライターモード、カスタムショートカット、**8言語UI**に対応。 | 履歴表示と競合解決を備えたGit**バックアップと同期**、および自身のAPIキーやローカルモデルを使う**AI Agent**（**初期状態で無効**）を必要なときだけ有効化できます。 |

<a id="install"></a>

## ダウンロードして書き始める

| 環境 | v0.8.3のダウンロード |
| --- | --- |
| **Windows x64** | [インストーラー](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [ポータブルZIP](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman（Arch/Omarchy）](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

`uname -m` の結果が `aarch64` の場合は Linux ARM64 用のパッケージを選んでください。

[全リリースと検証情報](https://github.com/willmove/markion/releases)

- **Windows：**インストーラーを実行、またはZIPを展開します。Authenticode署名は未対応のため、SmartScreenで**詳細情報 → 実行**が必要な場合があります。
- **macOS：**お使いのMacに合ったApple SiliconまたはIntel用のDMGを開き、Markionを「アプリケーション」へドラッグしてダブルクリックします。どちらのDMGもDeveloper IDで署名済みかつAppleの公証を受けています。[初回起動](docs/user-guide.md#install)。
- **Linux：**AppImageに実行権限を付けて起動（`chmod +x markion*.AppImage`）、またはDEB/RPM/pacmanをインストールします。Arch LinuxとOmarchyでは`sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`を実行します。FUSEがない場合は`--appimage-extract-and-run`を使えます。

Markdownファイルかフォルダーを開くだけで始められ、アプリ内の**ヘルプ → サンプルとテンプレート**からすぐに試すこともできます。ディスク上の同梱フォルダーを直接編集する場合は、**画像を含むexamplesフォルダー全体をコピーしてから編集してください**。[入門とテンプレート](assets/examples/README.md)。

## ひとつの文書、4つの使い方

| モード | 用途 |
| --- | --- |
| **ビジュアル編集**・既定 | 表示されたMarkdown上で本文、表、コードブロック、数式、図を直接編集。 |
| **ソース** | Markdown構文を細部まで正確に操作。 |
| **分割プレビュー** | ソースとプレビューを並べ、任意でスクロールを同期。 |
| **閲覧** | 編集しない、すっきりした読書用ビュー。 |

切り替えてもカーソル位置、選択範囲、取り消し履歴を維持します。[ショートカット](docs/keyboard-shortcuts.md)。

ビジュアル編集では、見出し、リスト、引用、文字装飾の記号は、選択時やコピー時も非表示のままです。カーソル位置の記号を確認するには、環境設定で**編集中に記法を表示**をオンにします。[ブロックメニュー](docs/verification/visual-writing/images/grip.png)のアイコンにポインターを合わせると、操作名が表示されます。

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Markionの実機ブロックメニュー：見出し、リスト、ブロック操作、インライン書式"></p>
<p align="center"><sub>ビジュアル編集のブロックメニュー · Windows実機画面、v0.6.0</sub></p>

| 下書きから完成まで | できること |
| --- | --- |
| **技術・学術文書** | 列幅均等化やマトリクス貼り付け対応のGFM表、任意折りたたみ・整形対応のコード強調、LaTeX数式、Mermaid図、脚注、コールアウト、移動できるアウトライン。 |
| **既存の文書を取り込む** | ローカルDOCX取り込み（構造・書式・数式を保持）、HTML/ODT/EPUBのMarkdown下書き取り込み、Word・Google Docs・Webのリッチテキスト貼り付け。[Word取り込み](docs/word-import.md) |
| **書き出しと公開** | Markdown、装飾付き/プレーンHTML、LaTeX、DOCX、PDF、PNG/JPEG、WeChat用のローカルMarkNiceワークスペース。[公開ガイド](docs/marknice-workspace.md) |
| **画像とリソース** | 貼り付け、ドロップ、ローカル整理/コピー/ダウンロード、PicGoや独自コマンドによるアップロード。[画像ガイド](docs/image-handling.md) |
| **好みに合わせる** | **設定 → 外観**でテーマ、表示面ごとのフォント・行間・段落間隔やコードブロックを設定。集中・タイプライターモード、独自ショートカットも。 |
| **必要なときだけ接続** | ファイル履歴付きGitバックアップと同期、自分のAPIキーやローカルモデルを使うAI Agent（**初期状態で無効**）。[同期](docs/git-sync.md) · [AI](docs/ai-agent-guide.md) |

<a id="performance"></a>

## 根拠を確認できる性能

**Windows releaseビルドの過去の実測 · 2026-11-11。**Intel Core Ultra 5 225U、約31 GiB RAM、各サイズ100回の局所編集。文書サイズによる**モデル処理時間**を比較しており、UIレイアウト・paint・GPU表示は含みません。

| 混合Markdown | 初回モデル構築 | 編集P50 | 編集P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

別の1 MiB文書で**1080回のシステムキー入力**を測定した結果、アプリの入力コールバック → キャレットpaintは**P50 26.63 ms / P95 33.14 ms**でした。ハードウェア/OSの入力伝達とGPU表示は除きます。これらの測定はv0.7.2のリリース前に実施しました。[方法・生データ・再現手順](docs/performance.md)。

## 使い始める前に

- Markdownが文書の正本です。未対応またはバイト境界が曖昧な構文は慎重なソース編集を使います。GFMの結合セルと画像のピクセル切り抜きは未対応。[対応範囲と残る課題](docs/visual-editing-quality.md)。
- 内蔵PDF/DOCXに外部変換器は不要。任意のPandocが失敗すると内蔵へ戻り、再現度は形式により異なります。ブラウザーのMarkNiceは固定版の編集画面に沿っています。Word取り込みはセッション内のみでMarkionへ書き戻さず、戻すには**Copy MD**か明示的なMarkdown保存が必要です。ブラウザーのWordとテーマ付き印刷PDFはネイティブ書き出しとは異なります。このワークスペースではMarkdown/PDF/画像の取り込みやサンプル操作は提供しません。
- ネイティブウィンドウのタイトルバーにはMarkionブランド名に続けて現在のファイル名が表示されます。Windowsインストール版、インストール済みmacOS `.app`、Linux AppImage、およびLinux DEB/RPM/pacman（`pkexec`経由）はMinisign検証後のアプリ内更新に対応し、それ以外はブラウザダウンロードにフォールバックします。更新検証とOSのコード署名は別です。
- **READMEとUIは8言語**：英語、簡体字/繁体字中国語、日本語、韓国語、フランス語、ドイツ語、スペイン語。**設定 → 一般**から切り替えられます。

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## 最近の更新

最新公開バージョン **v0.8.3** の主な変更点

| 注目ポイント | 書きやすくなる変化 |
| --- | --- |
| **コード言語メニュー** | ビジュアル編集でコードブロックの言語を検索・選択（プレーンテキストや Mermaid を含む）したり、独自の言語タグを入力したりできます。変更されるのは言語部分だけです。 |
| **Mermaid ソース** | フェンスを `mmd` や `mermaid-source` にすると、図ではなく色付きのソースを表示します。外側をバッククォート4つにすれば、内側のフェンスを含む例を表示・コピーできます。 |
| **インラインコードの折り返し** | ハイフン入りのインラインコードは折り返しても行ごとに背景が連続し、自然な字間になり、ハイフン部分に内側余白や隙間が出ません。 |

[v0.8.3 リリースノート](docs/release-notes/release-notes-v0.8.3.md) · [全リリース](https://github.com/willmove/markion/releases) · [開発状況と検証記録](docs/project-status.md)

## ビルドと貢献

Markion のソースコードは、独立した GPUI プロジェクトが公開する GPUI 0.3.0 と `gpui_platform` を使います。 [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

Rustup と各環境のネイティブビルドツールをインストールし、リポジトリーのルートで次のコマンドを実行してください。Rustup は `rust-toolchain.toml` に指定されたバージョンを使用します。 [CI の設定](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[使い方 / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [不具合報告](https://github.com/willmove/markion/issues) · [リリース手順](docs/release-process.md) · [MITライセンス](LICENSE)
