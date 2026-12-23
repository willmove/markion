//! Public domain types shared between the core library and the UI layer.
//!
//! These are plain data structures (with only trivial constructors / trait
//! impls). Behavior on [`MarkdownDocument`](crate::MarkdownDocument) lives in
//! the crate root and the `document` module group.

use crate::inline_edit::ImagePresentation;
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Markdown,
    Html,
    PlainHtml,
    Pdf,
    Latex,
    Docx,
    Png,
    Jpeg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub title: String,
    pub anchor: String,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub line: usize,
    pub column: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footnote {
    pub label: String,
    pub text: String,
    pub references: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchOptions {
    pub query: String,
    pub case_sensitive: bool,
    pub regex: bool,
}

impl SearchOptions {
    pub fn literal(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            case_sensitive: false,
            regex: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatchRange {
    pub range: Range<usize>,
    pub line: usize,
    pub column: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaceResult {
    pub replacements: usize,
    pub selected_range: Option<Range<usize>>,
}

/// Default Format-menu heading depth (H1–H5, matching Markion's visible Format menu).
pub const DEFAULT_HEADING_MENU_MAX_LEVEL: u8 = 5;

/// Extended Format-menu heading depth (H1–H6).
pub const EXTENDED_HEADING_MENU_MAX_LEVEL: u8 = 6;

/// Default source-editor font size in logical pixels.
pub const DEFAULT_EDITOR_FONT_SIZE: u16 = 14;
/// Smallest supported source-editor font size in logical pixels.
pub const MIN_EDITOR_FONT_SIZE: u16 = 10;
/// Largest supported source-editor font size in logical pixels.
pub const MAX_EDITOR_FONT_SIZE: u16 = 32;

/// Default rendered-document body font size in logical pixels.
pub const DEFAULT_RENDERED_FONT_SIZE: u16 = 16;
/// Smallest supported rendered-document body font size in logical pixels.
pub const MIN_RENDERED_FONT_SIZE: u16 = 10;
/// Largest supported rendered-document body font size in logical pixels.
pub const MAX_RENDERED_FONT_SIZE: u16 = 32;

/// Default gap after a rendered paragraph in logical pixels.
pub const DEFAULT_PARAGRAPH_SPACING: u16 = 12;
/// Smallest supported rendered paragraph gap in logical pixels.
pub const MIN_PARAGRAPH_SPACING: u16 = 0;
/// Largest supported rendered paragraph gap in logical pixels.
pub const MAX_PARAGRAPH_SPACING: u16 = 128;

/// Document line heights as a percentage of the existing typography.
pub const DEFAULT_LINE_SPACING: u16 = 100;
pub const MIN_LINE_SPACING: u16 = 75;
pub const MAX_LINE_SPACING: u16 = 300;

/// Clamps the document line-spacing percentage before narrowing to `u16`.
pub fn normalize_line_spacing(value: i64) -> u16 {
    value.clamp(MIN_LINE_SPACING as i64, MAX_LINE_SPACING as i64) as u16
}

/// Default fenced-code font size in logical pixels (the historical value at
/// the 14px reading default; used only when no explicit size is stored).
pub const DEFAULT_CODE_FONT_SIZE: u16 = 12;
/// Smallest supported fenced-code font size in logical pixels.
pub const MIN_CODE_FONT_SIZE: u16 = 10;
/// Largest supported fenced-code font size in logical pixels.
pub const MAX_CODE_FONT_SIZE: u16 = 32;

/// Normalizes a persisted heading-menu depth to the supported values `5` or `6`.
pub fn normalize_heading_menu_max_level(level: u8) -> u8 {
    if level >= EXTENDED_HEADING_MENU_MAX_LEVEL {
        EXTENDED_HEADING_MENU_MAX_LEVEL
    } else {
        DEFAULT_HEADING_MENU_MAX_LEVEL
    }
}

/// Clamps a source-editor font size read from UI or persisted configuration.
pub fn normalize_editor_font_size(value: i64) -> u16 {
    value.clamp(MIN_EDITOR_FONT_SIZE as i64, MAX_EDITOR_FONT_SIZE as i64) as u16
}

/// Clamps a rendered-document body font size read from UI or configuration.
pub fn normalize_rendered_font_size(value: i64) -> u16 {
    value.clamp(MIN_RENDERED_FONT_SIZE as i64, MAX_RENDERED_FONT_SIZE as i64) as u16
}

/// Clamps a rendered paragraph gap read from UI or persisted configuration.
pub fn normalize_paragraph_spacing(value: i64) -> u16 {
    value.clamp(MIN_PARAGRAPH_SPACING as i64, MAX_PARAGRAPH_SPACING as i64) as u16
}

/// Clamps an explicit fenced-code font size read from UI or configuration.
pub fn normalize_code_font_size(value: i64) -> u16 {
    value.clamp(MIN_CODE_FONT_SIZE as i64, MAX_CODE_FONT_SIZE as i64) as u16
}

/// Code display theme for fenced code blocks: selects the token
/// palette and block chrome. Default is Dark (the historical look).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeTheme {
    #[default]
    Dark,
    Light,
    Follow,
}

impl CodeTheme {
    /// Parses a persisted `code_theme` value; unknown values fall back to Dark.
    pub fn from_config(value: &str) -> Self {
        if value.eq_ignore_ascii_case("auto") {
            Self::Follow
        } else if value.eq_ignore_ascii_case("light") {
            Self::Light
        } else {
            Self::Dark
        }
    }

    /// The value written back to `config.toml`.
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Follow => "auto",
        }
    }
}

/// Maximum number of paths kept in the recent-files list.
pub const MAX_RECENT_FILES: usize = 10;

/// Maximum number of recent workspace snapshots kept in `session.toml`.
pub const MAX_RECENT_WORKSPACES: usize = 10;

/// One workspace's path-backed tab snapshot (no cursor / dirty text).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspaceSnapshot {
    pub root: PathBuf,
    pub open_files: Vec<PathBuf>,
    pub active_file: Option<PathBuf>,
}

impl WorkspaceSnapshot {
    pub fn new(root: PathBuf, open_files: Vec<PathBuf>, active_file: Option<PathBuf>) -> Self {
        let active_file = active_file.filter(|path| open_files.iter().any(|open| open == path));
        Self {
            root,
            open_files,
            active_file,
        }
    }
}

/// Keep only paths that sit under `root` (caller should normalize both sides).
pub fn filter_paths_in_workspace_root(
    root: &Path,
    paths: impl IntoIterator<Item = PathBuf>,
) -> Vec<PathBuf> {
    paths
        .into_iter()
        .filter(|path| path.starts_with(root))
        .collect()
}

/// Move `snapshot` to the front of `workspaces` by root identity, capping length.
pub fn touch_workspace_snapshot(
    workspaces: &mut Vec<WorkspaceSnapshot>,
    snapshot: WorkspaceSnapshot,
    max: usize,
) {
    workspaces.retain(|entry| entry.root != snapshot.root);
    workspaces.insert(0, snapshot);
    if workspaces.len() > max {
        workspaces.truncate(max);
    }
}

/// Built-in window size used when no valid `[layout]` size has been recorded.
pub const DEFAULT_WINDOW_WIDTH: f32 = 1180.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 760.0;
/// Size floor: values below this fall back to [`DEFAULT_WINDOW_WIDTH`] /
/// [`DEFAULT_WINDOW_HEIGHT`] rather than being clamped up.
pub const MIN_WINDOW_WIDTH: f32 = 640.0;
pub const MIN_WINDOW_HEIGHT: f32 = 480.0;
/// Minimum intersection height (logical pixels) that counts as “the window
/// still has a grabable chrome strip on a connected display.”
pub const TITLE_BAR_VISIBLE_STRIP: f32 = 24.0;

/// Default and clamp range for the sidebar column width (logical pixels).
pub const DEFAULT_SIDEBAR_WIDTH: f32 = 230.0;
pub const SIDEBAR_MIN_WIDTH: f32 = 150.0;
pub const SIDEBAR_MAX_WIDTH: f32 = 480.0;

/// Default and clamp range for the Split Preview editor/preview divider.
pub const DEFAULT_EDITOR_SPLIT_RATIO: f32 = 0.5;
pub const EDITOR_SPLIT_RATIO_MIN: f32 = 0.15;
pub const EDITOR_SPLIT_RATIO_MAX: f32 = 0.85;

/// Optional chrome geometry stored under `[layout]` in `session.toml`.
///
/// Every field is optional so older session files and partial tables keep
/// working. Missing or invalid numbers are normalized by the helpers below.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionLayout {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub maximized: bool,
    pub sidebar_width: Option<f32>,
    pub outline_width: Option<f32>,
    pub editor_split_ratio: Option<f32>,
}

impl SessionLayout {
    /// True when nothing has been recorded and the table can be omitted.
    pub fn is_empty(&self) -> bool {
        self.x.is_none()
            && self.y.is_none()
            && self.width.is_none()
            && self.height.is_none()
            && !self.maximized
            && self.sidebar_width.is_none()
            && self.outline_width.is_none()
            && self.editor_split_ratio.is_none()
    }

    pub fn normalized_window_size(&self) -> (f32, f32) {
        normalize_window_size(self.width, self.height)
    }

    pub fn normalized_sidebar_width(&self) -> f32 {
        normalize_sidebar_width(self.sidebar_width)
    }

    pub fn normalized_outline_width(&self) -> f32 {
        normalize_sidebar_width(self.outline_width)
    }

    pub fn normalized_split_ratio(&self) -> f32 {
        normalize_editor_split_ratio(self.editor_split_ratio)
    }
}

/// Accept a finite size at or above the floor; otherwise use the built-in default.
pub fn normalize_window_size(width: Option<f32>, height: Option<f32>) -> (f32, f32) {
    match (finite_positive(width), finite_positive(height)) {
        (Some(width), Some(height)) if width >= MIN_WINDOW_WIDTH && height >= MIN_WINDOW_HEIGHT => {
            (width, height)
        }
        _ => (DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT),
    }
}

/// Clamp a recorded sidebar width into the live divider range; missing or
/// non-finite values become [`DEFAULT_SIDEBAR_WIDTH`].
pub fn normalize_sidebar_width(width: Option<f32>) -> f32 {
    match finite_positive(width) {
        Some(width) => width.clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH),
        None => DEFAULT_SIDEBAR_WIDTH,
    }
}

