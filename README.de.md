<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>Natürlich schreiben. Dein Markdown behalten.</strong><br>Ein schneller, nativer Desktop-Markdown-Editor mit Rust + GPUI — ohne Electron, ohne eingebettete WebView, von täglichen Notizen bis zur Veröffentlichung.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>Herunterladen</strong></a> · <a href="#highlights">Highlights</a> · <a href="#performance">Leistung</a> · <a href="#recent-updates">Aktuelle Änderungen</a> · <a href="docs/user-guide.md">Handbuch</a></p>

![Markion unter Windows: gerendertes Markdown, Aufgaben und Tabelle zwischen Dateibaum und eigenständiger rechter Gliederung](docs/images/markion-workspace-windows.png)

<p align="center"><sub>Echte Windows-Aufnahme, v0.6.0-Entwicklungsbuild · <a href="docs/images/README.md">Screenshots und Beispielordner</a></sub></p>

<a id="highlights"></a>

## Warum Markion

| ⚡ Native Rust + GPUI-Geschwindigkeit | ✍️ Echtes visuelles Bearbeiten, 4 nahtlose Modi | 📁 Lokal zuerst, immer pures Markdown |
| --- | --- | --- |
| GPU-beschleunigte native Desktop-App ohne Electron- oder WebView-Ballast. Regionale inkrementelle Updates halten Bearbeitungen bei **0,64 ms P50** auf 100 KiB und bleiben selbst bei **1 MiB** flüssig. | Direkt im gerenderten Markdown schreiben — Tabellen, Codeblöcke, LaTeX-Formeln, Mermaid-Diagramme, Aufgaben, `/`-Befehle und Blockmenüs — und jederzeit verlustfrei zu Quelltext, geteilter Vorschau oder Lesen wechseln. | Gewöhnliche lokale `.md`-Dateien ohne Konto und ohne Lock-in. Eigenständige, größenverstellbare rechte **Gliederung** neben dem **Dateibaum**, plus Klartext, Konfigurationsdateien, JSON/YAML/TOML, Quelltext und eine integrierte Galerie für **Beispiele & Vorlagen**. |

| 📄 Word-, HTML-, ODT- & EPUB-Import; integrierter Multi-Format-Export | 🎨 Gemacht für Fokus und Lesekomfort | 🔒 Datenschutzfreundliche optionale Erweiterungen |
| --- | --- | --- |
| Lokalen `.docx`-Import mit Struktur, Listen, Tabellen, Formatierung und in LaTeX konvertierten Word-Formeln nutzen und `.html`-, `.odt`- und `.epub`-Dokumente als Markdown-Entwürfe öffnen; ohne externen Konverter direkt nach **PDF, Word (DOCX), HTML, LaTeX und PNG/JPEG** exportieren oder den lokalen **MarkNice**-Bereich für WeChat öffnen. | Eingebaute und eigene Themes, Schriftarten und Abstände je Oberfläche unter **Einstellungen → Darstellung**, Fokus- und Schreibmaschinenmodus, eigene Tastenkürzel und **8 UI-Sprachen**. | Integrierte **Git-Sicherung & Synchronisierung** mit Dateiverlauf und Konfliktwiederherstellung sowie ein optionaler **AI Agent** mit eigenem API-Schlüssel oder lokalen Modellen (**standardmäßig aus**). |

<a id="install"></a>

## Herunterladen und losschreiben

