# Markion user guide · 使用指南

[English overview](../README.md) · [简体中文概览](../README.zh-CN.md)

Detailed workflows and configuration, retained from the project README. For a quick tour, start with the overview above. **The macOS DMGs for Apple Silicon and Intel are Developer ID signed and Apple notarized.**

<a id="english"></a>

<p align="center">
  <img src="../assets/markion-logo.svg" alt="Markion logo" width="128" height="128">
</p>

<p align="center">
  <strong>English</strong> · <a href="#simplified-chinese">简体中文</a> · <a href="../README.zh-TW.md">繁體中文</a> · <a href="../README.ja.md">日本語</a> · <a href="../README.ko.md">한국어</a> · <a href="../README.fr.md">Français</a> · <a href="../README.de.md">Deutsch</a> · <a href="../README.es.md">Español</a>
</p>

# Markion

Markion is a native desktop Markdown editor built with Rust and GPUI. It combines responsive source editing, a source-backed Visual Edit mode, live preview, workspace tools, and multi-format export in one lightweight application. Markdown remains the canonical document format—no Electron, Tauri, or WebView.


[AI Agent guide](ai-agent-guide.md) — Bring your own key or use local models; AI is off by default.

## Project progress (2026-11-17)

Visual Edit now has compact block controls, hover flyouts, exact selection clipboard actions, table row/column menus, in-cell Shift+Enter breaks, and bounded image Properties. Slash completion has compact H1–H5 controls and an optional popup; emoji completion shares its styling and shows up to 36 candidates. The outline can remain on the left or become an independent resizable right panel alongside Files. A fresh launch opens a blank draft. Click **Examples and Templates** on the sheet or in Help to browse the writing tour, five localized guides and twelve templates. With automatic sidebar layout, opening a file leaves more space for writing and opening a folder shows Files. A manual sidebar toggle is remembered. See [project status](project-status.md), [examples](../assets/examples/README.md), and the [release process](release-process.md) for current behavior, evidence, and remaining checks.