/// Clamp a recorded split ratio into the live divider range; missing or
/// non-finite values become [`DEFAULT_EDITOR_SPLIT_RATIO`].
pub fn normalize_editor_split_ratio(ratio: Option<f32>) -> f32 {
    match ratio.filter(|value| value.is_finite()) {
        Some(ratio) => ratio.clamp(EDITOR_SPLIT_RATIO_MIN, EDITOR_SPLIT_RATIO_MAX),
        None => DEFAULT_EDITOR_SPLIT_RATIO,
    }
}

fn finite_positive(value: Option<f32>) -> Option<f32> {
    value.filter(|value| value.is_finite() && *value > 0.0)
}

/// Axis-aligned rectangle in logical pixels: `(x, y, width, height)`.
pub type LayoutRect = (f32, f32, f32, f32);

/// True when `window` overlaps any display by at least a title-bar-high strip.
pub fn layout_rect_is_visible(window: LayoutRect, displays: &[LayoutRect]) -> bool {
    let (wx, wy, ww, wh) = window;
    if !ww.is_finite() || !wh.is_finite() || ww <= 0.0 || wh <= 0.0 {
        return false;
    }
    displays.iter().any(|&(dx, dy, dw, dh)| {
        if !dw.is_finite() || !dh.is_finite() || dw <= 0.0 || dh <= 0.0 {
            return false;
        }
        let left = wx.max(dx);
        let top = wy.max(dy);
        let right = (wx + ww).min(dx + dw);
        let bottom = (wy + wh).min(dy + dh);
        let width = right - left;
        let height = bottom - top;
        width > 0.0 && height >= TITLE_BAR_VISIBLE_STRIP
    })
}

/// Persisted editor session: recent workspace snapshots (with path-backed tabs),
/// recent files, and optional chrome geometry. Stored separately from
/// [`AppPreferences`] in `session.toml`.
///
/// Top-level `workspace_root` / `open_files` / `active_file` are aliases of the
/// current (first) workspace snapshot for older readers and launch helpers.
///
/// `Eq` is omitted because [`SessionLayout`] carries `f32` fields.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionState {
    pub workspaces: Vec<WorkspaceSnapshot>,
    pub workspace_root: Option<PathBuf>,
    pub open_files: Vec<PathBuf>,
    pub active_file: Option<PathBuf>,
    pub recent_files: Vec<PathBuf>,
    pub pinned_workspaces: Vec<PathBuf>,
    pub reading_positions: Vec<ReadingPosition>,
    pub reading_disabled: bool,
    pub layout: SessionLayout,
}

/// Session-local anchor. Line and heading fingerprints never contain source text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadingPosition {
    pub path: PathBuf,
    pub offset: usize,
    pub column: usize,
    pub fingerprint: String,
    pub heading: String,
    pub inset: u32,
}

impl SessionState {
    pub const MAX_POSITIONS: usize = 128;

    pub fn remember_position(&mut self, position: ReadingPosition) {
        if self.reading_disabled {
            return;
        }
        self.reading_positions.retain(|p| p.path != position.path);
        self.reading_positions.insert(0, position);
        self.reading_positions.truncate(Self::MAX_POSITIONS);
    }

    /// Copy the current workspace snapshot into the top-level alias fields.
    pub fn sync_aliases_from_current(&mut self) {
        if let Some(current) = self.workspaces.first() {
            self.workspace_root = Some(current.root.clone());
            self.open_files = current.open_files.clone();
            self.active_file = current.active_file.clone();
        } else {
            self.workspace_root = None;
            self.open_files.clear();
            self.active_file = None;
        }
    }

    /// Current (most recent) workspace snapshot, if any.
    pub fn current_workspace(&self) -> Option<&WorkspaceSnapshot> {
        self.workspaces.first()
    }

    /// Write or replace the current workspace slot and refresh aliases.
    pub fn set_current_workspace(&mut self, snapshot: WorkspaceSnapshot) {
        touch_workspace_snapshot(&mut self.workspaces, snapshot, MAX_RECENT_WORKSPACES);
        self.sync_aliases_from_current();
    }

    /// Remove a workspace root from the recent list (e.g. vanished folder).
    pub fn remove_workspace(&mut self, root: &Path) {
        self.workspaces.retain(|entry| entry.root != root);
        self.sync_aliases_from_current();
    }

    /// Move `path` to the front of `recent_files`, deduplicating and capping length.
    pub fn touch_recent(&mut self, path: PathBuf) {
        touch_recent_file(&mut self.recent_files, path, MAX_RECENT_FILES);
    }

    /// Remove `path` from the recent-files list if present.
    pub fn remove_recent(&mut self, path: &Path) {
        self.recent_files.retain(|entry| entry != path);
    }

    /// Clear the recent-files list.
    pub fn clear_recent(&mut self) {
        self.recent_files.clear();
    }
}