| Plattform | Downloads für v0.8.3 |
| --- | --- |
| **Windows x64** | [Installationsprogramm](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [Portables ZIP](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman (Arch/Omarchy)](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

Wenn `uname -m` den Wert `aarch64` ausgibt, wähle ein Linux-Paket für ARM64.

[Alle Versionen und Prüfinformationen](https://github.com/willmove/markion/releases)

- **Windows:** Installer ausführen oder ZIP entpacken. Noch keine Authenticode-Signatur; SmartScreen erfordert gegebenenfalls **Weitere Informationen → Trotzdem ausführen**.
- **macOS:** Öffne die passende DMG für Apple Silicon oder Intel, ziehe Markion in „Programme“ und starte es per Doppelklick. Beide DMGs sind mit Developer ID signiert und von Apple notarisiert. [Erster Start](docs/user-guide.md#install).
- **Linux:** AppImage ausführbar machen (`chmod +x markion*.AppImage`) und starten oder DEB/RPM/pacman installieren. Unter Arch Linux und Omarchy: `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`. Ohne FUSE: `--appimage-extract-and-run`.

Öffne eine Markdown-Datei oder einen Ordner oder stöbere direkt in der App unter **Hilfe → Beispiele und Vorlagen**. Wenn du den mitgelieferten Ordner direkt auf der Platte öffnest, **kopiere vor dem Bearbeiten den gesamten examples-Ordner einschließlich Bildern**. [Einstieg und Vorlagen](assets/examples/README.md).

## Ein Dokument, vier Arbeitsweisen

| Modus | Geeignet für |
| --- | --- |
| **Visuelles Bearbeiten** · Standard | In gerendertem Markdown schreiben und Text, Tabellen, Codeblöcke, Formeln und Diagramme direkt bearbeiten. |
| **Quelltext** | Volle, exakte Kontrolle über die gesamte Markdown-Syntax. |
| **Geteilte Vorschau** | Quelltext und Vorschau nebeneinander, optional mit synchronem Scrollen. |
| **Lesen** | Eine ruhige, ablenkungsfreie Ansicht ohne Bearbeitung. |

Cursorposition, Auswahl und Rückgängig-Verlauf bleiben beim Wechsel erhalten. [Tastenkürzel](docs/keyboard-shortcuts.md).

Im visuellen Editor bleiben die Syntaxzeichen für Überschriften, Listen, Zitate und Textformatierung auch beim Markieren und Kopieren ausgeblendet. Mit **Syntaxzeichen beim Bearbeiten anzeigen** in den Einstellungen werden sie am Cursor sichtbar. Bewegen Sie die Maus über ein Symbol im [Blockmenü](docs/verification/visual-writing/images/grip.png), um den Namen der Aktion zu sehen.

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Echtes Markion-Blockmenü: Überschriften, Listen, Blockaktionen und Inline-Formatierung"></p>
<p align="center"><sub>Blockmenü im visuellen Editor · echte Windows-Aufnahme, v0.6.0</sub></p>

| Vom Entwurf zur Ausgabe | Enthalten |
| --- | --- |
| **Technisches & wissenschaftliches Schreiben** | GFM-Tabellen mit Spaltenangleichung und Matrix-Einfügen, Syntaxhervorhebung mit optionalem Einklappen und Formatierung, LaTeX-Formeln, Mermaid-Diagramme, Fußnoten, Hinweisblöcke und navigierbare Gliederung. |
| **Vorhandene Inhalte übernehmen** | Lokaler DOCX-Import (erhält Struktur, Formatierung und Formeln), HTML/ODT/EPUB-Import als Markdown-Entwürfe und formatiertes Einfügen aus Word, Google Docs oder dem Web. [Word-Import](docs/word-import.md) |
| **Export und Veröffentlichung** | Markdown, HTML mit/ohne Stil, LaTeX, DOCX, PDF, PNG/JPEG und lokaler MarkNice-Arbeitsbereich für WeChat. [Veröffentlichung](docs/marknice-workspace.md) |
| **Bilder und Ressourcen** | Einfügen, Ziehen, lokal organisieren/kopieren/herunterladen oder Hochladen über PicGo und eigene Befehle. [Bildanleitung](docs/image-handling.md) |
| **Individuell einrichten** | Themes, Schriftarten, Zeilen-/Absatzabstände und Codeblock-Optionen unter **Einstellungen → Darstellung**; Fokus-/Schreibmaschinenmodus und eigene Tastenkürzel. |
| **Optionale Verbindungen** | Git-basierte Sicherung und Synchronisierung mit Dateiverlauf; AI Agent mit eigenem Schlüssel oder lokalen Modellen (**standardmäßig aus**). [Synchronisierung](docs/git-sync.md) · [KI](docs/ai-agent-guide.md) |

<a id="performance"></a>

## Nachprüfbare Leistung

**Historische Windows-Messung im Release-Build · 2026-11-11.** Intel Core Ultra 5 225U, ca. 31 GiB RAM; 100 lokale Änderungen pro Größe. Vergleich der **Modellverarbeitung**, ohne UI-Layout/paint und GPU-Darstellung.

| Gemischtes Markdown | Erster Modellaufbau | Bearbeitung P50 | Bearbeitung P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

Bei einem separaten Lauf mit **1080 System-Tastenereignissen** in einem 1-MiB-Dokument betrug Eingabe-Callback → Cursor-paint **26.63 ms P50 / 33.14 ms P95**. Hardware-/OS-Übertragung und GPU-Darstellung sind ausgeschlossen. Die Messungen stammen aus der Zeit vor v0.7.2. [Methode, Rohdaten und Reproduktion](docs/performance.md).

## Vor dem Start beachten

- Markdown bleibt die maßgebliche Quelle. Nicht unterstützte oder auf Byte-Ebene mehrdeutige Syntax nutzt konservative Quelltextbearbeitung. Keine verbundenen GFM-Zellen oder pixelgenauen Bildzuschnitte. [Abdeckung und Lücken](docs/visual-editing-quality.md).
- Integriertes PDF/DOCX benötigt keinen externen Konverter; optionales Pandoc fällt bei Fehlern auf den integrierten Export zurück. Die Wiedergabe unterscheidet sich je Format. Der MarkNice-Browserbereich folgt der Oberfläche seiner festgelegten Editorversion. Word-Import bleibt in der Sitzung und schreibt nicht nach Markion zurück; zur Übernahme **Copy MD** oder ausdrücklich Markdown speichern. Word und thematischer PDF-Druck im Browser unterscheiden sich vom nativen Export. Markdown-/PDF-/Bildimport und Beispielaktionen werden dort nicht angeboten.
- Der native Fenstertitel zeigt den aktiven Dateinamen hinter dem Markion-Namen an. Windows-Installationen, installierte macOS-`.app`-Bundles, Linux-AppImages sowie Linux-DEB/RPM/pacman-Pakete (über `pkexec`) unterstützen Minisign-geprüfte Updates in der App; andere Startarten öffnen einen Download. Diese Prüfung ist von der OS-Codesignatur getrennt.
- **README und Oberfläche in 8 Sprachen**: Englisch, vereinfachtes/traditionelles Chinesisch, Japanisch, Koreanisch, Französisch, Deutsch und Spanisch. Sprache unter **Einstellungen → Allgemein** wählen.

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## Aktuelle Änderungen

Highlights der neuesten veröffentlichten Version (**v0.8.3**)

| Highlight | Für deinen Schreiballtag |
| --- | --- |
| **Code-Sprachenmenü** | Sprache eines Codeblocks in der visuellen Bearbeitung durchsuchen und wählen (inklusive Nur Text und Mermaid) oder ein eigenes Token eingeben; nur das Sprach-Token wird ersetzt. |
| **Mermaid-Quelltext** | Mit `mmd` oder `mermaid-source` hervorgehobenen Quelltext statt eines Diagramms anzeigen. Vier äußere Backticks zeigen und kopieren das Beispiel inklusive innerer Zäune. |
| **Inline-Code-Umbruch** | Inline-Code mit Bindestrichen hat pro Zeilenabschnitt einen durchgehenden Hintergrund und natürlichen Abstand, ohne Innenabstände oder Nähte an Bindestrichen. |

[Versionshinweise v0.8.3](docs/release-notes/release-notes-v0.8.3.md) · [Alle Versionen](https://github.com/willmove/markion/releases) · [Projektstand und Prüfungen](docs/project-status.md)

## Bauen und beitragen

Der Markion-Quellcode verwendet GPUI 0.3.0 und `gpui_platform` aus dem eigenständigen GPUI-Projekt. [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

Installiere Rustup und die nativen Build-Werkzeuge deiner Plattform. Führe die folgenden Befehle im Repository-Stamm aus. Rustup verwendet die in `rust-toolchain.toml` festgelegte Version. [CI-Konfiguration](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[Handbuch / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [Fehler melden](https://github.com/willmove/markion/issues) · [Release-Ablauf](docs/release-process.md) · [MIT-Lizenz](LICENSE)