Find the published build at [latest stable release](https://github.com/willmove/markion/releases/latest); version preparation and publication follow the [release process](release-process.md).

## Install

Download the latest build from [GitHub Releases](https://github.com/willmove/markion/releases).

| Platform | Release packages | Target |
|---|---|---|
| Windows | NSIS `.exe` installer and portable `.zip` | x86_64 |
| Linux | `.deb`, `.rpm`, AppImage, and Arch/Omarchy-compatible pacman `.pkg.tar.zst` | x86_64 |
| Linux ARM64 | `_arm64.deb`, `_aarch64.rpm`, `_aarch64.AppImage` | aarch64 |
| macOS | DMGs containing the `.app` | Apple Silicon (arm64) and Intel (x64), macOS 11+ |

Windows releases can trigger SmartScreen. Choose **More info → Run anyway** if prompted. The macOS release notes show the signing and notarization status of each DMG. **Help → Check for Updates…** offers an actionable update prompt on every platform: tagged builds on Windows x86_64 NSIS, installed macOS `.app` bundles (Apple Silicon and Intel), Linux AppImages, and Linux DEB/RPM/pacman installations (via PolicyKit `pkexec`) get cryptographically verified (Minisign) in-app updates that refuse to start while any document has unsaved changes and relaunch automatically after installation. Launches outside an updatable bundle (such as a mounted macOS DMG, keyless local builds, or Linux installs without `pkexec`) fall back to opening the matching release asset in the system browser. On Arch Linux and Omarchy, first-time installation uses `sudo pacman -U markion-<version>-1-x86_64.pkg.tar.zst`; pacman resolves the declared runtime dependencies. Apple Silicon and Intel Macs each get a native DMG; a universal binary is not currently provided.

**macOS first launch.** A notarized DMG opens like any other Mac app: drag Markion to Applications and double-click it, and macOS asks once to confirm an app downloaded from the Internet. A build that is not notarized — including v0.6.1 — is refused by Gatekeeper after a browser download, usually as "Markion is damaged and can't be opened" (older macOS versions may instead say Apple "cannot check it for malicious software" and offer *System Settings → Privacy & Security → Open Anyway*). The file is not damaged; macOS blocks apps that Apple has not notarized. For such builds, download with `curl -LO` (curl does not set the quarantine flag), or clear the flag once after a browser download:

```bash
xattr -cr /Applications/Markion.app
```

Repeat the `xattr` command after each browser-downloaded update of a non-notarized build; prefix `sudo` if your install location requires it. The download itself is intact either way — the OSS mirror provides `sha256sums.txt`, and GitHub asset metadata also exposes SHA-256 digests.


Background checks run every five hours, including an overdue check after startup. **Preferences → General** enables automatic update downloads by default. Signed packages (Windows NSIS, installed macOS `.app`, Linux AppImage, and Linux DEB/RPM/pacman with `pkexec`) are staged first; choose **Restart and Update** or **Later**. Installation requires confirmation and rechecks unsaved documents. Non-updatable launches keep their browser-download path.

## Editing modes

Markion has four view modes. Visual Edit is the default.

- **Edit** — a focused raw Markdown source editor.
- **Visual Edit** — a WYSIWYG-first, source-backed surface. Prose stays rendered with progressive syntax reveal; ordinary fenced-code payloads, block math, registered diagrams (Mermaid), image Properties fields, and GFM table cells have exact direct editors. YAML front matter has a collapsible header editor, indented code has an indentation-preserving payload editor, and proven HTML entities render decoded text. Use whole-document Source mode for multiline/malformed images and byte-ambiguous image syntax; other unsupported syntax keeps conservative source-backed editing paths, tracked in the [Visual Edit WYSIWYG coverage matrix and roadmap](visual-editing-quality.md). A slash-command palette and a compact right-click block context menu offer exact block transforms (paragraph, headings, lists, quote, fenced code), content-preserving table/divider insertion below the current block, duplicate, move up/down, source-safe drag reorder, and delete; selection-contextual formatting commands and a visual link editor perform one exact source-backed mutation per action. Markdown delimiters auto-pair by default, `:shortcode` opens emoji completion, task-list boxes can be toggled directly, and leaving a heading, list, task, or quote row returns it immediately to its rendered form. This is not a separate rich-text document model—the underlying Markdown is always the source of truth.
- **Split Preview** — source and rendered preview side by side, with an optional source-mapped Sync scroll setting that keeps both panes on the same document location rather than scrolling by whole-document percentage.
- **Read** — a rendered, non-editing view centered at a readable 800 px maximum width by default; Preview adaptive width can use the full pane.

Switching modes preserves the active document, cursor and selection, undo history, and per-tab scroll state.

The **View → Source/Split Preview** command (`Ctrl+/` on Windows/Linux, `Cmd+/` on macOS) alternates the two source-oriented layouts. From Visual Edit or Read, its first invocation enters Edit.

## Documents and workspace

### Start writing

An empty untitled document accepts the first keystroke immediately. In normal Visual Edit, the controls below the insertion line open a file, browse the example gallery or search with Quick Open. They disappear as soon as you type. The active tab has a colored top edge. In Files, the open document has a side marker and a heavier label. The bottom row shows save state and keeps warnings visible.

Fresh profiles use 16 px rendered text and 14 px source text. Existing saved sizes are retained. To try the new size in an existing profile, set **Reading font size** to 16 in Appearance. Visual Edit and Read use an 800 px maximum unless you set a measure or enable adaptive width. The separate long-form preset uses 44 em.

### Jump between files and headings

Click the magnifying glass in the compact toolbar or standard status bar. On a wide compact toolbar it shows the current shortcut. Press **⌘1**, **⌘2** or **⌘3** in the picker for files, commands or headings (**Ctrl+1**, **Ctrl+2**, **Ctrl+3** on Windows and Linux). The file, command and heading buttons keep your query when you switch. Finish composing text first. You can also choose **View → Quick Open** (Cmd+P on macOS, Ctrl+P elsewhere). If an earlier shortcut owns this key, it keeps working. Assign a different key in Preferences. Type part of a file name or its parent path, for example `notes spec`. Open tabs, pins, recent files and the scanned workspace are searched locally. Use `#` to find a heading in this document and `>` to find a command. ↑ from the first result selects the last. Press Enter to open or Esc to keep your selection. Finish or cancel composition first.

After following a relative link or jumping to a heading, search `>Go back` while the original tab is open. **Remember reading positions** is on by default. On leaving a saved document or quitting normally, Markion keeps up to 128 paths with offsets and line and heading fingerprints in the local session. Reopening tries the same content first. A changed paragraph may fall back to a heading or a nearby offset. Use `>Remember reading positions` to toggle it and `>Forget reading positions` to clear saved positions and navigation history. Disable first to prevent new records. Unsaved edits stay under normal recovery and conflict handling.

Choose **Pin current workspace** in the Files workspace switcher, or search `>Pin current workspace`. Open a starred folder from Quick Open. Use × in the switcher or `>Unpin workspace` to remove a favorite even if the folder is gone. Removing a pin leaves files intact.

### Tabs and folders

- Multi-tab editing with per-tab cursor, selection, scroll, undo/redo, preview, outline, and cached derived Markdown state.
- Opening an already-open Markdown, plain-text, or data/config file focuses its existing tab instead of creating a duplicate.
- JSON (`.json`), YAML (`.yaml`/`.yml`), and TOML (`.toml`) use a source-only editor with the code font and whole-file syntax highlighting. File-tree, picker, drag-and-drop, startup, recent-file, and session-restore paths accept these documents; Markdown preview and outline do not apply to them.
- **Open Folder** changes the workspace root and populates the Files sidebar with Markdown files, a curated set of plain-text files (`.txt`, `.text`, `.log`, `.csv`, `.tsv`, `.org`, `.rst`, `.adoc`/`.asciidoc`), and supported image files (`.png`, `.jpg`/`.jpeg`, `.gif`, `.webp`, `.bmp`, `.tif`/`.tiff`, `.svg`), nested under their folders; empty folders are listed too. Markdown stays visually distinguished, plain-text files open as UTF-8 text, and image files open as read-only image tabs that fit oversized images within the content area.
- Expanding a folder reveals exactly one level of children, so deeply nested workspaces can be drilled into one level at a time.
- A **Show hidden files/folders** preference (default off) reveals dotfile entries plus the Windows hidden-attribute flag, while always-excluded build, dependency, and VCS noise (`target`, `node_modules`, `.git`, …) stays hidden regardless.
- Right-click file-tree menus provide open, open in new tab, create file/folder, rename, delete, reveal in the system file manager, filter, and refresh actions where applicable.
- Files and folders can be named inline; deleting a non-empty folder requires an additional confirmation.
- Supported Markdown, plain-text, and data/config files can be dragged from the operating-system file manager into Markion. Files and folders can also be moved within the file tree by dragging onto a folder or the workspace root; context menus offer Copy Path and Copy Relative Path.
- Files stays on the left. Preferences → General can place Outline on the left or in an independent right panel; the right outline and Files have separate visibility controls and draggable widths. The layout is restored from preferences/session state.
- The Outline panel lists the document's heading hierarchy as a collapsible tree: each heading with descendants exposes a disclosure control, outlines start fully expanded, folding is per-document and session-only, and the section containing the cursor is highlighted. Clicking a heading jumps to its source position—or to the rendered heading in Read mode.
- The title shows the active file and a `*` for unsaved changes. The status bar distinguishes untitled drafts, edits, local saves and external changes. A recovery snapshot protects a draft. Save it to a file to give it a destination. Backup and Sync reports its own progress.
- In Compact or a narrow Standard window, click the character count to see the word count, caret line and column while editing, and the Git branch when available. Click it again to close. A wide Standard window shows the details inline.
- Use **Ctrl+Alt+F** (**Cmd+Option+F** on macOS) to filter Files by name or relative path. Scroll through all matches, including those beyond row 300. Clearing the search restores your collapsed folders.
- **Backup and Sync** keeps a notes folder protected at a sync location with a one-click **Sync Now** flow and plain-language status. Git powers the safe version history underneath; technical controls stay in Advanced Git details. See the [Backup and Sync guide](git-sync.md) for setup, authentication, conflicts, and recovery.

## Markdown editing and preview

- Parsing is powered by `pulldown-cmark` with CommonMark and GFM-oriented support.
- Formatting commands cover paragraph (`Ctrl+0` on Windows/Linux, `Cmd+0` on macOS), headings, bold, italic, inline code, links, images, lists, task lists, blockquotes, fenced code blocks, and source Markdown tables. Paragraph converts intersected ATX headings back to ordinary text without changing non-heading lines.
- Markdown auto-pairing is enabled by default in source and supported Visual Edit fields: delimiters can be paired, selections wrapped, existing closers skipped, and empty pairs removed with Backspace. It stays disabled during IME composition and inside code, block-math, and diagram payload editors.
- Typing an open `:shortcode` at a word boundary opens emoji completion in source and Visual Edit; confirming inserts canonical Markdown that remains one undoable source edit.
- Pasting rich text copied from Word, Google Docs, or web pages converts the clipboard's HTML flavor into formatted Markdown — headings, emphasis, links, nested lists, tables, code — as a single undoable step; plain-text clipboards still paste verbatim.
- Heading commands expose H1–H5 by default, with an H1–H6 option in Preferences.
- Find and replace supports case sensitivity, regular expressions, next/previous navigation, replace current, and replace all.
- Source table commands can format tables and add, delete, or move rows and columns. Visual Edit adds rectangular, full-row, and full-column selections, TSV/HTML copy, clear, matrix paste, direct cell editing, and width reflow. Tab in the final cell creates a body row; ordinary preview tables remain read-only.
- Visual Edit supports multi-block copy/delete/move, complete list-subtree drag and indentation, and quote-container splitting. Select with Esc or a block grip, extend with Shift+arrows/Shift+click, and move with Ctrl/Cmd+Shift+Up/Down or a selected grip. Ordinary code blocks stay expanded by default; turn on **Allow code folding in Visual Edit** (**File → Preferences → Appearance**, Code blocks) to fold them locally per tab, and navigation into a folded payload expands it. See [keyboard shortcuts](keyboard-shortcuts.md).
- Clicking a block grip opens compact block settings with direct type controls, Copy/Cut and Add Below. A table's grip instead opens whole-table commands: Copy Table, Cut Table, Make a Table Copy, Move Table Up/Down, Equalize Column Widths, Wrap in Quote, an Insert Below flyout with the same catalog as the paragraph Insert menu, and Delete Table. Disable **Show block menu on grip click** in **File → Preferences → General** for selection-only clicks; Shift-click extension, dragging and explicit context menus remain available. A selection ending before the next heading keeps that heading's markers hidden. Reordering preserves separate paragraphs even at the end of a document, while tight list siblings keep their spacing. See the [Windows verification record](verification/block-grip-menu-windows-2026-11-16.md).
- Visual selections copy readable text plus HTML; cell selections copy TSV plus HTML tables. Windows publishes CF_HTML, macOS `public.html`, and Linux `text/html`; native cross-application interoperability beyond the recorded Windows checks remains pending.
- An image-resource workflow ingests clipboard images, dragged files, explicit file/URL insertion, and existing document images. Policies can keep, copy/download, or upload through PicGo HTTP, PicGo Core, or a literal custom command; see the [image handling and upload guide](image-handling.md). Markion uses collision-resistant document-relative resources, preserves exact image metadata, and keeps transfer recovery outside Markdown.
- YAML front matter is parsed and hidden from preview; `title`, `author`, and `date` feed export metadata.
- Document writes are same-directory atomic replacements that preserve the existing path and dirty state when a write fails. Markion tracks the last known on-disk file identity, detects external changes before save and while a document is open, automatically reloads only clean documents, and gives dirty documents an explicit reload, overwrite, or save-copy conflict choice. A recovery manager inventories every recovery snapshot with its original path and disk relationship and supports Restore, Discard, Restore All, and Discard All without deleting unreadable or unselected data.
- Auto-save defaults to a five-second inactivity delay and writes recovery copies for unsaved documents; restored recovery snapshots stay durable until a successful save, explicit discard, or an atomically written successor supersedes them.

Rendered preview supports:

- Bold, italic, strikethrough, inline code, links, highlights, superscript, subscript, footnotes (hover a reference to read its definition), task lists, common emoji shortcodes, and automatic links.
- In-document `[TOC]` / `[toc]` tokens rendered as a live, clickable outline, and `[text](#heading)` / `{#id}` heading jumps that stay inside the document.
- Correct ordered-list start numbers, nested lists, per-depth bullets, hanging indentation, images, and embedded HTML.
- Supported inline HTML has consistent semantics across mixed Markdown, standalone HTML blocks, table cells, and Visual Edit, including safe color spans, links and linked images, `kbd`/`samp`, authored breaks, and positioned superscript/subscript; malformed or unsupported markup falls back without executing scripts.
- Selectable preview text with a context menu for copying as plain text, Markdown, or HTML, plus link-address copying where applicable.
- `$...$` inline math and `$$...$$` block math, typeset offline into cached SVG by an embedded RaTeX (KaTeX-compatible) engine with bundled fonts — no network access or external LaTeX install required.
- ` ```mermaid ` fenced diagrams (flowcharts, sequence diagrams, and more) rendered to sanitized, cached SVG.
- Syntax-highlighted fenced code using syntect and the two-face extended grammar set, with a fallback lexer and optional line numbers.

### Show Mermaid source

Use `mermaid` to draw the diagram. To show only the highlighted source in Markion, label the code block `mmd` or `mermaid-source`. Other Markdown readers may show plain code.

~~~markdown
```mmd
flowchart TD
  A["Input"] --> B["Output"]
```
~~~

To include the opening and closing lines in the example, use four backticks on the outside and three on the inside. **Copy** includes the inner fences.

~~~markdown
````mmd
```mermaid
flowchart TD
  A["Input"] --> B["Output"]
```
````
~~~

## Themes, languages, and preferences

**Find a setting.** With Preferences open, press Tab or Ctrl+F (⌘F on macOS). Search for a translated label or a keyword such as `font`. Use ↑/↓ or Tab/Shift+Tab to choose a result and Enter to open its tab or section. Esc clears the query, then closes Preferences. With focus on the panel, ←/→ switch tabs.

**Try a writing layout.** In **Appearance → Long-form writing → Try preset**, adjust the bilingual sample before applying. It starts at 16 px, 100% line spacing (about 27.4 px per line), a 12 px paragraph gap and 44 em (704 px). Cancel, switch tabs or close Preferences to discard the trial. Apply saves all four values and turns off adaptive width. Line spacing also applies to source text. Source font size and interface zoom stay unchanged.

The optional `reading_measure` in `config.toml` accepts 32–60 em. Visual Edit and Read center the column and shrink to fit narrow windows. **Standard width** removes only this override and restores the 800 px cap. Adaptive width takes precedence. Source and Split keep their full pane widths.

**Immersive Writing.** Use the four-corner button beside Preferences or the View menu. The exit button and Esc bring back the panels. Composition, popovers and Find get Esc first. On the same unchanged document and view, Markion restores the selection, scroll position and focus. Editing keeps your new caret. F7 and F8 remain independent. Automatic saving waits for active IME composition to end.

- Fourteen built-in themes: Paper, Ink, Solar, Forest, Rose, Graphite, GitHub Light/Dark, Solarized Light/Dark, One Light/Dark, and Tokyo Night/Light.
- Turn on **Follow system appearance** in **Preferences → Appearance** to switch automatically between a configurable **Light theme** (default `Paper`) and **Dark theme** (default `Ink`) when your desktop appearance changes. While enabled, pick either slot below the switch and click any matching built-in or custom `.toml` swatch to customize that side without leaving automatic mode. Turning the switch off restores your saved manual theme; using Cycle Theme also returns to manual selection from the active theme. If the desktop supplies no color-scheme preference, Markion uses your configured light theme.
- Custom themes use `.toml` files in Markion's local themes directory. On first use a `typewriter.toml` sample — including the optional `[fonts]` table (`editor`, `rendered`, `code`) that supplies font families for the Markdown source editor, rendered body text, and code surfaces whenever the user has no explicit preference — is installed there as a starting point. Legacy `.theme` files migrate automatically when first loaded.
- Eight interface languages in current source: English, Simplified Chinese, Traditional Chinese, Japanese, Korean, French, German, and Spanish. Select 한국어 in Preferences; v0.6.1 includes the Korean interface.
- The in-app Preferences panel covers language, sidebar visibility, Preview adaptive width, focus/typewriter modes, Markdown auto-pairing, code line numbers, Sync scroll, show-hidden-files, and heading-menu depth on **General**; theme, per-plane font families (source, reading, code), font sizes, the Visual Edit code-folding switch, and paragraph spacing on **Appearance**.
- Preferences persist in `config.toml`; legacy `preferences.conf` files migrate automatically.

All configuration fields are optional. The main defaults and file-only settings are:

```toml
theme = "Paper"
follow_system_appearance = false
system_light_theme = "Paper"
system_dark_theme = "Ink"
language = "en"
focus_mode = false
typewriter_mode = false
code_line_numbers = true
preview_adaptive_width = false
heading_menu_max_level = 5        # 5 or 6
sync_scroll = false
sidebar_visible = true
sidebar_tab = "files"             # "files" or "outline"
outline_position = "left"        # "left" or "right"
outline_visible = true
block_handle_menu = true
slash_commands_enabled = true
show_hidden_files = false
markdown_auto_pair = true
visual_code_folding = false        # Fold code / Expand code control in Visual Edit

# Optional font families per plane; absent = follow the theme, then the
# built-in default (system UI font for source/reading, JetBrains Mono for code).
# editor_font_family = "Cascadia Code"
# rendered_font_family = "Georgia"
# code_font_family = "JetBrains Mono"

[auto_save]
enabled = true
delay_secs = 5

[git]
background_check = false

[export]
backend = "builtin"              # or "pandoc"; PDF/DOCX only
pdf_engine = "xelatex"            # used by the pandoc backend
```

Configuration, recovery files, themes, and rotating diagnostic logs use platform-appropriate Markion data directories. Set `RUST_LOG=debug` before launch for more detailed logs.

Line spacing in **Preferences → Appearance** scales document line heights relative to the default (75–300%, 100% by default) without changing font sizes. Paragraph spacing is independent and supports 0–128px; both settings apply immediately and persist across restarts.

## Export

Markion exports to:

- A local MarkNice workspace for preparing rich content for WeChat
- Markdown
- Styled HTML and plain HTML
- LaTeX
- DOCX
- PDF
- PNG and JPEG document snapshots

PDF and DOCX default to the built-in exporters and need no external converter. Select `backend = "pandoc"` in export preferences to use the Typune/pandoc engine. If it is unavailable or fails, the built-in exporter takes over and the status bar identifies the backend. The built-in PDF engine provides pagination, embedded fonts with CJK fallback, headings, code, tables, images, and rendered math. PNG/JPEG snapshots use that layout engine.

The built-in PDF exporter draws supported `mermaid` blocks as vector diagrams and scales each one to fit a single page. Word embeds diagrams as pictures. If a diagram fails to render, its source stays visible. Use `mmd` or `mermaid-source` to show the code intentionally.

Before saving a Word or PDF file, review the current draft, page settings, contents, headings and resources. **Next issue** cycles through possible gaps in the heading hierarchy, image risks and wide or long tables. **Go to source** exits review at the indicated line. Cancel leaves the draft untouched. You can proceed with warnings. Check font substitutions, table breaks, repeated footnotes, diagrams and equations in the output. Only supported Word equations are editable. Retry a failed export to choose a writable destination, or open or reveal a successful result.

## Word layout

Under **Preferences → Export**, select the built-in backend and choose a layout. The preset sets the initial values. Adjust individual controls afterwards. **Export → DOCX** reviews the draft with these settings before opening the save prompt.

| Preset | Body and spacing | Defaults |
| --- | --- | --- |
| Standard | 10.5 pt, 125%, 6 pt after | No cover, 6 × 3 pt cell padding, wide diagrams can rotate |
| Report | 12 pt, 150%, 6 pt after | Two-character first-line indent, cover, two-level contents, running title, page numbers, 6 × 4 pt cell padding |
| Compact | 10 pt, 105%, 3 pt after | Portrait pages, 4 × 2 pt cell padding |

Windows defaults to Microsoft YaHei. Adjust the font, size, line spacing and paragraph gaps separately from editor preferences. In MarkNice, open **Word layout** beside **Save as Word**. Blank overrides use the theme's print defaults. The browser keeps choices in that tab. A local cover file stays on your device.

- **Cover** uses editable title, subtitle and details. Leave the title empty to use the document title. With a plain cover, you can move a short opening quote to that page. With artwork, the quote stays in the body. Choose a portrait PNG or JPEG or a DOCX with an embedded full-page portrait picture on its first page. Leave the upper left clear for text. The picture fills the paper, so match the aspect ratio. Artwork limits are 16 MiB and 40 megapixels. DOCX input is limited to 32 MiB. The writer ignores the template's text boxes, body, headers, macros and external links. A template with no supported picture fails before saving.
- **Navigation** controls contents depth (1–3), chapter breaks, title in the header and page numbers starting at 1 in the body. If the contents or numbers need refreshing, select all in Word and update fields with **F9**. Captions and display equation numbers are optional fields.
- **Tables** have adjustable horizontal and vertical padding, header shading, repeating header rows and alternating shading. The writer uses authored column proportions or estimates them from the contents of Markdown tables. Very tall rows can still split in Word.
- **Math and diagrams** use editable Office Math when supported, with high-resolution images for graphical expressions. Native list numbering remains editable. Large wide Mermaid diagrams may occupy a landscape section. Later text returns to portrait.

## Word import

Choose **File → Import Word (.docx)** to convert one DOCX locally into a new
saved Markdown document. Markion shows a conversion report before the save
picker and requires an explicit choice when content may be lost. Supported
embedded images are saved beside the Markdown in `<stem>.assets/`; keep that
directory with the `.md` file. The importer is bounded, cancellable, offline,
and never overwrites an existing Markdown or asset path. It uses the accepted
view of tracked changes, preserves Word heading levels more faithfully, and
normalizes bold-to-word boundaries for interoperable Markdown. Legacy `.doc`, `.docm`, encrypted files, PDF/OCR and
page-layout fidelity are outside this workflow. See
[`docs/word-import.md`](word-import.md) for the supported semantic subset,
limits, diagnostics and cleanup behavior.

Review the timestamp and saved state before starting MarkNice. Use **Go to source** for the affected local images. Once opened, the browser identifies the original snapshot and lists local images omitted when copying rich content. Edit the Markdown in Markion for lasting changes. Reloading the browser restores its launch snapshot.

Choose **Export → Publish & Export (MarkNice)** to open the active in-memory
document in a private loopback workspace in your default browser. The bundled
editor skin tracks the pinned MarkNice editor section (dual cards, traffic-light
headers, SVG toolbar, 375px phone frame) as closely as a local, non-marketing
shell allows. Themes, renderer, math typesetting, and application scripts work
offline. Formulas are typeset as self-contained inline SVG (MathJax), so they
survive the WeChat editor's paste-time filtering without duplication. Browser
edits stay in that tab and never write back to Markion. Its **Import Word** converts
a `.docx` file only inside that browser session; recover it into Markion with
**Copy MD** or by saving the session Markdown elsewhere. Managed local images
can be previewed, but copying requires explicitly omitting them because a local
blob cannot be published by WeChat; remote images may still contact their
authored hosts. The workspace can also copy its exact current Markdown, save
standalone themed HTML, save a browser-generated MarkNice Word file, or **Save
as PDF** by printing the current themed sanitized preview (choose “Save as PDF”
in the print dialog). Browser Word and PDF are distinct from Markion's
native/Pandoc exporters. The workspace does not import Markdown files, PDFs, or
local images, and it has no sample-document action. If clipboard permission or
the two-hour session expires, allow the permission or relaunch from Markion.

## Performance

- Closing the last tab using a large image releases its decoded preview when it occupies at least 8 MiB. Reopening it can take another decode. This limit applies to pixels in memory, regardless of the file size on disk. The original file is unchanged.
- In long documents, local edits reuse the unchanged regions at both ends. Changes involving reference links, footnotes or an unclosed code fence may still require parsing the whole document.
- Preview blocks, Visual Edit blocks, outline, statistics, and line counts are cached per document version and shared via `Arc`.
- Syntax highlighting is memoized across edits, and grammar loading is warmed in the background.
- Undo snapshots skip derived caches, while the editor reuses a cached text handle per version.
- Preview/Visual Edit lists update changed ranges, the file tree renders a bounded row set, and wrapped source lines measure their actual rendered height.

Source-mapped Visual Edit incrementally reuses independently parseable regions after localized edits and falls back to a full derivation whenever Markdown context or byte ranges are uncertain. Split/Read preview derivation remains debounced and cached. Markion still uses a `String` buffer rather than a rope, and some semantic reads intentionally require a full parse. The recorded Windows 1 MiB mixed-document run measured model-edit P50/P95 of 10.33/11.24 ms; a separate 1,080-event OS-input run measured callback-to-caret-paint P50/P95 of 26.63/33.14 ms. These are machine- and fixture-specific results, excluding complete OS delivery and GPU presentation; see [methodology and raw evidence](verification/windows-native-input-2026-11-11.md).

## Current limitations

- Visual Edit is WYSIWYG-first while retaining canonical Markdown; constructs without a proven byte-exact rendering expose exact source as a transitional affordance (tracked on the [WYSIWYG coverage roadmap](visual-editing-quality.md)) rather than accepting a guessed rich-tree mutation, and block reordering is offered only when non-overlapping source boundaries are provable. Remaining gaps include multiline/malformed images and residual source ranges whose exact ownership cannot be proven; the matrix tracks these individually.
- On-screen rendering (Split/Read preview and Visual Edit) typesets math with the embedded RaTeX engine; LaTeX export keeps native `$...$`/`$$...$$` source for the reader's own toolchain, and the built-in DOCX exporter converts supported formulas to native Word math, with readable source fallbacks for unsupported formulas.
- Visual Edit table cells support direct editing plus Bold/Italic/Inline Code/Link on a selection that stays inside one cell. GFM column widths can be dragged and persisted as an HTML comment (`<!-- markion-cols:… -->`) immediately before the table, or reset to equal shares in one undoable step with **Equalize Column Widths** in the table's grip menu. Inline images accept integer widths from 10–100% and can be drag-resized. Single-line reference-style block images retain their picture and exact source editor; multiline/malformed images and unparseable tables retain conservative source-backed paths. GFM merged cells, arbitrary multi-block cells, and image pixel cropping are not supported.
- Signed in-app updates cover Windows NSIS, installed macOS `.app` bundles, Linux AppImages, and Linux DEB/RPM/pacman installations (via `pkexec`) after Minisign verification; Windows portable `.zip` and non-updatable launches keep browser downloads, and updater verification is separate from Windows Authenticode or Linux package-manager GPG signing.
- A full custom-theme installation UI is not implemented.
- Export uses format-specific layouts rather than capturing editor pixels; very large documents do not yet use a rope or fully incremental parsing across every derived subsystem.

## Development

The desktop app uses GPUI 0.3.0 with `gpui_platform`. Install Rustup and your platform's native build tools. From the repository root, Rustup selects the stable compiler declared in `rust-toolchain.toml`. Run `rustc --version` there to check which compiler Cargo will use. [GPUI installation guide](https://gpui.rs/docs/installation/) · [Upstream release](https://github.com/zed-industries/gpui/releases/tag/v0.3.0)

- On Windows, use the Rust MSVC toolchain, the MSVC C++ build tools, and the Windows SDK.
- On macOS, install the Xcode Command Line Tools. Markion enables GPUI's runtime Metal shader compilation.
- On Linux, install the Wayland, X11, xkbcommon, and fontconfig development packages listed in CI. GPUI's wgpu renderer can use Vulkan or OpenGL in a desktop session. [CI build recipes](../.github/workflows/release.yml) · [Graphics troubleshooting](linux-gpu-troubleshooting.md)

Run these commands from the repository root.

```powershell
cargo run
cargo build
pwsh ./scripts/check-quality.ps1
```

The quality command checks Rust formatting and lints, the full Cargo workspace
test suite, the pinned MarkNice bundle, and every OpenSpec artifact in strict
mode. See the [local MarkNice workspace guide](marknice-workspace.md) and
the [Visual Edit support and engineering contract](visual-editing-quality.md).

The root package is the `markion` application crate. Typune-derived, GPUI-free library crates live under `crates/*`:

```powershell
cargo test -p markdown
cargo test -p export
cargo test --workspace
```

Plain `cargo test` tests only the root package; use `cargo test --workspace` for every member. On Windows the app is a GUI-subsystem executable and can also be launched after a debug build with:

```powershell
.\target\debug\markion.exe
```

## License

Markion is available under the [MIT License](../LICENSE).

---

<a id="simplified-chinese"></a>

<p align="center">
  <img src="../assets/markion-logo.svg" alt="Markion 标志" width="128" height="128">
</p>

<p align="center">
  <a href="#english">English</a> · <strong>简体中文</strong> · <a href="../README.zh-TW.md">繁體中文</a> · <a href="../README.ja.md">日本語</a> · <a href="../README.ko.md">한국어</a> · <a href="../README.fr.md">Français</a> · <a href="../README.de.md">Deutsch</a> · <a href="../README.es.md">Español</a>
</p>

# Markion

Markion 是一款使用 Rust 和 GPUI 构建的原生桌面 Markdown 编辑器。它在一个轻量应用中提供流畅的源码编辑、基于源码的可视化编辑、实时预览、工作区工具与多格式导出。Markdown 始终是文档的标准数据格式——不使用 Electron、Tauri 或 WebView。

## 项目进展（2026-11-17）

可视化编辑现已提供紧凑块操作、悬停子菜单、精确选区剪贴板操作、表格行列菜单、单元格 Shift+Enter 换行及有界图片属性编辑。斜杠补全采用 H1–H5 紧凑控件，可在偏好设置中关闭自动弹出；emoji 补全统一外观，最多显示 36 个候选。大纲可放在左侧，或作为可独立缩放的右侧面板与文件树同时显示。首次启动会打开空白草稿。点击草稿内或帮助菜单中的**样例与模板**，可查看写作示例、5 篇本地化指南和 12 份模板。侧栏自动布局会在打开单个文件时收起，在打开文件夹时展开。手动切换侧栏后，Markion 会记住你的选择。实现、证据与待验证项见[项目进展](project-status.md)、[样例索引](../assets/examples/README.md)和[发布流程](release-process.md)。

已发布版本见[最新稳定版](https://github.com/willmove/markion/releases/latest)；版本准备与发布按[发布流程](release-process.md)执行。

## 安装

请从 [GitHub Releases](https://github.com/willmove/markion/releases) 下载最新版本。

| 平台 | 发布包 | 目标架构 |
|---|---|---|
| Windows | NSIS `.exe` 安装程序与便携 `.zip` | x86_64 |
| Linux | `.deb`、`.rpm`、AppImage，以及 Arch/Omarchy 兼容的 pacman `.pkg.tar.zst` | x86_64 |
| Linux ARM64 | `_arm64.deb`、`_aarch64.rpm`、`_aarch64.AppImage` | aarch64 |
| macOS | 内含 `.app` 的 DMG | Apple Silicon（arm64）与 Intel（x64），macOS 11+ |

Windows 发布包可能触发 SmartScreen，可选择“更多信息 → 仍要运行”。macOS DMG 的签名和公证状态见各版本的发布说明。“帮助 → 检查更新…”在所有平台都提供可操作的更新提示：正式标签构建的 Windows x86_64 NSIS、已安装的 macOS `.app`（Apple Silicon 与 Intel）、Linux AppImage 以及 Linux DEB/RPM/pacman（通过 PolicyKit `pkexec` 调用系统包管理器）均支持经 Minisign 加密验证的应用内更新，安装前会检查是否存在未保存文档，完成后自动重启；其余场景（如直接从 DMG 运行、本地未嵌入公钥构建或缺少 `pkexec`）自动回退为浏览器下载。Arch Linux 与 Omarchy 首次安装可运行 `sudo pacman -U markion-<版本>-1-x86_64.pkg.tar.zst`，由 pacman 解析声明的运行依赖。Apple Silicon 与 Intel Mac 各有原生 DMG；目前尚不提供通用二进制。

**macOS 首次启动。** 已公证的 DMG 与普通 Mac 应用一样打开：把 Markion 拖入“应用程序”后双击，macOS 只会询问一次是否打开从互联网下载的应用。未公证的构建（包括 v0.6.1）通过浏览器下载后会被 Gatekeeper 拒绝，通常提示“Markion 已损坏，无法打开”（较旧的 macOS 可能改为提示“无法检查其是否包含恶意软件”，并在“系统设置 → 隐私与安全性”中提供“仍要打开”）。文件本身并未损坏，这是 macOS 对未经 Apple 公证应用的拦截。对此类构建，可用 `curl -LO` 下载（curl 不会设置隔离标记），或在浏览器下载后清除一次隔离标记：

```bash
xattr -cr /Applications/Markion.app
```

未公证的构建每次通过浏览器下载更新后需重新执行 `xattr` 命令；安装位置需要权限时在命令前加 `sudo`。无论哪种方式，下载文件本身都完好——每个 Release 都附有 `sha256sums.txt` 可供校验。


后台每五小时检查更新，启动后补做已到期的检查。**偏好设置 → 通用**默认启用自动下载更新。Windows NSIS、已安装的 macOS `.app`、Linux AppImage 以及支持 `pkexec` 的 Linux DEB/RPM/pacman 会先下载并验证签名，再由用户选择“重启并更新”或“稍后”；安装前再次检查未保存文档。其余安装方式仍通过浏览器下载。

## 编辑模式

Markion 提供四种视图模式，默认使用可视化编辑。

- **编辑** — 专注的原始 Markdown 源码编辑器。
- **可视化编辑** — 所见即所得优先、基于源码的编辑界面。正文保持渲染并渐进显示必要语法；普通围栏代码正文、块级数学公式、已注册的图表（Mermaid）、图片属性字段与 GFM 表格单元格提供精确的直接编辑器。YAML 前言已有可折叠文档头，缩进代码已有保留缩进的正文编辑器，已证明的 HTML 实体可显示解码文字。多行或畸形图片以及字节映射不明确的语法保留精确源码编辑路径，并登记在[可视化编辑 WYSIWYG 覆盖矩阵与路线图](visual-editing-quality.md)中等待逐步关闭。斜杠命令面板与紧凑的右键块级菜单提供精确的块级转换（段落、标题、列表、引用、围栏代码）、保留原内容的下方表格/分隔线插入、复制、上移/下移、源码安全的拖拽重排与删除；选区上下文格式命令与可视化链接编辑器对每次操作执行一次精确的源码变更。Markdown 分隔符默认自动配对，输入 `:shortcode` 会打开 emoji 补全，任务列表复选框可直接点击切换；光标离开标题、列表、任务或引用行后，该行会立即恢复为渲染形态。它不是独立的富文本文档模型——底层 Markdown 始终是唯一数据源。
- **分栏预览** — 左右同时显示源码和渲染预览，可选择启用同步滚动：基于源码映射按文档位置对齐两个面板，而非按整篇滚动百分比同步。
- **阅读** — 不可编辑的渲染视图，默认居中并限制为适合阅读的 800 px 最大宽度；启用“预览自适应宽度”后可使用整个面板。

切换模式会保留当前文档、光标和选区、撤销历史以及每个标签页的滚动状态。

使用**视图 → 源码/分栏预览**（Windows/Linux 为 `Ctrl+/`，macOS 为 `Cmd+/`）可在两种源码导向布局之间切换；从可视化编辑或阅读模式首次执行时会进入编辑模式。

## 文档与工作区

### 开始写作

新建文档后可直接输入。普通可视化编辑模式下，空白草稿的第一行下方可以打开文件、浏览样例与模板，或快速打开其他文档。输入第一个字符后，这些入口会收起。当前标签顶部有强调线，文件栏用侧边标记和加粗文件名指示当前文档。底栏显示保存状态，保留错误和冲突提示。

新配置默认正文 16 px，源码 14 px。已有配置会保留保存的字号。要在已有配置中体验新排版，在外观中把阅读字号改为 16 即可。可视化编辑和阅读默认最大行宽 800 px，自定义行宽和预览自适应宽度优先。长文预设仍为 44 em。

### 在文件和标题间跳转

点击紧凑工具栏或标准布局底栏的放大镜。空间充足时，紧凑工具栏会显示当前快捷键。在面板内用 **⌘1**、**⌘2**、**⌘3** 切换文件、命令、标题（Windows 和 Linux 用 **Ctrl+1**、**Ctrl+2**、**Ctrl+3**）。也可点击底部对应按钮。切换会保留查询词，请先完成输入法组字。也可用「视图 → 快速打开」或 ⌘+P（Windows 和 Linux 用 Ctrl+P）打开面板。若自定义按键已占用该组合，原有操作继续生效，可在首选项另行改键。输入文件名或父目录片段，例如 `项目甲 spec`，检索已开标签、收藏、最近文件及已扫描的工作区。输入 `#` 查本篇标题，输入 `>` 查命令。用 ↑ ↓ 选中，第一项按 ↑ 可到最后一项。回车确认，Esc 取消并保留原选区。组字期间先确认或取消候选。

沿相对链接或标题跳转后，保留原标签，在面板中输入 `>返回上一位置` 即可返回。默认记住阅读位置，离开已保存文档或正常退出时，在本地会话中保留最近 128 个文件的路径、偏移和行及标题指纹。再打开时先尝试找回原段，段落变化时可回退到标题或附近位置。用 `>记住阅读位置` 切换开关，用 `>清除阅读位置` 清空记录和返回历史。若希望以后也不记录，请先关闭再清除。未保存的修改仍按原有恢复和冲突流程处理。

在文件栏的工作区菜单中点「收藏当前工作区」，或输入 `>收藏当前工作区`。快速打开中的星标项可切换目录。点击工作区菜单的 × 或输入 `>取消工作区收藏` 即可移除失效路径，磁盘文件会保留。

### 标签和文件夹

- 多标签页编辑，每个标签页分别保存光标、选区、滚动、撤销/重做、预览、大纲和派生 Markdown 缓存状态。
- 打开已经打开的 Markdown、纯文本或数据文件时，会聚焦已有标签页，而不会创建重复标签。
- JSON（`.json`）、YAML（`.yaml`/`.yml`）与 TOML（`.toml`）使用纯源码编辑器、代码字体和整文件语法高亮。文件树、打开对话框、拖放、启动参数、最近文件与会话恢复均可打开这些文档；Markdown 预览和大纲不适用于它们。
- **打开文件夹**可切换工作区根目录，并在“文件”侧边栏中显示 Markdown 文件、精选的纯文本文件（`.txt`、`.text`、`.log`、`.csv`、`.tsv`、`.org`、`.rst`、`.adoc`/`.asciidoc`）以及受支持的图片文件（`.png`、`.jpg`/`.jpeg`、`.gif`、`.webp`、`.bmp`、`.tif`/`.tiff`、`.svg`），按目录层级嵌套显示；空文件夹也会列出。Markdown 文件保持醒目区分，纯文本文件以 UTF-8 文本打开，图片文件以只读图片标签页打开，并将超尺寸图片适配到内容区域内显示。
- 展开文件夹时只显示下一级的子项，可逐级深入查看深层嵌套的工作区。
- **显示隐藏文件/文件夹**偏好设置（默认关闭）可显示点号开头（dotfile）以及 Windows 隐藏属性的条目；而始终排除的构建、依赖和 VCS 噪声目录（`target`、`node_modules`、`.git` 等）在任何情况下都保持隐藏。
- 文件树右键菜单会根据目标提供打开、在新标签页打开、新建文件/文件夹、重命名、删除、在系统文件管理器中显示、筛选和刷新等操作。
- 文件和文件夹可就地命名；删除非空文件夹需要二次确认。
- 可从操作系统文件管理器拖入受支持的 Markdown、纯文本与数据文件。文件树内可将文件或文件夹拖到目标目录或工作区根目录移动；右键菜单可复制绝对路径或相对路径。
- 文件树始终位于左侧；在“偏好设置 → 通用”中可将大纲放在左侧，或设为独立右侧面板。右侧大纲与文件树可分别显示、隐藏和拖动调宽，布局会随偏好与会话恢复。
- “大纲”面板以可折叠树形结构列出文档标题层级：含有下级标题的标题会显示展开/折叠控件，新打开的文档大纲默认完全展开，折叠状态按文档独立、仅作用于当前会话，并会高亮显示光标所在章节。点击标题会跳转到对应源码位置——在阅读模式下则跳转到对应的渲染标题。
- 窗口标题显示当前文件名，有未保存的修改时带 `*`。状态栏区分未命名文档、已修改、已保存到本地、源文件被外部修改和源文件缺失。恢复快照用于找回草稿，首次保存仍需选择文件。备份与同步单独显示进度。
- 简洁界面或较窄的标准窗口中，点击字符数可查看词数、编辑时的行列号，以及可用的 Git 分支。再次点击即可收起。标准窗口足够宽时会直接显示这些信息。
- 按 **Ctrl+Alt+F**（macOS 为 **Cmd+Option+F**）按文件名或相对路径筛选。可以滚动查看全部匹配项，包括第 300 行之后的文件。清空搜索会恢复原来的目录折叠状态。
- **备份与同步**通过一次点击的“立即同步”和清晰易懂的状态提示，将笔记文件夹安全地保存在同步位置。底层由 Git 提供可靠的版本历史，技术操作则收纳在“高级 Git 详情”中。设置、认证、冲突与恢复说明见[备份与同步指南](git-sync.md)。

## Markdown 编辑与预览

- 使用 `pulldown-cmark` 解析 Markdown，面向 CommonMark 和 GFM。
- 格式化命令支持段落（Windows/Linux 为 `Ctrl+0`，macOS 为 `Cmd+0`）、标题、粗体、斜体、行内代码、链接、图片、列表、任务列表、引用、围栏代码块和源码 Markdown 表格。“段落”可将选区内的 ATX 标题恢复为普通文本，并保持非标题行不变。
- 源码编辑器及受支持的可视化编辑字段默认启用 Markdown 自动配对：可补齐分隔符、包裹选区、跳过已有闭合符，并用 Backspace 删除空配对；IME 组合期间以及代码、块级公式和图表正文编辑器内不会触发。
- 在词语边界输入未闭合的 `:shortcode` 会在源码和可视化编辑中打开 emoji 补全；确认后插入标准 Markdown，并保持为一次可撤销的源码编辑。
- 粘贴来自 Word、Google Docs 或网页的富文本时，会将剪贴板中的 HTML 转换为带格式的 Markdown（标题、强调、链接、嵌套列表、表格、代码），整个粘贴可一次撤销；纯文本剪贴板仍按原样逐字粘贴。
- 标题命令默认显示 H1–H5，可在“偏好设置”中扩展为 H1–H6。
- 查找与替换支持区分大小写、正则表达式、上一个/下一个匹配、替换当前项和全部替换。
- 源码表格命令可格式化表格并增删、移动行列。可视化表格还支持矩形、整行和整列选区、TSV/HTML 复制、清空、矩阵粘贴、直接编辑与列宽重排；最后一格按 Tab 新增正文行。普通预览表格保持只读。
- 可视化编辑支持多块复制、删除、移动，完整列表子树拖动与缩进，以及引用容器拆分。Esc 或点击块手柄进入选择，Shift+方向键或 Shift+点击扩展，Ctrl/Cmd+Shift+Up/Down 或拖动已选手柄移动。普通代码块默认保持展开；在“文件 → 首选项 → 外观”的“代码块”中开启**允许折叠代码（可视化编辑）**后，可按标签页折叠，导航进入正文时展开。详见[快捷键](keyboard-shortcuts.md)。
- 普通点击块首手柄会打开紧凑快捷菜单，可直接切换块类型、复制/剪切或在下方新增段落。表格手柄则打开整表命令：复制表格、剪切表格、制作表格副本、上移/下移表格、均分列宽、包进引用、与段落插入菜单同目录的“在下方插入”子菜单，以及删除表格。“文件 → 首选项 → 常规 → 点击块首时显示快捷菜单”可关闭自动弹出，保留点击选块、Shift 扩选、拖动及显式右键菜单；块选区停在下一标题之前时，不再误展开下一标题的井号。段落拖到文档末尾或向前移动后仍保持独立，紧凑列表兄弟项保留原有排列。详见[Windows 验证记录](verification/block-grip-menu-windows-2026-11-16.md)。
- 可视化选区同时复制可读文本与 HTML，单元格选区复制 TSV 与 HTML 表格。Windows 使用 CF_HTML，macOS 使用 `public.html`，Linux 使用 `text/html`；既有 Windows 记录以外的原生跨应用互操作仍待验证。
- 图片资源工作流支持剪贴板、拖入文件、显式文件／URL 插入以及已有文档图片。可按来源选择保留、复制／下载，或通过 PicGo HTTP、PicGo Core、字面参数自定义命令上传；详见[图片处理与上传指南](image-handling.md)。Markion 使用抗冲突的文档相对资源，精确保留图片元数据，并将传输恢复数据置于 Markdown 之外。
- 可解析 YAML 前言并在预览中隐藏；其中的 `title`、`author` 和 `date` 会用于导出元数据。
- 文档写入采用同目录的原子替换，写入失败时保留文档路径和脏状态。Markion 会跟踪最近已知的磁盘文件标识，在保存前及文档打开期间检测外部更改，仅自动重新加载干净文档，并为脏文档提供重新加载、覆盖或另存为副本的冲突选择。恢复管理器会列出每个恢复快照及其原始路径和磁盘关系，支持还原、丢弃、全部还原与全部丢弃，且不会删除无法读取或未选中的恢复数据。
- 自动保存默认在停止输入五秒后执行，并为未保存文档写入恢复副本；已还原的恢复快照会保持持久，直到成功保存、显式丢弃或被原子写入的后继恢复所取代。

渲染预览支持：

- 粗体、斜体、删除线、行内代码、链接、高亮、上标、下标、脚注（悬停引用即可阅读定义）、任务列表、常用 emoji 短代码和自动链接。
- 文内 `[TOC]` / `[toc]` 标记会渲染为可点击的实时目录，`[text](#heading)` / `{#id}` 标题锚点会在文档内跳转。
- 正确的有序列表起始编号、嵌套列表、分层项目符号、悬挂缩进、图片和嵌入式 HTML。
- 受支持的行内 HTML 在混合 Markdown、独立 HTML 块、表格单元格和可视化编辑中保持一致语义，包括安全的颜色 span、链接与链接图片、`kbd`/`samp`、原样换行以及正确定位的上下标；畸形或不支持的标记会安全回退，不会执行脚本。
- 可选择预览文本，并通过右键菜单复制为纯文本、Markdown 或 HTML；在适用位置还可复制链接地址。
- `$...$` 行内公式和 `$$...$$` 块级公式，由内嵌的 RaTeX（兼容 KaTeX）引擎离线排版为带内嵌字体的 SVG 并缓存——无需联网，也无需安装外部 LaTeX。
- ` ```mermaid ` 围栏图表（流程图、时序图等）渲染为经过消毒处理的 SVG 并缓存。
- 使用 syntect 和 two-face 扩展语法集高亮围栏代码，对未覆盖语言使用后备词法分析，并可显示行号。

### 展示 Mermaid 源码

用 `mermaid` 可以渲染图表。只想展示高亮源码时，在 Markion 中把代码块的语言填成 `mmd` 或 `mermaid-source`。其他 Markdown 阅读器可能只显示纯文本代码。

~~~markdown
```mmd
flowchart TD
  A["输入"] --> B["输出"]
```
~~~

如果示例需要显示开头的 ` ```mermaid ` 和结尾的三个反引号，外层用四个反引号，内层保留三个。点击「复制」会一起复制内层的围栏。

~~~markdown
````mmd
```mermaid
flowchart TD
  A["输入"] --> B["输出"]
```
````
~~~

## 主题、语言与偏好设置

**找设置。** 打开偏好设置，按 Tab 或 Ctrl+F（macOS 用 ⌘F），输入「字号」或 `font` 等关键词。用 ↑/↓ 或 Tab/Shift+Tab 选择结果，Enter 跳转到对应页签、分组或控件。Esc 先清空搜索，再关闭面板。焦点在面板上时，用 ←/→ 切换页签。

**试排长文。** 在**外观 → 中文长文 → 试用预设**中调整中英混排样文。起点为字号 16 px、行距 100%（行高约 27.4 px）、段距 12 px、行宽 44 em（704 px）。取消、切换设置页签或关闭面板会放弃试排。应用会保存这四项并关闭预览自适应宽度。行距也会影响源码，源码字号与界面缩放保持原值。

`config.toml` 中的 `reading_measure` 可选，范围为 32–60 em。可视化编辑和阅读视图居中显示正文，窄窗按可用空间收窄。选择**标准行宽**仅移除自定义行宽，恢复 800 px 上限。开启自适应宽度会优先铺满可用空间。源码和分栏预览始终使用各自窗格的可用宽度。

**沉浸写作。** 点击偏好设置旁的四角按钮，或从视图菜单进入。点「退出沉浸写作」或按 Esc 恢复面板。输入法组字、弹层和查找优先处理 Esc。同一文档和视图未发生编辑时，退出会还原选区、滚动位置和焦点。编辑后保留新光标。F7 段落专注和 F8 打字机滚动仍可单独使用。输入法组字期间，自动保存会等待组字结束。

- 十四款内置主题：Paper、Ink、Solar、Forest、Rose、Graphite、GitHub Light/Dark、Solarized Light/Dark、One Light/Dark 和 Tokyo Night/Light。
- 在**偏好设置 → 外观**开启**跟随系统外观**后，可分别为**浅色主题**（默认 `Paper`）和**深色主题**（默认 `Ink`）选择任意匹配的内置或自定义 `.toml` 主题，系统切换深浅模式时即时生效。开启状态下，在开关下方切换浅色/深色槽位后点击下方色板即可修改对应主题，而不会退出跟随系统模式。关闭开关会恢复原先保存的手动主题；使用「循环主题」也会从当前生效主题切换并退出跟随系统模式。桌面未提供配色偏好时使用已配置的浅色主题。
- 自定义主题使用 Markion 本地主题目录中的 `.toml` 文件；首次使用时会安装 `typewriter.toml` 示范文件(含可选的 `[fonts]` 表——`editor`、`rendered`、`code`,在用户没有显式偏好时为源码编辑器、正文和代码平面提供字体)。旧版 `.theme` 文件会在首次加载时自动迁移。
- 当前源码支持八种界面语言：英语、简体中文、繁體中文、日语、韩语、法语、德语和西班牙语。在偏好设置中选择 한국어；v0.6.1 包含韩语界面。
- 应用内偏好设置面板在**通用**中可配置语言、侧边栏显示、预览自适应宽度、专注/打字机模式、Markdown 自动配对、代码行号、同步滚动、显示隐藏文件和标题菜单层级；在**外观**中可配置主题、按平面的字体（源码/阅读/代码，默认跟随主题）、字号、可视化编辑代码折叠开关和段落间距。
- 偏好设置保存在 `config.toml`；旧版 `preferences.conf` 会自动迁移。

所有配置字段均可省略。主要默认值和仅能通过文件配置的选项如下：

```toml
theme = "Paper"
follow_system_appearance = false
system_light_theme = "Paper"
system_dark_theme = "Ink"
language = "en"
focus_mode = false
typewriter_mode = false
code_line_numbers = true
preview_adaptive_width = false
heading_menu_max_level = 5        # 5 或 6
sync_scroll = false
sidebar_visible = true
sidebar_tab = "files"             # "files" 或 "outline"
outline_position = "left"        # "left" or "right"
outline_visible = true
block_handle_menu = true
slash_commands_enabled = true
show_hidden_files = false
markdown_auto_pair = true
visual_code_folding = false        # 可视化编辑中的“折叠代码 / 展开代码”控件

# 可选的按平面字体;缺省时先跟随主题,再回退到内置默认
# (源码/正文为系统 UI 字体,代码为 JetBrains Mono)。
# editor_font_family = "Cascadia Code"
# rendered_font_family = "Georgia"
# code_font_family = "JetBrains Mono"

[auto_save]
enabled = true
delay_secs = 5

[git]
background_check = false

[export]
backend = "builtin"              # or "pandoc"; PDF/DOCX only
pdf_engine = "xelatex"            # used by the pandoc backend
```

配置、恢复文件、主题和按日轮换的诊断日志均使用适合各平台的 Markion 数据目录。启动前设置 `RUST_LOG=debug` 可获得更详细的日志。

**偏好设置 → 外观**中的行间距按默认行高的 75%–300% 调节，默认 100%，不改变字号。段落间距独立设置，范围为 0–128px；两者即时生效并在重启后保留。

## 导出

Markion 可导出为：

- 用于准备微信富文本内容的本地 MarkNice 工作区
- Markdown
- 带样式 HTML 和纯 HTML
- LaTeX
- DOCX
- PDF
- PNG 和 JPEG 文档快照

PDF 与 DOCX 默认使用内置导出器，无需外部转换工具。在导出偏好中选择 `backend = "pandoc"` 后会调用源自 Typune 的 Pandoc 引擎。引擎不可用或转换失败时会回退到内置导出器，状态栏会注明实际后端。内置 PDF 支持分页、嵌入字体与中文回退、标题、代码、表格、图片和公式。PNG/JPEG 快照复用该排版引擎。

内置 PDF 导出会把支持的 `mermaid` 代码块渲染成矢量图，按比例缩放，让每张图完整显示在一页内。Word 导出会把图表嵌入为图片。无法渲染的图表会保留源码。如需展示代码，可将围栏语言设为 `mmd` 或 `mermaid-source`。

导出 Word 或 PDF 前可核对当前草稿、纸张、目录、标题和资源。用“下一处”查看标题跳级、图片风险和宽表或长表提示。“定位原文”会退出检查并转到对应行。可以取消，也可以带着提示继续。请在成品中复核字体回退、表格跨页、重复脚注、图表与公式。Word 中受支持的公式可编辑。失败后可以重试并另选可写位置，成功后可打开成品或在文件夹中显示。

## Word 排版

在 **偏好设置 → 导出** 选择内置后端，先选排版预设，再按需微调。重新选择预设会重置排版参数，保留已选封面文件及填写的封面文字。**导出 → DOCX** 会按保存的设置先检查稿件，确认后再选择文件名。

| 预设 | 正文与段距 | 默认选项 |
| --- | --- | --- |
| 标准文档 | 10.5 磅、125% 行距、段后 6 磅 | 无封面，单元格左右 6 磅、上下 3 磅，大型宽图可横排 |
| 专业报告 | 12 磅、150% 行距、段后 6 磅 | 首行缩进两字符、独立封面、两级目录、页眉标题和页码，单元格左右 6 磅、上下 4 磅 |
| 紧凑文档 | 10 磅、105% 行距、段后 3 磅 | 默认全篇纵向，单元格左右 4 磅、上下 2 磅 |

Windows 下内置导出默认使用微软雅黑。可独立调整字体、字号、行距、段前段后和首行缩进。浏览器里打开 **发布与导出（MarkNice）→ Word 排版**，设置后点 **完成**，再点 **存为 Word**。留空的参数沿用主题的打印默认值。设置仅留在当前标签页，封面文件只在本机读取。

- **封面** 的标题、副标题和署名、版本或日期均可在 Word 中编辑。主标题留空时自动取文档标题。无背景时可将开篇短引用移到封面，使用背景图时引用保留在正文。可选纵向 PNG、JPEG 或首页含整页嵌入式图片的 DOCX。背景会铺满纸张，请尽量匹配纸张比例，并在左上方给文字留白。图片上限 16 MiB、4000 万像素，DOCX 上限 32 MiB。仅提取底图，模板原有文本框、正文、页眉、宏和外链均不导入。无可用图片时会在写入前提示。
- **页面与导航** 可选 1 至 3 级目录、章节另起一页、页眉标题及从正文第 1 页开始的页码。图表题注和独立公式编号可选。如果目录页码或编号尚未刷新，在 Word 中按 **Ctrl+A**，再按 **F9** 更新域。
- **表格** 可调整单元格左右及上下边距、突出表头、跨页重复表头和隔行底色。Markdown 表格优先使用指定列宽，未指定时按内容分配。Word 仍可能拆分高于一页的行。
- **公式、列表和图表** 保留原生可编辑公式及列表编号。无法用原生公式表示的图形表达式可回退到高清图片。大型宽幅 Mermaid 图可单独横向分页，后文恢复纵向。

## Word 导入

选择 **文件 → 导入 Word（.docx）**，或将 `.docx` 拖到编辑区或预览区。Markion 在本地转换并显示报告。如果报告提示可能丢失内容，需要明确选择继续。确认后，转换结果会在新的未保存标签页中打开，可以立即编辑和预览，之后再按 **保存** 选择 Markdown 路径。支持的内嵌图片会随 Markdown 一起保存。如果嵌入图片会使 Markdown 超过 16 MiB，报告会提示另存为 Markdown，并把图片放在同级的 `<文件名>.assets/` 目录。移动或复制时请将这两项一并带走。修订按“接受后的视图”导入。支持的格式、资源限制和诊断详见 [Word 导入说明](word-import.md)。

打开 MarkNice 前请检查快照时间和保存状态。可用“定位原文”检查本地图片。浏览器保留最初的快照标记，预览会列出复制富文本时略过的本地图片。浏览器编辑只在本次会话内有效，刷新会回到初始快照。需要长期保存的修改请在 Markion 中完成。

选择 **导出 → 发布与导出（MarkNice）** 可在默认浏览器中将当前内存文档打开到一个私有的本地回环工作区。内置编辑器外观尽量贴近固定版本的 MarkNice 编辑区（双卡片、红绿灯标题栏、SVG 工具栏、375px 手机框），而不会带入营销站点。主题、渲染器、数学公式排版和应用脚本全部离线可用；公式以自包含的内联 SVG（MathJax）渲染，粘贴到公众号草稿时不会被清洗破坏，也不会出现重复。浏览器中的编辑仅保留在该标签页内，永远不会写回 Markion。浏览器工作区里的 **导入 Word** 只在当前浏览器会话中把 `.docx` 转成 Markdown；若要带回 Markion，请使用 **复制 MD** 或自行另存会话中的 Markdown。托管的本地图可以预览，但复制时会显式排除它们，因为本地 blob 无法发布到微信；远程图片仍可能访问其原始主机。工作区还可以复制当前 Markdown、将主题化预览存为 HTML、存为浏览器生成的 Word，或通过打印对话框 **存为 PDF**（打印的是当前主题化、已消毒的 MarkNice 预览）。浏览器 Word/PDF 与 Markion 原生/Pandoc 导出不同。工作区不提供导入 Markdown、导入 PDF、导入本地图片或示例文档。如果剪贴板权限或两小时会话过期，请重新授权或从 Markion 重新启动。

## 性能

- 关闭最后一个使用大图的标签后，编辑器会释放占用至少 8 MiB 的解码预览，再次打开可能需要重新解码。阈值按解码后的像素占用计算，与磁盘文件大小无关。原图保持不变。
- 编辑长文时会复用首尾未变的区段。涉及引用式链接、脚注或未闭合代码围栏的修改仍可能触发全文解析。
- 预览块、可视化编辑块、大纲、统计信息和行数均按文档版本缓存，并通过 `Arc` 共享。
- 语法高亮会跨编辑复用，语法库在后台预热。
- 撤销快照不包含派生缓存；编辑器按版本复用缓存的文本句柄。
- 预览/可视化编辑列表仅更新变化范围，文件树限制每帧渲染的行数，换行后的源码行会测量实际渲染高度。

局部编辑后，带源码映射的可视化编辑模型会增量复用可独立解析的区域；当 Markdown 上下文或字节范围无法确定时，则回退为完整派生。分栏/阅读预览仍使用防抖与缓存。Markion 仍使用 `String` 而非 rope 文本缓冲区，部分语义读取也会有意执行完整解析。既有 Windows 1 MiB 混合文档模型输入 P50/P95 为 10.33/11.24 ms；另一轮 1080 次 OS 输入的回调至光标 paint P50/P95 为 26.63/33.14 ms。这些结果仅代表对应机器与文档，不含完整 OS 输入传输和 GPU 呈现；详见[方法与原始证据](verification/windows-native-input-2026-11-11.md)。

## 当前限制

- 可视化编辑以所见即所得为默认呈现契约，同时保留标准 Markdown；暂无字节精确渲染证明的结构会以源码作为过渡编辑通道（登记在 [WYSIWYG 覆盖路线图](visual-editing-quality.md)中），而不会猜测富文本树变更；仅当可证明存在不重叠的源码边界时才提供块级重排。剩余缺口包括多行或畸形图片，以及无法证明精确归属的残余源码范围；矩阵逐项追踪这些缺口。
- 屏幕渲染（分栏/阅读预览与可视化编辑）使用内嵌的 RaTeX 引擎排版数学公式；LaTeX 导出保留原生 `$...$`/`$$...$$` 源码交给读者自己的工具链处理，内置 DOCX 导出器会把支持的公式转换为原生 Word 数学公式，不能转换的公式保留可读源码后备。
- 可视化表格单元格支持直接编辑，且选区完全落在一个单元格内时可使用加粗/斜体/行内代码/链接。GFM 表列宽可拖拽，并以紧挨表格前的 HTML 注释（`<!-- markion-cols:… -->`）写入源码；也可用表格手柄菜单中的**均分列宽**一步均分各列，可一次撤销。行内图片宽度为 10–100% 的整数，且支持拖拽缩放。图片在可视化编辑中保留图片或有界错误呈现，通过“图片属性”编辑可精确定位的实例；不确定形式和原始语法请在整篇源码模式中编辑，无法解析的表格保留保守的源码路径。GFM 合并格、任意多块单元格和图片像素裁剪不受支持。
- 应用内签名更新现已支持 Windows NSIS、已安装的 macOS `.app`、Linux AppImage 以及 Linux DEB/RPM/pacman（通过 `pkexec` 提权调用系统包管理器），并在完成 Minisign 验证后自动重启；Windows 便携版 `.zip` 与无法原地升级的运行方式仍回退浏览器下载，且更新验证与 Windows Authenticode 或 Linux 软件源 GPG 签名不同。
- 尚未实现完整的自定义主题安装界面。
- 导出使用各格式的排版而非截取编辑器像素；超大文档尚未在所有派生子系统中使用 rope 或完全增量解析。

## 开发

桌面应用使用 GPUI 0.3.0 和 `gpui_platform`。请安装 Rustup 和对应操作系统的原生构建工具。在仓库根目录，Rustup 会选择 `rust-toolchain.toml` 指定的稳定版编译器。可在该目录运行 `rustc --version` 确认 Cargo 使用的版本。 [GPUI 安装指南](https://gpui.rs/docs/installation/) · [上游版本](https://github.com/zed-industries/gpui/releases/tag/v0.3.0)

- Windows 使用 Rust MSVC 工具链、MSVC C++ 构建工具和 Windows SDK。
- macOS 安装 Xcode Command Line Tools。Markion 启用了 GPUI 的运行时 Metal 着色器编译。
- Linux 安装 CI 列出的 Wayland、X11、xkbcommon 和 fontconfig 开发包。GPUI 的 wgpu 渲染器在桌面会话中可使用 Vulkan 或 OpenGL。 [CI 构建配置](../.github/workflows/release.yml) · [图形故障排查](linux-gpu-troubleshooting.md)

在仓库根目录运行以下命令。

```powershell
cargo run
cargo build
pwsh ./scripts/check-quality.ps1
```

质量命令会检查 Rust 格式与代码检查（lint）、完整 Cargo workspace 测试套件、固定的 MarkNice bundle，以及严格模式下的所有 OpenSpec 工件。另请参阅[本地 MarkNice 工作区指南](marknice-workspace.md)与[可视化编辑支持与工程契约](visual-editing-quality.md)。

根包是 `markion` 应用 crate。源自 Typune 且不依赖 GPUI 的库 crate 位于 `crates/*`：

```powershell
cargo test -p markdown
cargo test -p export
cargo test --workspace
```

普通 `cargo test` 只测试根包；使用 `cargo test --workspace` 可测试全部成员。在 Windows 上，应用构建为 GUI 子系统可执行文件；完成调试构建后还可直接运行：

```powershell
.\target\debug\markion.exe
```

## 许可证

Markion 使用 [MIT 许可证](../LICENSE)。