/// Insert `path` at the front of `recent`, removing duplicates and truncating to `max`.
pub fn touch_recent_file(recent: &mut Vec<PathBuf>, path: PathBuf, max: usize) {
    recent.retain(|entry| entry != &path);
    recent.insert(0, path);
    if recent.len() > max {
        recent.truncate(max);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StartupBehavior {
    #[default]
    RestoreSession,
    Blank,
    OpenFile(Option<PathBuf>),
    OpenFolder(Option<PathBuf>),
}

pub const DEFAULT_INTERFACE_ZOOM: u16 = 100;
pub const INTERFACE_ZOOM_OPTIONS: [u16; 6] = [80, 90, 100, 110, 125, 150];

/// Default theme used for light system appearance when following the desktop.
pub const DEFAULT_SYSTEM_LIGHT_THEME: &str = "Paper";
/// Default theme used for dark system appearance when following the desktop.
pub const DEFAULT_SYSTEM_DARK_THEME: &str = "Ink";

/// Trims a configured system-appearance theme name, falling back to `default`
/// when empty or whitespace-only.
pub fn normalize_system_theme_name(value: &str, default: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        default.to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPreferences {
    pub theme: String,
    pub custom_theme: Option<String>,
    pub follow_system_appearance: bool,
    pub system_light_theme: String,
    pub system_dark_theme: String,
    pub focus_mode: bool,
    pub typewriter_mode: bool,
    pub code_line_numbers: bool,
    pub visual_source_lines: bool,
    pub read_outline_follows_scroll: bool,
    /// Explicit or application-matched palette for rendered code blocks.
    pub code_theme: CodeTheme,
    /// When enabled, long code lines soft-wrap inside the block on reading
    /// surfaces (Read mode, Split Preview's rendered pane); disabled exposes
    /// the content through bounded horizontal scrolling. The Visual Edit
    /// direct code editor always soft-wraps.
    pub code_long_line_wrap: bool,
    /// Show manual code fold controls in Visual Edit.
    pub visual_code_folding: bool,
    /// Explicit fenced-code font size in logical pixels. `None` derives the
    /// size from the rendered body size (the historical behavior).
    pub code_font_size: Option<u16>,
    pub preview_adaptive_width: bool,
    /// Optional rendered column cap in body ems. None retains the 860 px cap.
    pub reading_measure: Option<u16>,
    /// Source-editor font size in logical pixels.
    pub editor_font_size: u16,
    /// Visual Edit and preview/read body font size in logical pixels.
    pub rendered_font_size: u16,
    /// Bottom gap after rendered paragraph blocks in logical pixels.
    pub paragraph_spacing: u16,
    /// Line-height percentage relative to the default document typography.
    pub line_spacing: u16,
    /// Explicit font family for the Markdown source editor surface. `None`
    /// follows the active theme's `[fonts]` editor entry, then the built-in
    /// default (`.SystemUIFont`).
    pub editor_font_family: Option<String>,
    /// Explicit font family for rendered body text (Visual Edit, Split
    /// Preview's rendered pane, Read mode). `None` follows the active theme's
    /// `[fonts]` rendered entry, then `.SystemUIFont`.
    pub rendered_font_family: Option<String>,
    /// Explicit font family for code surfaces (fenced code blocks, Visual
    /// Edit source islands, reference-definition views). `None` follows the
    /// active theme's `[fonts]` code entry, then "JetBrains Mono".
    pub code_font_family: Option<String>,
    /// Maximum ATX heading level exposed in the Format menu and shortcut
    /// reference. Allowed values are `5` (default) and `6`.
    pub heading_menu_max_level: u8,
    pub compact_interface: bool,
    pub compact_translucency: bool,
    pub interface_zoom: u16,
    /// When enabled and the active view mode is Split Preview, the source
    /// editor and rendered preview panes stay aligned by Markdown source position.
    /// Disabled by default; no effect in Edit or Read mode.
    pub sync_scroll: bool,
    /// When enabled, the file-tree panel lists hidden entries (dotfile names
    /// on every platform, plus Windows-hidden-attribute entries on Windows).
    /// Disabled by default; the always-excluded build/dependency noise list
    /// (`target`, `node_modules`, …) stays excluded regardless of this flag.
    pub show_hidden_files: bool,
    /// When enabled, the file-tree panel also lists P1 source-code files
    /// (`.rs`, `.ts`, `.py`, `.html`, `.css`, `.sh`, …) alongside Markdown,
    /// curated text, P0 config/data files, and supported images. Disabled by
    /// default so writing workspaces stay low-noise; direct open gates accept
    /// code files regardless of this flag.
    pub show_code_files: bool,
    /// When enabled, Visual Edit keeps non-empty inline syntax out of the
    /// text flow. Disabled by default, which preserves caret-triggered reveal.
    pub stable_visual_inline: bool,
    /// Show formatting actions beside selected text in Visual Edit.
    pub selection_toolbar_enabled: bool,
    pub punctuation_adjacent_bold: bool,
    /// Show quick block settings after an ordinary Visual Edit grip click.
    pub block_handle_menu: bool,
    /// Show quick commands for `/` and `、` queries in Visual Edit. Enabled by default.
    pub slash_commands_enabled: bool,
    /// When enabled, opening a supported document or image through a
    /// non-explicit entry (File → Open, file-tree click, drag-and-drop,
    /// Open Recent) replaces the active tab when that is safe (an image or
    /// a clean, non-dirty document tab, including a pristine untitled or
    /// welcome document); a dirty active tab — named or untitled — makes
    /// the open divert to a new tab instead. Disabled by default.
    pub open_in_current_tab: bool,
    /// Reuse a running Markion window for files opened by the operating system.
    /// Enabled by default.
    pub single_instance: bool,
    /// When enabled, typing a Markdown opener (`*`, `_`, `` ` ``, `$`, `(`,
    /// `[`, `{`, `"`, `'`) inserts the matching closer. Enabled by default.
    pub markdown_auto_pair: bool,
    /// None follows the launch context. A saved toggle takes precedence.
    pub sidebar_visible: Option<bool>,
    pub sidebar_tab: SidebarTab,
    /// Side of the document workspace used while the Outline tab is active.
    /// Files always remains on the left.
    pub outline_position: OutlinePosition,
    /// Visibility of the independent right outline; unused for Left placement.
    pub outline_visible: bool,
    /// Interface language preference code (e.g. "en", "zh"). Stored as a
    /// raw string (not a typed [`crate::i18n::Language`]) to keep `model`
    /// dependency-free; the UI layer interprets it via `Language::from_code`.
    pub language: String,
    pub startup: StartupBehavior,
    /// Legacy option requesting a startup check even before the regular
    /// five-hour interval expires.
    pub check_for_updates_on_startup: bool,
    /// Download authenticated updates in the background; installation always
    /// requires confirmation. Defaults to true, including for older configs.
    pub automatically_download_updates: bool,
    /// ISO-8601 timestamp of the most recent update check (manual or
    /// startup or periodic). Used to throttle automatic checks to every five hours.
    pub last_update_check: Option<String>,
    /// Auto-save behavior. Configurable only via the config file, not the
    /// Preferences panel.
    pub auto_save: AutoSavePreferences,
    /// Code block formatting defaults ([code_blocks] table).
    pub code_blocks: CodeBlockFormatPreferences,
    /// Git executable discovery and optional remote-check defaults. Repository
    /// bindings and approved paths live in the separate `git-sync.toml` file.
    pub git: GitPreferences,
    /// Export behavior ([export] table). Configurable only via the config
    /// file, not the Preferences panel.
    pub export: ExportPreferences,
    /// Image insertion, resource-directory, and external uploader settings.
    /// Cloud-provider credentials remain owned by the configured external
    /// uploader and are never stored here.
    pub images: ImagePreferences,
    /// Optional AI configuration; credentials live in the platform credential store.
    pub ai: markion_ai::AiPreferences,
    /// Menu-action shortcut overrides ([shortcuts] table): stable action id
    /// -> GPUI keystroke string. Actions without an entry use their default
    /// binding.
    pub shortcut_overrides: std::collections::BTreeMap<String, String>,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            theme: "Paper".to_string(),
            custom_theme: None,
            follow_system_appearance: false,
            system_light_theme: DEFAULT_SYSTEM_LIGHT_THEME.to_string(),
            system_dark_theme: DEFAULT_SYSTEM_DARK_THEME.to_string(),
            focus_mode: false,
            typewriter_mode: false,
            code_line_numbers: true,
            visual_source_lines: false,
            read_outline_follows_scroll: false,
            code_theme: CodeTheme::default(),
            code_long_line_wrap: true,
            visual_code_folding: false,
            code_font_size: None,
            preview_adaptive_width: false,
            reading_measure: None,
            editor_font_size: DEFAULT_EDITOR_FONT_SIZE,
            rendered_font_size: DEFAULT_RENDERED_FONT_SIZE,
            paragraph_spacing: DEFAULT_PARAGRAPH_SPACING,
            line_spacing: DEFAULT_LINE_SPACING,
            editor_font_family: None,
            rendered_font_family: None,
            code_font_family: None,
            heading_menu_max_level: DEFAULT_HEADING_MENU_MAX_LEVEL,
            compact_interface: true,
            compact_translucency: true,
            interface_zoom: DEFAULT_INTERFACE_ZOOM,
            sync_scroll: false,
            show_hidden_files: false,
            show_code_files: false,
            stable_visual_inline: false,
            selection_toolbar_enabled: false,
            punctuation_adjacent_bold: true,
            block_handle_menu: true,
            slash_commands_enabled: true,
            open_in_current_tab: false,
            single_instance: true,
            markdown_auto_pair: true,
            sidebar_visible: None,
            sidebar_tab: SidebarTab::default(),
            outline_position: OutlinePosition::default(),
            outline_visible: true,
            language: "en".to_string(),
            startup: StartupBehavior::default(),
            check_for_updates_on_startup: false,
            automatically_download_updates: true,
            last_update_check: None,
            auto_save: AutoSavePreferences::default(),
            code_blocks: CodeBlockFormatPreferences::default(),
            git: GitPreferences::default(),
            export: ExportPreferences::default(),
            images: ImagePreferences::default(),
            ai: markion_ai::AiPreferences::default(),
            shortcut_overrides: std::collections::BTreeMap::new(),
        }
    }
}

pub const DEFAULT_IMAGE_RESOURCE_DIRECTORY: &str = "{document}.assets";
pub const DEFAULT_IMAGE_TRANSFER_TIMEOUT_SECS: u64 = 60;
pub const MIN_IMAGE_TRANSFER_TIMEOUT_SECS: u64 = 5;
pub const MAX_IMAGE_TRANSFER_TIMEOUT_SECS: u64 = 600;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LocalImagePolicy {
    Keep,
    #[default]
    Copy,
    Upload,
}

impl LocalImagePolicy {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Copy => "copy",
            Self::Upload => "upload",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "keep" => Self::Keep,
            "upload" => Self::Upload,
            _ => Self::Copy,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClipboardImagePolicy {
    #[default]
    Save,
    Upload,
}

impl ClipboardImagePolicy {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Save => "save",
            Self::Upload => "upload",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "upload" => Self::Upload,
            _ => Self::Save,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RemoteImagePolicy {
    #[default]
    Keep,
    Download,
    Upload,
}

impl RemoteImagePolicy {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Download => "download",
            Self::Upload => "upload",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "download" => Self::Download,
            "upload" => Self::Upload,
            _ => Self::Keep,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ImageUploaderKind {
    #[default]
    None,
    PicGoHttp,
    PicGoCore,
    Command,
}

impl ImageUploaderKind {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::PicGoHttp => "picgo-http",
            Self::PicGoCore => "picgo-core",
            Self::Command => "command",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "picgo-http" => Self::PicGoHttp,
            "picgo-core" => Self::PicGoCore,
            "command" => Self::Command,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PicGoHttpPreferences {
    pub endpoint: String,
}

impl Default for PicGoHttpPreferences {
    fn default() -> Self {
        Self {
            endpoint: "http://127.0.0.1:36677/upload".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PicGoCorePreferences {
    pub executable: Option<String>,
    pub launcher_args: Vec<String>,
    pub config_path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CustomImageCommandPreferences {
    pub executable: Option<String>,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePreferences {
    pub local_policy: LocalImagePolicy,
    pub clipboard_policy: ClipboardImagePolicy,
    pub remote_policy: RemoteImagePolicy,
    pub directory: String,
    pub uploader: ImageUploaderKind,
    pub timeout_secs: u64,
    pub picgo_http: PicGoHttpPreferences,
    pub picgo_core: PicGoCorePreferences,
    pub command: CustomImageCommandPreferences,
}

impl Default for ImagePreferences {
    fn default() -> Self {
        Self {
            local_policy: LocalImagePolicy::default(),
            clipboard_policy: ClipboardImagePolicy::default(),
            remote_policy: RemoteImagePolicy::default(),
            directory: DEFAULT_IMAGE_RESOURCE_DIRECTORY.to_string(),
            uploader: ImageUploaderKind::default(),
            timeout_secs: DEFAULT_IMAGE_TRANSFER_TIMEOUT_SECS,
            picgo_http: PicGoHttpPreferences::default(),
            picgo_core: PicGoCorePreferences::default(),
            command: CustomImageCommandPreferences::default(),
        }
    }
}

pub fn normalize_image_transfer_timeout_secs(value: i64) -> u64 {
    value.clamp(
        MIN_IMAGE_TRANSFER_TIMEOUT_SECS as i64,
        MAX_IMAGE_TRANSFER_TIMEOUT_SECS as i64,
    ) as u64
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPreferences {
    /// Which implementation produces PDF/DOCX exports. The default is the
    /// dependency-free built-in writers; `Pandoc` keeps the engine-first flow
    /// with the silent built-in fallback.
    pub backend: ExportBackendPreference,
    /// Pandoc PDF engine used by the engine-first PDF export path
    /// (`--pdf-engine=`), e.g. "xelatex", "pdfroff", "tectonic".
    pub pdf_engine: String,
    /// Explicit pandoc binary path for the engine-first PDF/DOCX export paths.
    /// `None` locates `pandoc` on the system PATH.
    pub pandoc_path: Option<String>,
    /// User-supplied pandoc `--reference-doc` for engine-first DOCX export.
    /// `None` (or a path that does not exist) uses the bundled template.
    pub reference_doc: Option<String>,
    /// Pandoc engine PDF font overrides: `mainfont` and `CJKmainfont`
    /// variables. `None` lets pandoc/xelatex use its own defaults (the
    /// platform CJK default is supplied automatically for CJK documents).
    pub pdf_mainfont: Option<String>,
    pub pdf_cjk_font: Option<String>,
    /// PDF export options ([export.pdf] table), configured on the
    /// Preferences panel Export tab, honored by the built-in PDF writer and
    /// mapped onto pandoc variables on the engine path.
    pub pdf: PdfExportOptions,
    /// DOCX export options ([export.docx] table), configured on the
    /// Preferences panel Export tab and honored by both backends.
    pub docx: DocxExportOptions,
}

impl Default for ExportPreferences {
    fn default() -> Self {
        Self {
            backend: ExportBackendPreference::default(),
            pdf_engine: "xelatex".to_string(),
            pandoc_path: None,
            reference_doc: None,
            pdf_mainfont: None,
            pdf_cjk_font: None,
            pdf: PdfExportOptions::default(),
            docx: DocxExportOptions::default(),
        }
    }
}

/// Which implementation produces PDF/DOCX exports — Markion's built-in
/// writers or the absorbed Typune pandoc engine. This is the persisted
/// preference; the runtime [`ExportBackend`] reports what actually produced
/// a file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ExportBackendPreference {
    /// Built-in PDF/DOCX writers produce the file directly; no pandoc
    /// subprocess is spawned (default).
    #[default]
    BuiltIn,
    /// Pandoc engine first, silently falling back to the built-in writers
    /// when the binary is missing or the conversion fails.
    Pandoc,
}

impl ExportBackendPreference {
    /// Config-file token ([export] `backend`).
    pub fn config_value(self) -> &'static str {
        match self {
            Self::BuiltIn => "builtin",
            Self::Pandoc => "pandoc",
        }
    }

    /// Parses a config token; unknown values fall back to BuiltIn.
    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "pandoc" | "engine" => Self::Pandoc,
            _ => Self::BuiltIn,
        }
    }
}

/// Page size for PDF export. The built-in writer renders the matching page
/// geometry; the pandoc engine maps it to the geometry variable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PdfPageSize {
    #[default]
    A4,
    Letter,
    Legal,
}

impl PdfPageSize {
    /// (width, height) in millimetres.
    pub fn dimensions_mm(self) -> (f32, f32) {
        match self {
            Self::A4 => (210.0, 297.0),
            Self::Letter => (215.9, 279.4),
            Self::Legal => (215.9, 355.6),
        }
    }

    /// Config-file token ([export.pdf] `page_size`).
    pub fn config_value(self) -> &'static str {
        match self {
            Self::A4 => "a4",
            Self::Letter => "letter",
            Self::Legal => "legal",
        }
    }

    /// Parses a config token; unknown values fall back to A4.
    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "letter" => Self::Letter,
            "legal" => Self::Legal,
            _ => Self::A4,
        }
    }
}

/// User-facing PDF export options, persisted as the last-used choices. All
/// four are honored by the built-in PDF writer; the pandoc engine path maps
/// page size to `--variable=geometry:` and `toc` to `--toc`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfExportOptions {
    pub page_size: PdfPageSize,
    /// Page margin (all sides) in millimetres.
    pub margin_mm: u32,
    /// Table of contents page built from the document headings.
    pub toc: bool,
    /// Page-number footer on every page.
    pub page_numbers: bool,
}

/// Default PDF page margin in millimetres (2.54 cm).
pub const DEFAULT_PDF_MARGIN_MM: u32 = 25;

impl Default for PdfExportOptions {
    fn default() -> Self {
        Self {
            page_size: PdfPageSize::default(),
            margin_mm: DEFAULT_PDF_MARGIN_MM,
            toc: false,
            page_numbers: true,
        }
    }
}

/// Page size for DOCX export. The built-in writer renders the matching
/// `w:pgSz` dimensions; the pandoc engine maps it to `-V papersize=`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocxPageSize {
    #[default]
    A4,
    Letter,
    Legal,
}

impl DocxPageSize {
    /// (width, height) in twips; Letter/Legal share the 8.5in width.
    pub fn dimensions_twips(self) -> (u32, u32) {
        match self {
            Self::A4 => (11906, 16838),
            Self::Letter => (12240, 15840),
            Self::Legal => (12240, 20160),
        }
    }

    /// Config-file token ([export.docx] `page_size`).
    pub fn config_value(self) -> &'static str {
        match self {
            Self::A4 => "a4",
            Self::Letter => "letter",
            Self::Legal => "legal",
        }
    }

    /// Parses a config token; unknown values fall back to A4.
    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "letter" => Self::Letter,
            "legal" => Self::Legal,
            _ => Self::A4,
        }
    }
}

/// How local images are handled on DOCX export.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocxImagePolicy {
    /// Embed local images into the package (default).
    #[default]
    Embed,
    /// Export local images as `alt: url` text instead of embedding them.
    TextFallback,
}

impl DocxImagePolicy {
    /// Config-file token ([export.docx] `image_policy`).
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Embed => "embed",
            Self::TextFallback => "text-fallback",
        }
    }

    /// Parses a config token; unknown values fall back to Embed.
    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "text-fallback" | "text_fallback" | "text" => Self::TextFallback,
            _ => Self::Embed,
        }
    }
}

/// Applying a preset initializes the controls. Overrides remain independent
/// of the editor font, PDF settings and external Pandoc reference document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WordPreset {
    Report,
    Compact,
    #[default]
    #[serde(other)]
    Standard,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct WordLayout {
    pub preset: WordPreset,
    pub font: Option<String>,
    pub font_half_points: u16,
    pub line_percent: u16,
    pub paragraph_before_pt: u16,
    pub paragraph_after_pt: u16,
    pub indent: bool,
    pub cover: bool,
    pub cover_template: Option<String>,
    pub cover_title: String,
    pub cover_subtitle: String,
    pub cover_details: String,
    pub cover_quote: bool,
    pub toc_depth: u16,
    pub page_numbers: bool,
    pub running_title: bool,
    pub chapter_breaks: bool,
    pub landscape: bool,
    pub captions: bool,
    pub equation_numbers: bool,
    pub header_fill: bool,
    pub repeat_header: bool,
    pub banded: bool,
    pub cell_x_pt: u16,
    pub cell_y_pt: u16,
}

impl Default for WordLayout {
    fn default() -> Self {
        Self {
            preset: WordPreset::Standard,
            font: None,
            font_half_points: 21,
            line_percent: 125,
            paragraph_before_pt: 0,
            paragraph_after_pt: 6,
            indent: false,
            cover: false,
            cover_template: None,
            cover_title: String::new(),
            cover_subtitle: String::new(),
            cover_details: String::new(),
            cover_quote: false,
            toc_depth: 2,
            page_numbers: false,
            running_title: false,
            chapter_breaks: false,
            landscape: true,
            captions: false,
            equation_numbers: false,
            header_fill: true,
            repeat_header: true,
            banded: true,
            cell_x_pt: 6,
            cell_y_pt: 3,
        }
    }
}

impl WordLayout {
    pub fn normalized(mut self) -> Self {
        self.font_half_points = self.font_half_points.clamp(16, 40);
        self.line_percent = self.line_percent.clamp(100, 220);
        self.paragraph_before_pt = self.paragraph_before_pt.min(36);
        self.paragraph_after_pt = self.paragraph_after_pt.min(36);
        self.cell_x_pt = self.cell_x_pt.clamp(1, 18);
        self.cell_y_pt = self.cell_y_pt.min(12);
        self.toc_depth = self.toc_depth.clamp(1, 3);
        self.font = self
            .font
            .filter(|s| !s.trim().is_empty() && s.len() <= 256 && !s.contains(char::is_control));
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocxExportOptions {
    pub page_size: DocxPageSize,
    pub toc: bool,
    pub image_policy: DocxImagePolicy,
    pub layout: WordLayout,
}

impl DocxExportOptions {
    pub fn apply_preset(&mut self, preset: WordPreset) {
        let old = std::mem::take(&mut self.layout);
        let mut layout = WordLayout {
            preset,
            cover_template: old.cover_template,
            cover_title: old.cover_title,
            cover_subtitle: old.cover_subtitle,
            cover_details: old.cover_details,
            ..WordLayout::default()
        };
        self.toc = preset == WordPreset::Report;
        match preset {
            WordPreset::Standard => {}
            WordPreset::Report => {
                layout.font_half_points = 24;
                layout.line_percent = 150;
                layout.indent = true;
                layout.cover = true;
                layout.cover_quote = true;
                layout.page_numbers = true;
                layout.running_title = true;
                layout.cell_y_pt = 4;
            }
            WordPreset::Compact => {
                layout.font_half_points = 20;
                layout.line_percent = 105;
                layout.paragraph_after_pt = 3;
                layout.landscape = false;
                layout.cell_x_pt = 4;
                layout.cell_y_pt = 2;
            }
        }
        self.layout = layout;
    }
}

/// Which implementation produced an export artifact — the absorbed Typune
/// engine (pandoc subprocess) or Markion's built-in writers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportBackend {
    PandocEngine,
    BuiltIn,
}

/// Why the pandoc engine failed before the built-in writer produced the file.
/// Disclosed on the status bar so a fallback export names the cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineFailureCategory {
    /// The pandoc binary could not be found/launched.
    BinaryMissing,
    /// Pandoc (or the engine parser) ran but the conversion failed.
    ConversionError,
}

/// Outcome of a completed export: which backend produced the file and, when a
/// pandoc-eligible format fell back to the built-in writer, why the engine
/// failed. `engine_failure` is `None` when the engine ran or was not
/// applicable to the format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportOutcome {
    pub backend: ExportBackend,
    pub engine_failure: Option<EngineFailureCategory>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoSavePreferences {
    pub enabled: bool,
    /// When true (default), inactivity also writes named documents back to
    /// their file path after the recovery snapshot. When false, only the
    /// recovery snapshot is written and the tab stays dirty.
    pub silent_save: bool,
    /// Inactivity interval before an auto-save fires, in seconds.
    pub delay_secs: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JsTsFormatterBackend {
    #[default]
    Auto,
    Biome,
    Prettier,
}

impl JsTsFormatterBackend {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Biome => "biome",
            Self::Prettier => "prettier",
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "biome" => Self::Biome,
            "prettier" => Self::Prettier,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeBlockFormatPreferences {
    /// Auto-format fenced code blocks after pasting code when a recognized
    /// language has an available formatter. Disabled by default.
    pub format_on_paste: bool,
    /// Preferred formatter backend for JavaScript and TypeScript fences.
    pub js_ts_backend: JsTsFormatterBackend,
    /// Optional explicit Biome executable path (`None` auto-detects `biome`).
    pub biome_path: Option<String>,
    /// Optional explicit Prettier executable path (`None` auto-detects `prettier`).
    pub prettier_path: Option<String>,
    /// Optional explicit `google-java-format` binary or `.jar` path.
    pub google_java_format_path: Option<String>,
    /// Optional explicit `java` runtime executable used when launching a `.jar`.
    pub java_path: Option<String>,
    /// Optional explicit `rustfmt` executable path (`None` auto-detects `rustfmt`).
    pub rustfmt_path: Option<String>,
    /// Optional explicit `ruff` executable path (`None` auto-detects `ruff`).
    pub ruff_path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitPreferences {
    /// Explicit Git executable. `None` resolves `git` through the process PATH.
    pub executable: Option<String>,
    /// Default for newly connected repositories. Network checks remain opt-in.
    pub background_check: bool,
}

/// Minimum inactivity interval accepted for `[auto_save] delay_secs`.
pub const MIN_AUTO_SAVE_DELAY_SECS: u64 = 1;
/// Maximum inactivity interval offered by the Preferences stepper (seconds).
pub const MAX_AUTO_SAVE_DELAY_SECS: u64 = 300;

/// Clamp a raw delay to the supported `[MIN_AUTO_SAVE_DELAY_SECS, MAX_AUTO_SAVE_DELAY_SECS]` range.
pub fn normalize_auto_save_delay_secs(value: i64) -> u64 {
    value.clamp(
        MIN_AUTO_SAVE_DELAY_SECS as i64,
        MAX_AUTO_SAVE_DELAY_SECS as i64,
    ) as u64
}

impl Default for AutoSavePreferences {
    fn default() -> Self {
        Self {
            enabled: true,
            silent_save: true,
            delay_secs: 5,
        }
    }
}

/// Per-slot font-family contributions a theme may carry. `None` means the
/// theme specifies no font for that slot, so the slot falls through to the
/// user preference or the built-in default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThemeFonts {
    pub editor: Option<String>,
    pub rendered: Option<String>,
    pub code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeDefinition {
    pub name: String,
    pub is_dark: bool,
    pub colors: ThemeColors,
    pub fonts: ThemeFonts,
}

impl ThemeDefinition {
    /// Constructor for color-only themes (no font contributions) so the
    /// built-in catalog and sample-theme writer stay terse.
    pub fn palette(name: &str, is_dark: bool, colors: ThemeColors) -> Self {
        Self {
            name: name.to_string(),
            is_dark,
            colors,
            fonts: ThemeFonts::default(),
        }
    }
}

/// Font family applied when neither a preference nor a theme names one for
/// the source or rendered slots. gpui resolves this magic name to the
/// platform system UI font (Segoe UI on Windows, SF Pro on macOS).
pub const SYSTEM_UI_FONT_FAMILY: &str = ".SystemUIFont";

/// Built-in default family for the code slot (fenced blocks, source islands,
/// reference-definition views).
pub const DEFAULT_CODE_FONT_FAMILY: &str = "JetBrains Mono";

/// Resolves one font slot: an explicit preference over the active theme's
/// contribution over the built-in default. Empty or whitespace-only values
/// count as unset at every level.
pub fn resolve_font_family(preference: Option<&str>, theme: Option<&str>, default: &str) -> String {
    normalize_font_family(preference)
        .or_else(|| normalize_font_family(theme))
        .unwrap_or_else(|| default.to_string())
}

/// Trims a candidate family name; empty results are treated as absent.
pub fn normalize_font_family(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    pub app_bg: u32,
    pub panel_bg: u32,
    pub surface_bg: u32,
    pub text: u32,
    pub muted: u32,
    pub border: u32,
    pub active_bg: u32,
    pub active_text: u32,
}

impl ThemeColors {
    /// Convenience constructor so the built-in theme table reads as labelled
    /// hex values instead of positional struct fields.
    #[allow(clippy::too_many_arguments)]
    const fn new(
        app_bg: u32,
        panel_bg: u32,
        surface_bg: u32,
        text: u32,
        muted: u32,
        border: u32,
        active_bg: u32,
        active_text: u32,
    ) -> Self {
        Self {
            app_bg,
            panel_bg,
            surface_bg,
            text,
            muted,
            border,
            active_bg,
            active_text,
        }
    }
}

/// All built-in themes, each expressed as a [`ThemeDefinition`] so the
/// Preferences panel can present them alongside user-loaded `.theme` files in
/// a single list. Names are stable identity keys (saved to the preferences
/// file), so renames here would orphan existing saved selections.
///
/// The first six (Paper/Ink/Solar/Forest/Rose/Graphite) predate this table —
/// they are the original `AppTheme` variants and must stay first and in this
/// order so the legacy `cycle_theme` / `app_theme_cycles_through_six_builtin_
/// themes` test keeps passing.
pub fn builtin_theme_definitions() -> Vec<ThemeDefinition> {
    vec![
        // --- Original six built-ins (do not reorder/renumber) ---
        ThemeDefinition::palette(
            "Paper",
            false,
            ThemeColors::new(
                0xf8fafc, 0xffffff, 0xffffff, 0x0f172a, 0x64748b, 0xdbe4ee, 0xe0ecff, 0x1d4ed8,
            ),
        ),
        ThemeDefinition::palette(
            "Ink",
            true,
            ThemeColors::new(
                0x111827, 0x172033, 0x0f172a, 0xe5e7eb, 0x9ca3af, 0x334155, 0x1e3a8a, 0xbfdbfe,
            ),
        ),
        ThemeDefinition::palette(
            "Solar",
            false,
            ThemeColors::new(
                0xfffbeb, 0xffffff, 0xfffdf5, 0x1f2937, 0x78716c, 0xf3d9a4, 0xfef3c7, 0x92400e,
            ),
        ),
        ThemeDefinition::palette(
            "Forest",
            false,
            ThemeColors::new(
                0xf0fdf4, 0xffffff, 0xfafffb, 0x10231a, 0x4b6356, 0xb7ddc2, 0xd1fae5, 0x047857,
            ),
        ),
        ThemeDefinition::palette(
            "Rose",
            false,
            ThemeColors::new(
                0xfff1f2, 0xffffff, 0xfffbfb, 0x2d1720, 0x7f5d65, 0xf5c2cc, 0xffdce5, 0xbe123c,
            ),
        ),
        ThemeDefinition::palette(
            "Graphite",
            false,
            ThemeColors::new(
                0xf4f4f5, 0xffffff, 0xfafafa, 0x18181b, 0x71717a, 0xd4d4d8, 0xe4e4e7, 0x3f3f46,
            ),
        ),
        // --- Popular editor themes ---
        ThemeDefinition::palette(
            "GitHub Light",
            false,
            ThemeColors::new(
                0xffffff, 0xffffff, 0xf6f8fa, 0x24292f, 0x57606a, 0xd0d7de, 0xddf4ff, 0x0969da,
            ),
        ),
        ThemeDefinition::palette(
            "GitHub Dark",
            true,
            ThemeColors::new(
                0x0d1117, 0x161b22, 0x21262d, 0xc9d1d9, 0x8b949e, 0x30363d, 0x17365d, 0x58a6ff,
            ),
        ),
        ThemeDefinition::palette(
            "Solarized Light",
            false,
            ThemeColors::new(
                0xfdf6e3, 0xeee8d5, 0xfdf6e3, 0x073642, 0x93a1a1, 0xeee8d5, 0xeee8d5, 0x268bd2,
            ),
        ),
        ThemeDefinition::palette(
            "Solarized Dark",
            true,
            ThemeColors::new(
                0x002b36, 0x073642, 0x073642, 0x93a1a1, 0x586e75, 0x073642, 0x073642, 0x268bd2,
            ),
        ),
        ThemeDefinition::palette(
            "One Light",
            false,
            ThemeColors::new(
                0xfafafa, 0xffffff, 0xf3f3f3, 0x383a42, 0x696c77, 0xe5e5e6, 0xe6f0ff, 0x4078f2,
            ),
        ),
        ThemeDefinition::palette(
            "One Dark",
            true,
            ThemeColors::new(
                0x282c34, 0x21252b, 0x2c313c, 0xabb2bf, 0x5c6370, 0x3b4048, 0x323842, 0x61afef,
            ),
        ),
        ThemeDefinition::palette(
            "Tokyo Night",
            true,
            ThemeColors::new(
                0x1a1b26, 0x16161e, 0x1f2335, 0xc0caf5, 0x565f89, 0x2a2e44, 0x283457, 0x7aa2f7,
            ),
        ),
        ThemeDefinition::palette(
            "Tokyo Night Light",
            false,
            ThemeColors::new(
                0xd5d6db, 0xe1e2e7, 0xcbccd1, 0x343b58, 0x6172b0, 0x9699a3, 0xe1e2e7, 0x34548a,
            ),
        ),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathExpression {
    pub latex: String,
    pub display: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedMath {
    pub latex: String,
    pub display: bool,
    pub text: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchError {
    pub(crate) message: String,
}

impl SearchError {
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SearchError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Edit,
    VisualEdit,
    Split,
    Read,
}

/// Which panel the unified sidebar is currently showing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SidebarTab {
    #[default]
    Files,
    Outline,
}

/// Preferred side for the document outline, independent of sidebar visibility.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OutlinePosition {
    #[default]
    Left,
    Right,
}

impl OutlinePosition {
    pub fn config_value(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub fn from_config(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("right") {
            Self::Right
        } else {
            Self::Left
        }
    }
}

impl ViewMode {
    pub fn default_mode() -> Self {
        Self::VisualEdit
    }

    pub fn next(self) -> Self {
        match self {
            Self::Edit => Self::VisualEdit,
            Self::VisualEdit => Self::Split,
            Self::Split => Self::Read,
            Self::Read => Self::Edit,
        }
    }
}

impl Default for ViewMode {
    fn default() -> Self {
        Self::default_mode()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentStats {
    pub bytes: usize,
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
    pub headings: usize,
}

/// The cheap subset of [`DocumentStats`]: byte/char/word/line counters with no
/// heading count. Computing headings needs a Markdown parse (the dominant
/// per-keystroke cost), so per-frame readers such as the status bar use this
/// instead of `stats()`. Version-cached on the document like the other
/// derived values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentBasicStats {
    pub bytes: usize,
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightKind {
    Plain,
    Command,
    Keyword,
    String,
    Number,
    Comment,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightedSpan {
    pub text: String,
    pub kind: HighlightKind,
}

/// Inline formatting flags carried by a [`InlineSpan`]. Multiple flags can be
/// active at once (e.g. bold italic inside a highlight).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub highlight: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub underline: bool,
    pub color: Option<u32>,
}

impl InlineStyle {
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}

/// Bytes hashed while deriving complete data-URI identities. Tests reset this
/// around a derivation and assert that later repaint/claim work does not add
/// to it.
pub static DATA_URI_IDENTITY_HASH_BYTES: AtomicU64 = AtomicU64::new(0);
/// Bytes copied while retaining a pending data-URI payload for decode.
pub static DATA_URI_PAYLOAD_CLONE_BYTES: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static DATA_URI_IDENTITY_INTERN: RefCell<Option<HashMap<(*const u8, usize), ImageSourceIdentity>>> =
        const { RefCell::new(None) };
}

/// Run `f` with a derivation-local interner so identical data-URI `&str`
/// values in one document version are hashed only once.
pub fn with_image_identity_interner<T>(f: impl FnOnce() -> T) -> T {
    DATA_URI_IDENTITY_INTERN.with(|slot| {
        let previous = slot.replace(Some(HashMap::new()));
        let result = f();
        slot.replace(previous);
        result
    })
}

pub fn reset_data_uri_work_counters() {
    DATA_URI_IDENTITY_HASH_BYTES.store(0, Ordering::Relaxed);
    DATA_URI_PAYLOAD_CLONE_BYTES.store(0, Ordering::Relaxed);
}

pub fn record_data_uri_payload_clone(bytes: usize) {
    DATA_URI_PAYLOAD_CLONE_BYTES.fetch_add(bytes as u64, Ordering::Relaxed);
}

/// Render-cache identity for an image source. Local and remote locators are
/// resolved at claim time (cheap). Data URIs carry a complete SHA-256 digest
/// computed during per-document-version derivation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImageSourceIdentity {
    /// Non-data locator; `PreviewImageKey` resolves it with `document_dir`.
    FromUrl,
    Data {
        byte_len: usize,
        sha256: [u8; 32],
    },
}

impl Default for ImageSourceIdentity {
    fn default() -> Self {
        Self::FromUrl
    }
}

impl ImageSourceIdentity {
    /// Identity for one authored URL. Data URIs hash the complete URI; other
    /// schemes defer locator normalization to claim/paint time.
    pub fn for_url(url: &str) -> Self {
        if !url.starts_with("data:") {
            return Self::FromUrl;
        }
        DATA_URI_IDENTITY_INTERN.with(|slot| {
            if let Some(map) = slot.borrow_mut().as_mut() {
                let key = (url.as_ptr(), url.len());
                if let Some(existing) = map.get(&key) {
                    return existing.clone();
                }
                let identity = Self::from_data_uri(url);
                map.insert(key, identity.clone());
                identity
            } else {
                Self::from_data_uri(url)
            }
        })
    }

    pub fn from_data_uri(url: &str) -> Self {
        DATA_URI_IDENTITY_HASH_BYTES.fetch_add(url.len() as u64, Ordering::Relaxed);
        let digest = Sha256::digest(url.as_bytes());
        let mut sha256 = [0u8; 32];
        sha256.copy_from_slice(&digest);
        Self::Data {
            byte_len: url.len(),
            sha256,
        }
    }

    pub fn data_sha256(&self) -> Option<[u8; 32]> {
        match self {
            Self::Data { sha256, .. } => Some(*sha256),
            Self::FromUrl => None,
        }
    }

    pub fn is_data_uri(&self) -> bool {
        matches!(self, Self::Data { .. })
    }
}

/// One HTML `<img>` extracted during per-version derivation so paint/claim
/// paths can reuse a constant-size identity without rescanning the payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlImageDescriptor {
    pub url: Arc<str>,
    pub identity: ImageSourceIdentity,
}

impl HtmlImageDescriptor {
    pub fn from_url(url: &str) -> Self {
        Self {
            identity: ImageSourceIdentity::for_url(url),
            url: Arc::from(url),
        }
    }
}

/// A Markdown `![alt](url)` (or equivalent) kept inside a prose construct
/// instead of being extracted as a block-level [`PreviewBlock::Image`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineImage {
    pub alt: String,
    pub url: String,
    pub title: Option<String>,
    pub presentation: Option<ImagePresentation>,
    pub source_range: Range<usize>,
    pub identity: ImageSourceIdentity,
}

/// A run of preview text sharing one inline style (and optional link target).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InlineSpan {
    /// An authored line break that must survive whitespace normalization.
    pub hard_break: bool,
    pub text: String,
    pub style: InlineStyle,
    pub link: Option<String>,
    pub math: Option<MathSource>,
    pub image: Option<InlineImage>,
    /// Footnote reference label (`[^label]`). Distinct from superscript.
    pub footnote: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathLayoutStyle {
    Text,
    Display,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathDelimiter {
    InlineDollar,
    DisplayDollar,
    Fenced,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathSource {
    pub latex: String,
    pub authored: String,
    pub style: MathLayoutStyle,
    pub delimiter: MathDelimiter,
    pub source_range: Range<usize>,
}

/// Block-level preview text with resolved inline styling. `text` is always the
/// concatenation of `spans`, so consumers that only need plain text (LaTeX,
/// DOCX, tests) can keep using `text`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RichText {
    content: Arc<RichTextContent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RichTextContent {
    pub text: String,
    pub spans: Vec<InlineSpan>,
}

impl std::ops::Deref for RichText {
    type Target = RichTextContent;
    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl std::ops::DerefMut for RichText {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.content)
    }
}

/// Source-backed block rendered by Visual Edit. Unlike [`PreviewBlock`], this
/// representation keeps the byte ranges needed to send edits back to the
/// canonical Markdown text.
#[derive(Debug)]
pub struct VisualBlock {
    /// Ephemeral identity used to retain row-local UI state across source
    /// versions when this block is proven to be unchanged.
    pub id: VisualBlockId,
    content: Arc<VisualBlockContent>,
    // A reused suffix shares the original payload and accumulates a single
    // displacement. Never retain a chain of previous document versions.
    displacement: isize,
    relocated: std::sync::OnceLock<Arc<VisualBlockContent>>,
    has_images: std::sync::OnceLock<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlockContent {
    pub kind: VisualBlockKind,
    pub source_range: Range<usize>,
    pub editable_runs: Vec<VisualInlineRun>,
    /// Byte-exact inline constructs that may be temporarily emitted as source
    /// while the rest of the block remains rendered.
    pub reveal_groups: Vec<VisualRevealGroup>,
    pub marker_ranges: Vec<Range<usize>>,
    /// Exact structural prefix for supported line-oriented blocks.
    pub block_prefix: Option<VisualBlockPrefix>,
    /// Rendered-geometry provenance for rows whose height depends on source
    /// content that can change while the block identity stays stable. A
    /// whitespace row carries its covered newline count; every other kind is
    /// `None` because identity already proves its geometry unchanged. The
    /// virtualized list compares this alongside `id` so a height-mutable row
    /// is re-measured instead of reusing a stale cached height.
    pub height_signature: Option<u32>,
    /// Quote decoration and exact source markers inherited from an enclosing
    /// blockquote. The visual row remains a paragraph/list leaf.
    pub quote_context: Option<VisualQuoteContext>,
    /// Number of list containers enclosing the preview block this row
    /// projects; rows for nested code/math/table/HTML blocks indent to their
    /// owning item's content column. Synthesized structural rows keep 0.
    pub list_depth: usize,
    /// End of the complete CommonMark item, independent of the visible row.
    pub list_subtree_end: Option<usize>,
    pub source_island: Option<VisualSourceIslandKind>,
    /// Exact editable fields for a dedicated complex-block editor. Absent
    /// when the authored syntax cannot be mapped losslessly.
    pub editor: Option<VisualBlockEditor>,
}

impl VisualBlock {
    pub(crate) fn new(id: VisualBlockId, content: VisualBlockContent) -> Self {
        Self {
            id,
            content: Arc::new(content),
            displacement: 0,
            relocated: Default::default(),
            has_images: Default::default(),
        }
    }

    /// Only for intact regions whose entire source moved together.
    pub(crate) fn relocated_by(&self, delta: isize) -> Self {
        let displacement = self
            .displacement
            .checked_add(delta)
            .expect("region displacement");
        Self {
            id: self.id,
            content: self.content.clone(),
            displacement,
            relocated: Default::default(),
            has_images: self.has_images.clone(),
        }
    }

    /// Range-only lookups must not allocate a shifted copy of inline runs.
    pub fn source_span(&self) -> Range<usize> {
        let range = &self.content.source_range;
        range
            .start
            .checked_add_signed(self.displacement)
            .expect("region start")
            ..range
                .end
                .checked_add_signed(self.displacement)
                .expect("region end")
    }

    /// Candidate for caret-sensitive lookups including fields at row ends.
    pub fn touches_offset(&self, offset: usize) -> bool {
        let span = self.source_span();
        span.start <= offset && offset <= span.end
    }

    pub fn row_height_signature(&self) -> Option<u32> {
        self.content.height_signature
    }

    pub fn is_math_block(&self) -> bool {
        matches!(self.content.kind, VisualBlockKind::MathBlock { .. })
    }

    /// Image identities and URLs are independent of source offsets.
    pub fn may_contain_images(&self) -> bool {
        *self.has_images.get_or_init(|| match &self.content.kind {
            VisualBlockKind::Image { .. } => true,
            VisualBlockKind::Table { rows, .. } => rows
                .iter()
                .flatten()
                .any(|cell| cell.spans.iter().any(|span| span.image.is_some())),
            VisualBlockKind::Html { images, .. } => !images.is_empty(),
            _ => self
                .content
                .editable_runs
                .iter()
                .any(|run| run.html_image.is_some()),
        })
    }

    fn absolute_content(&self) -> &Arc<VisualBlockContent> {
        if self.displacement == 0 {
            return &self.content;
        }
        self.relocated.get_or_init(|| {
            let mut content = (*self.content).clone();
            crate::source_mapped::shift_visual_content(&mut content, self.displacement)
                .expect("intact region relocation");
            Arc::new(content)
        })
    }

    pub(crate) fn content_mut(&mut self) -> &mut VisualBlockContent {
        self.has_images.take();
        if self.displacement != 0 {
            self.content = self.absolute_content().clone();
            self.relocated.take();
            self.displacement = 0;
        }
        Arc::make_mut(&mut self.content)
    }

    pub(crate) fn retained_contents(&self) -> impl Iterator<Item = &Arc<VisualBlockContent>> {
        std::iter::once(&self.content).chain(self.relocated.get())
    }
}

impl Clone for VisualBlock {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            content: self.content.clone(),
            displacement: self.displacement,
            relocated: self.relocated.clone(),
            has_images: self.has_images.clone(),
        }
    }
}

impl PartialEq for VisualBlock {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.absolute_content() == other.absolute_content()
    }
}

impl Eq for VisualBlock {}

impl std::ops::Deref for VisualBlock {
    type Target = VisualBlockContent;
    fn deref(&self) -> &Self::Target {
        self.absolute_content()
    }
}
impl std::ops::DerefMut for VisualBlock {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.content_mut()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisualBlockKind {
    Heading {
        level: u8,
    },
    Paragraph,
    ListItem {
        level: usize,
        ordered: bool,
        index: Option<u64>,
        checked: Option<bool>,
    },
    BlockQuote,
    /// Leading `[!NOTE]`-style marker line of a GFM alert quote. Owns exactly
    /// the marker-line bytes with no editable runs: the marker text stays
    /// hidden until focus reveals it through the quote marker mechanism.
    CalloutTitle {
        kind: AlertKind,
        /// Custom title authored after the marker (`> [!NOTE] Title`).
        title: Option<String>,
    },
    CodeBlock {
        language: Option<String>,
        /// Parsed fence body shared with the diagram cache in Read and Split Preview.
        diagram_source: Option<String>,
    },
    MathBlock {
        latex: String,
        authored: String,
        delimiter: MathDelimiter,
    },
    Image {
        alt: String,
        url: String,
        title: Option<String>,
        presentation: Option<ImagePresentation>,
        identity: ImageSourceIdentity,
        /// A direct destination, eligible for the inline resize controls.
        inline: bool,
    },
    /// Raw HTML block rendered read-only through the shared HTML-parts pipeline
    /// (so `<table>` blocks, text, and images appear). No editable runs and no
    /// source-island — Visual Edit shows the rendered view, not a raw-source box.
    Html {
        html: String,
        /// Image sources extracted once per document version so claim/paint
        /// reuse constant-size identities instead of rescanning data URIs.
        images: Vec<HtmlImageDescriptor>,
    },
    /// Leading YAML `---` / `...` document header with a collapsible source
    /// payload. Parsed `title` is presentation-only for the collapsed chrome.
    FrontMatter {
        title: Option<String>,
    },
    Rule,
    Table {
        rows: Vec<Vec<RichText>>,
        alignments: Vec<TableAlignment>,
    },
    /// Footnote definition (`[^label]: …`) covering marker and body.
    FootnoteDefinition {
        label: String,
    },
    /// Term line of a definition list.
    DefinitionTerm,
    /// One `: definition` of a definition list; the `:` marker is the row's
    /// block prefix.
    DefinitionDetail,
    /// Typora-style `[TOC]` paragraph rendered as a live outline.
    TableOfContents,
    /// Standalone link reference definition line(s) (`[label]: url`).
    ReferenceDefinition,
    /// Whitespace-only source not owned by a parsed preview block. Visual Edit
    /// keeps it as a compact row so blank lines and trailing whitespace remain
    /// valid caret positions without showing raw source until focused.
    Whitespace,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualInlineRun {
    pub visible_text: SharedText,
    /// Source extent emitted by the Markdown parser for this run.
    pub source_range: Range<usize>,
    /// Exact editable content within `source_range` when it can be identified.
    pub content_range: Range<usize>,
    pub style: InlineStyle,
    pub link_target_range: Option<Range<usize>>,
    /// Resolved navigation destination for an adjacent Visual Edit icon.
    /// Presentation-only: never mutates canonical source.
    pub navigation: Option<VisualNavigationTarget>,
    pub math: Option<MathSource>,
    /// Raw-HTML `<img>` tag presented as an inline image atom. The authored
    /// tag source stays the canonical editable range; this payload is
    /// presentation-only derived data.
    pub html_image: Option<VisualHtmlImage>,
    /// True when the parser's visible text does not map byte-for-byte to source.
    pub conservative_fallback: bool,
}

/// Immutable text shared by source-relocated visual snapshots.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SharedText(Arc<String>);

impl From<String> for SharedText {
    fn from(text: String) -> Self {
        Self(Arc::new(text))
    }
}
impl From<&str> for SharedText {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}
impl std::ops::Deref for SharedText {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}
impl std::fmt::Display for SharedText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl PartialEq<&str> for SharedText {
    fn eq(&self, text: &&str) -> bool {
        self.as_str() == *text
    }
}
impl SharedText {
    pub(crate) fn shared_owners(&self) -> usize {
        Arc::strong_count(&self.0)
    }
}

/// A CSS length authored on an HTML `<img>` `width` or `height` attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlImgLength {
    Px(u32),
    Percent(u16),
}

/// Attributes of one raw-HTML `<img>` tag recognized inside prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualHtmlImage {
    pub alt: String,
    pub url: String,
    pub title: Option<String>,
    pub width: Option<HtmlImgLength>,
    pub height: Option<HtmlImgLength>,
    pub identity: ImageSourceIdentity,
}

/// Destination opened or jumped to from a Visual Edit navigation icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisualNavigationTarget {
    Url(String),
    Footnote { label: String },
    Heading { anchor: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualRevealKind {
    Strong,
    Emphasis,
    Strikethrough,
    InlineCode,
    Link,
    Highlight,
    Superscript,
    Subscript,
    Math,
    /// One complete raw-HTML `<img …>` tag rendered as an inline image atom.
    HtmlImage,
    /// One backslash-escaped ASCII punctuation character (`\*`, `\\`): the
    /// escaped character renders literally while the backslash stays hidden.
    Escape,
    /// One decoded HTML entity reference (`&amp;`, `&#39;`, `&#x2014;`): the
    /// decoded character renders while the complete authored `&…;` token
    /// stays hidden until the caret enters it.
    Entity,
    /// One `:shortcode:` emoji token: the glyph renders while the complete
    /// authored `:name:` stays hidden until the caret enters it.
    Emoji,
    /// One supported inline-HTML element (style pair or `<br>`): the tags stay
    /// hidden markers while the content renders with the mapped style.
    InlineHtml,
}

/// Opaque, non-persisted identity of a source-backed Visual Edit block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VisualBlockId(pub(crate) u64);

impl VisualBlockId {
    pub(crate) fn fresh() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// Stable widget key for this process-local derived block identity.
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisualBlockEditor {
    Code {
        opening_fence: Range<usize>,
        payload: VisualEditorField,
        info_range: Option<Range<usize>>,
        /// First info-string token — the language identifier. Empty range at
        /// `opening_fence.end` when the fence carries no info string; the
        /// caret-owned header language field edits exactly this range.
        info: VisualEditorField,
        closing_fence: Range<usize>,
    },
    Math {
        opening_delimiter: Range<usize>,
        payload: VisualEditorField,
        closing_delimiter: Range<usize>,
    },
    Table {
        cells: Vec<VisualTableCell>,
    },
    Html {
        payload: VisualEditorField,
    },
    FrontMatter {
        payload: VisualEditorField,
    },
    /// One complete proven inline-image span, presented by Visual Edit as an
    /// image with an on-demand whole-span source payload. Unlike the removed
    /// structured field editor, this payload covers the complete authored
    /// `![alt](destination "title")` bytes as a single field.
    Image {
        payload: VisualEditorField,
        /// Complete SHA-256 of a data-URI destination, computed once per
        /// derivation. The render path matches it against the failed-decode
        /// set to decide forced expansion without re-deriving a
        /// multi-megabyte cache key every frame.
        data_uri_fingerprint: Option<[u8; 32]>,
    },
}

impl VisualBlockEditor {
    pub fn fields(&self) -> Vec<&VisualEditorField> {
        match self {
            Self::Code { payload, info, .. } => vec![payload, info],
            Self::Math { payload, .. } => vec![payload],
            Self::Table { cells } => cells.iter().map(|cell| &cell.field).collect(),
            Self::Html { payload }
            | Self::FrontMatter { payload }
            | Self::Image { payload, .. } => vec![payload],
        }
    }

    pub fn field_containing(&self, range: &Range<usize>) -> Option<&VisualEditorField> {
        self.fields().into_iter().find(|field| {
            range.start >= field.source_range.start && range.end <= field.source_range.end
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VisualEditorFieldKind {
    CodePayload,
    /// Body of an indented code block. The field's source keeps each body
    /// line's four-column indentation; Visual Edit hides it and re-adds it
    /// on Enter and paste.
    IndentedCodePayload,
    /// Body of a fenced code block nested inside a blockquote. Each line in
    /// the canonical source retains its leading `> ` quote markers; Visual Edit
    /// hides them during highlighting/projection and re-adds them on Enter and
    /// paste.
    QuotedCodePayload {
        depth: usize,
    },
    MathPayload,
    HtmlSource,
    /// Complete authored YAML front-matter span, including `---` delimiters.
    FrontMatterSource,
    ImageAlt,
    ImageDestination,
    ImageTitle,
    /// Complete authored Markdown image span behind the image source toggle.
    ImageSource,
    /// First fenced info-string token (the language identifier).
    CodeInfo,
    TableCell {
        row: usize,
        column: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualEditorField {
    pub kind: VisualEditorFieldKind,
    pub source_range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualTableCell {
    pub row: usize,
    pub column: usize,
    pub field: VisualEditorField,
    /// Parsed HTML breaks, excluding escaped text and inline code. Cached
    /// with the document's visual derivation for source-backed cell layout.
    pub hard_breaks: Vec<Range<usize>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlockEdit {
    pub document_version: u64,
    pub block_id: VisualBlockId,
    /// The exact current-version field that originated this edit. This is
    /// revalidated immediately before mutation, including for table edits
    /// whose canonical replacement range is the complete table block.
    pub field: VisualEditorField,
    pub range: Range<usize>,
    pub replacement: String,
    /// Exact inserted/composing bytes after applying `replacement`.
    pub inserted_range_after: Range<usize>,
    pub selection_after: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualRevealGroup {
    pub kind: VisualRevealKind,
    /// Complete source syntax, including opening/closing markers and, for a
    /// link, its destination and optional title.
    pub source_range: Range<usize>,
    /// Exact rendered-content ranges contained by this syntax group.
    pub content_ranges: Vec<Range<usize>>,
    pub link_target_range: Option<Range<usize>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualProjectionSegment {
    pub display_range: Range<usize>,
    pub source_range: Range<usize>,
    /// Atomic segments collapse opaque runs (e.g. an elided data-URI payload)
    /// into one unit: the caret may rest on either boundary but never inside,
    /// and any edit intersecting the display range replaces the whole
    /// `source_range` in one canonical replacement.
    pub atomic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualProjectionSpan {
    pub display_range: Range<usize>,
    pub style: InlineStyle,
    pub link: bool,
    pub source: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualCaretAffinity {
    Upstream,
    Downstream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisualBoundaryCandidates {
    pub display_offset: usize,
    pub upstream_source: usize,
    pub downstream_source: usize,
}

impl VisualBoundaryCandidates {
    pub fn is_ambiguous(self) -> bool {
        self.upstream_source != self.downstream_source
    }

    pub fn resolve(self, affinity: VisualCaretAffinity) -> usize {
        match affinity {
            VisualCaretAffinity::Upstream => self.upstream_source,
            VisualCaretAffinity::Downstream => self.downstream_source,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualProjection {
    pub text: String,
    pub segments: Vec<VisualProjectionSegment>,
    pub spans: Vec<VisualProjectionSpan>,
    pub revealed_source_ranges: Vec<Range<usize>>,
    pub source_anchor: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualBlockPrefixKind {
    Heading {
        level: u8,
    },
    BlockQuote {
        depth: usize,
    },
    UnorderedList {
        level: usize,
    },
    OrderedList {
        level: usize,
        index: u64,
    },
    TaskList {
        level: usize,
        checked: bool,
    },
    /// The `:` marker (plus spacing) opening a definition-list definition.
    DefinitionMarker,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlockPrefix {
    pub kind: VisualBlockPrefixKind,
    /// Indentation only. Empty for a top-level block.
    pub indentation_range: Range<usize>,
    /// Indentation plus the complete structural marker and following spacing.
    pub source_range: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualQuoteGroupEdge {
    Only,
    First,
    Middle,
    Last,
}

/// Source-backed quote metadata attached to an ordinary visual leaf row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualQuoteContext {
    pub depth: usize,
    /// Every quote-marker prefix intersecting this row, one per physical line.
    pub marker_ranges: Vec<Range<usize>>,
    /// Semantic source emitted for the underlying paragraph or list item.
    pub leaf_source_range: Range<usize>,
    /// Source range of the containing quote, used to keep adjacent rows in one
    /// visual group without reparsing during rendering.
    pub group_source_range: Range<usize>,
    pub edge: VisualQuoteGroupEdge,
    /// GFM alert kind of the containing quote group, so every row of an
    /// alert (title and body) can carry its callout styling.
    pub alert: Option<AlertKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualStructuralEdit {
    pub range: Range<usize>,
    pub replacement: String,
    pub selection_after: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualSourceIslandKind {
    FrontMatter,
    Code,
    Math,
    Html,
    Image,
    Table,
    Unsupported,
}

impl RichText {
    pub fn new(text: String, spans: Vec<InlineSpan>) -> Self {
        Self {
            content: Arc::new(RichTextContent { text, spans }),
        }
    }

    pub(crate) fn shared_owners(&self) -> usize {
        Arc::strong_count(&self.content)
    }

    pub(crate) fn into_spans(self) -> Vec<InlineSpan> {
        Arc::try_unwrap(self.content)
            .unwrap_or_else(|content| (*content).clone())
            .spans
    }
    /// The same text with every span (or the whole unstyled text) bold, for
    /// exporters that render definition-list terms as bold paragraphs.
    pub fn emboldened(&self) -> RichText {
        let mut rich = self.clone();
        if rich.spans.is_empty() && !rich.text.is_empty() {
            let text = rich.text.clone();
            rich.spans.push(InlineSpan {
                text,
                ..InlineSpan::default()
            });
        }
        for span in &mut rich.spans {
            span.style.bold = true;
        }
        rich
    }

    pub fn plain(text: impl Into<String>) -> Self {
        let text = text.into();
        if text.is_empty() {
            return Self::default();
        }
        Self::new(
            text.clone(),
            vec![InlineSpan {
                hard_break: false,
                text: text.clone(),
                style: InlineStyle::default(),
                link: None,
                math: None,
                image: None,
                footnote: None,
            }],
        )
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

impl From<&str> for RichText {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}

impl From<String> for RichText {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

impl std::fmt::Display for RichText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// GFM alert kind reported by the parser when a blockquote opens with a
/// `[!NOTE]`-style marker line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    /// Canonical label shown when an alert has no custom title.
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Important => "Important",
            Self::Warning => "Warning",
            Self::Caution => "Caution",
        }
    }

    /// Lowercase kind name used in `markdown-alert-<kind>` HTML classes.
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Important => "important",
            Self::Warning => "warning",
            Self::Caution => "caution",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewBlock {
    Heading {
        level: u8,
        text: RichText,
        source_range: Range<usize>,
    },
    Paragraph {
        text: RichText,
        source_range: Range<usize>,
        /// Enclosing lists for prose following a nested block, zero otherwise.
        list_depth: usize,
    },
    ListItem {
        level: usize,
        ordered: bool,
        /// 1-based number shown for ordered list items, honoring the list's
        /// start attribute (e.g. `3.` continues as 4, 5, ...).
        index: Option<u64>,
        checked: Option<bool>,
        text: RichText,
        source_range: Range<usize>,
        subtree_end: usize,
    },
    BlockQuote {
        /// Ordered leaf blocks authored inside the quote. Paragraphs and list
        /// items remain distinct so every source byte has exactly one visual
        /// owner and consumers preserve the authored block order.
        children: Vec<PreviewBlock>,
        /// GFM alert kind when the quote opens with a `[!NOTE]`-style marker
        /// line; `None` for plain blockquotes. The marker line is block
        /// structure (no inline events own its bytes), so consumers must
        /// account for it separately from `children`.
        alert: Option<AlertKind>,
        /// Custom title of an alert whose marker line carries one
        /// (`> [!NOTE] Title`); the marker line is then not part of
        /// `children`.
        alert_title: Option<String>,
        source_range: Range<usize>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
        source_range: Range<usize>,
        /// Number of list containers enclosing this block when it nests
        /// inside a list item; 0 for a top-level block.
        list_depth: usize,
        /// `true` for a backtick/tilde fence, `false` for an indented code
        /// block (whose body lines carry the four-column indentation).
        fenced: bool,
    },
    MathBlock {
        latex: String,
        /// Byte-identical authored syntax, including delimiters or fence.
        authored: String,
        delimiter: MathDelimiter,
        error: Option<String>,
        source_range: Range<usize>,
        /// Number of list containers enclosing this block when it nests
        /// inside a list item; 0 for a top-level block.
        list_depth: usize,
    },
    Html {
        html: String,
        source_range: Range<usize>,
        images: Vec<HtmlImageDescriptor>,
        /// Number of list containers enclosing this block when it nests
        /// inside a list item; 0 for a top-level block.
        list_depth: usize,
    },
    Image {
        alt: String,
        url: String,
        title: Option<String>,
        presentation: Option<ImagePresentation>,
        source_range: Range<usize>,
        identity: ImageSourceIdentity,
    },
    Rule {
        source_range: Range<usize>,
    },
    Table {
        rows: Vec<Vec<RichText>>,
        /// Per-column alignment from the separator row, as parsed upstream.
        alignments: Vec<TableAlignment>,
        source_range: Range<usize>,
        /// Number of list containers enclosing this block when it nests
        /// inside a list item; 0 for a top-level block.
        list_depth: usize,
    },
    FootnoteDefinition {
        label: String,
        text: RichText,
        source_range: Range<usize>,
    },
    /// Term line of a definition list (`Term` followed by `: definition`).
    DefinitionTerm {
        text: RichText,
        source_range: Range<usize>,
    },
    /// One definition of a term. Inline content (directly or from the
    /// definition's paragraphs) is flattened into `text`; the range starts at
    /// the `:` marker and stops before any nested non-paragraph block.
    DefinitionDetail {
        text: RichText,
        source_range: Range<usize>,
    },
    /// Standalone `[TOC]` / `[toc]` paragraph. Source stays the token.
    TableOfContents {
        source_range: Range<usize>,
    },
}

impl PreviewBlock {
    /// Byte range of this block in the original document text.
    pub fn source_range(&self) -> &Range<usize> {
        match self {
            Self::Heading { source_range, .. }
            | Self::Paragraph { source_range, .. }
            | Self::ListItem { source_range, .. }
            | Self::BlockQuote { source_range, .. }
            | Self::CodeBlock { source_range, .. }
            | Self::MathBlock { source_range, .. }
            | Self::Html { source_range, .. }
            | Self::Image { source_range, .. }
            | Self::Rule { source_range }
            | Self::Table { source_range, .. }
            | Self::FootnoteDefinition { source_range, .. }
            | Self::DefinitionTerm { source_range, .. }
            | Self::DefinitionDetail { source_range, .. }
            | Self::TableOfContents { source_range } => source_range,
        }
    }

    /// Number of list containers enclosing this block. List markers use
    /// their own level, while continuation blocks use this shared inset.
    pub fn list_depth(&self) -> usize {
        match self {
            Self::Paragraph { list_depth, .. }
            | Self::CodeBlock { list_depth, .. }
            | Self::MathBlock { list_depth, .. }
            | Self::Html { list_depth, .. }
            | Self::Table { list_depth, .. } => *list_depth,
            _ => 0,
        }
    }

    /// Plain-text content of the block, including text nested inside child
    /// blocks (currently list items inside a blockquote).
    pub fn plain_text(&self) -> String {
        match self {
            Self::Heading { text, .. }
            | Self::Paragraph { text, .. }
            | Self::ListItem { text, .. }
            | Self::FootnoteDefinition { text, .. }
            | Self::DefinitionTerm { text, .. }
            | Self::DefinitionDetail { text, .. } => text.text.clone(),
            Self::BlockQuote { children, .. } => children
                .iter()
                .map(PreviewBlock::plain_text)
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
            Self::CodeBlock { code, .. } => code.clone(),
            Self::MathBlock { latex, .. } => latex.clone(),
            Self::Html { html, .. } => html.clone(),
            Self::Image { alt, .. } => alt.clone(),
            Self::Rule { .. } | Self::TableOfContents { .. } => String::new(),
            Self::Table { rows, .. } => rows
                .iter()
                .flat_map(|row| row.iter())
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// Column alignment declared by a Markdown table separator row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAlignment {
    Default,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownFormat {
    Bold,
    Italic,
    Underline,
    InlineCode,
    Strikethrough,
    InlineMath,
    Superscript,
    Subscript,
    ClearFormatting,
    Link,
    Image,
    Paragraph,
    Heading(u8),
    UnorderedList,
    OrderedList,
    TaskList,
    BlockQuote,
    CodeFence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableEdit {
    Format,
    AddRow,
    DeleteRow,
    MoveRowUp,
    MoveRowDown,
    AddColumn,
    DeleteColumn,
}

/// Index-addressed structural table edit. Row 0 is the GFM header row; row
/// insert/duplicate/delete/move only accept body rows so the header survives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableStructureEdit {
    /// Insert an empty body row so it ends up at index `at` (`1..=rows`).
    InsertRow {
        at: usize,
    },
    DuplicateRow(usize),
    ClearRow(usize),
    DeleteRow(usize),
    /// Remove body row `from` and reinsert it at body index `to`.
    MoveRow {
        from: usize,
        to: usize,
    },
    /// Insert an empty column so it ends up at index `at` (`0..=columns`).
    InsertColumn {
        at: usize,
    },
    DuplicateColumn(usize),
    ClearColumn(usize),
    DeleteColumn(usize),
    /// Remove column `from` and reinsert it at index `to`.
    MoveColumn {
        from: usize,
        to: usize,
    },
    AlignColumn {
        column: usize,
        alignment: TableAlignment,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableEditResult {
    pub table_range: Range<usize>,
    pub selected_range: Range<usize>,
    pub row: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct YamlFrontMatter {
    pub raw: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
    pub values: serde_yaml::Mapping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatterError {
    pub(crate) message: String,
}

impl FrontMatterError {
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for FrontMatterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FrontMatterError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryDocument {
    pub original_path: Option<PathBuf>,
    pub disk_identity: Option<crate::DiskIdentity>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutosaveOutcome {
    NoChanges,
    SavedFile(PathBuf),
    SavedRecovery(PathBuf),
}
