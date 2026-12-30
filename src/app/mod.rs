use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    env,
    ffi::OsString,
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, ClipboardEntry, ClipboardItem, Context, CursorStyle,
    DefiniteLength, DispatchPhase, Div, DragMoveEvent, Element, ElementId, ElementInputHandler,
    Empty, Entity, EntityInputHandler, ExternalPaths, FocusHandle, Focusable, Font, FontFallbacks,
    FontFeatures, FontStyle, FontWeight, GlobalElementId, HighlightStyle, Hitbox, HitboxBehavior,
    Hsla, ImageFormat, ImageSource, KeyBinding, KeyDownEvent, LayoutId, ListAlignment, ListState,
    Menu, MenuItem, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    PathPromptOptions, Pixels, Point, PromptButton, PromptLevel, RenderImage, Rgba, ScrollHandle,
    SharedString, Size, Stateful, StrikethroughStyle, Style, StyledText, Subscription, TextLayout,
    TextRun, TitlebarOptions, UTF16Selection, UnderlineStyle, Window, WindowAppearance,
    WindowBounds, WindowOptions, WrappedLine, actions, anchored, canvas, div, fill, font, img,
    list, point, px, rgb, rgba, size,
};
#[cfg(test)]
use markion::build_visual_projection;
use markion::i18n::{
    BlockGripMsg, ContextMenuMsg, DesktopMsg, GitMsg, ImageMsg, ImageRecoveryMsg, ImageStatusMsg,
    TableMsg, block_grip_t, context_menu_t, desktop_t, git_t, git_tf, image_recovery_t,
    image_status_tf, image_t, table_t,
};
use markion::{
    AlertKind, AppPreferences, AutoPairAction, AutoSavePreferences, BlockEdit, BlockEditError,
    BlockPlacement, BlockTarget, BlockTransform, CheckedMutation, CodeTheme,
    DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_EDITOR_SPLIT_RATIO,
    DEFAULT_HEADING_MENU_MAX_LEVEL, DEFAULT_SIDEBAR_WIDTH, DEFAULT_SYSTEM_DARK_THEME,
    DEFAULT_SYSTEM_LIGHT_THEME, DiskIdentity, DiskState, DocumentInstanceId, DocumentKind,
    DocxImagePolicy, DocxPageSize, EXTENDED_HEADING_MENU_MAX_LEVEL, EmojiQuery,
    ExportBackendPreference, ExportFormat, ExportPreferences, ExternalCheckOutcome, FileTree,
    FileTreeEntry, FileTreeEntryKind, GitPreferences, HighlightKind, HighlightedSpan, HtmlAlign,
    HtmlImageDescriptor, HtmlImgLength, HtmlListMarker, HtmlPreviewPart, HtmlTableGrid,
    ImageAlignment, ImageOccurrenceId, ImageOperationController, ImageOperationId,
    ImagePreferences, ImagePresentation, ImageSourceIdentity, InlineSpan, InlineStyle, Language,
    MAX_AUTO_SAVE_DELAY_SECS, MAX_CODE_FONT_SIZE, MAX_EDITOR_FONT_SIZE, MAX_PARAGRAPH_SPACING,
    MAX_RENDERED_FONT_SIZE, MIN_AUTO_SAVE_DELAY_SECS, MIN_CODE_FONT_SIZE, MIN_EDITOR_FONT_SIZE,
    MIN_PARAGRAPH_SPACING, MIN_RENDERED_FONT_SIZE, MarkdownDocument, MarkdownFormat,
    MathLayoutStyle, MathSource, Msg, MutationOrigin, MutationReceipt, OutlinePosition, P0Msg,
    P1Msg, PdfPageSize, PreviewBlock, RecoveryInventoryEntry, RecoverySourceState, RichText,
    SYSTEM_UI_FONT_FAMILY, SearchMatchRange, SearchOptions, SearchPattern, SessionLayout,
    SessionState, ShortcutCategory, ShortcutPlatform, SidebarTab, SlashCommand, SlashQuery,
    StartupBehavior, TableAlignment, TableEdit, TableStructureEdit, ThemeColors, ThemeDefinition,
    ThemeFonts, ViewMode, VisualBlock, VisualBlockEditor, VisualBlockId, VisualBlockKind,
    VisualCaretAffinity, VisualEditorField, VisualEditorFieldKind, VisualHtmlImage,
    VisualNavigationTarget, VisualProjection, VisualQuoteGroupEdge, VisualSourceIslandKind,
    WorkspaceSnapshot, adjacent_reorder_target, authored_table_column_percents, auto_pair_action,
    backend_status_msg, block_can_reorder_at, block_can_transform_at, build_image_application_plan,
    build_publishing_snapshot, build_visual_projection_with_marked_range, builtin_diagram_registry,
    builtin_theme_definitions, bundled_resource_path, check_path_state, clamp_image_width_percent,
    data_uri_payload_ranges, default_git_sync_policy_path, default_preferences_path,
    default_recovery_dir, default_session_path, default_themes_dir, delete_block,
    delete_recovery_file, diagram_backend_id, document_kind_for_path, duplicate_block,
    elided_payload_token, emoji_confirm_replacement, emoji_query_at, emoji_shortcodes_matching,
    equal_column_percents, highlight_code, highlight_source_document, html_preview_parts,
    html_preview_plain_text, html_table_column_weights, html_table_grid_line_end,
    html_table_row_has_visible_header, image_extension_supported, inline_image_at, inline_link_at,
    inspect_recovery_files, is_auto_pair_restricted_field, is_openable_text_path,
    layout_rect_is_visible, list_theme_definitions, load_app_preferences, load_recovery_file,
    load_session_state, markdown_reference, next_word_boundary, normalize_auto_save_delay_secs,
    normalize_code_font_size, normalize_editor_font_size, normalize_heading_menu_max_level,
    normalize_paragraph_spacing, normalize_rendered_font_size, normalize_system_theme_name,
    organize_candidates, p0_t, p0_tf, p1_t, p1_tf, pandoc_available, percents_from_flex_weights,
    previous_word_boundary, read_document_source, redistribute_adjacent_column_percents,
    reorder_block, resolve_font_family, resolve_html_img_display_size, save_app_preferences,
    save_session_state, save_text_snapshot, save_theme_definition, serialize_html_anchor,
    serialize_inline_image, serialize_inline_image_with_authored_label, serialize_inline_link,
    serialize_inline_link_with_authored_label, shortcut_catalog, sidebar_tab_label,
    simple_html_anchor_at, slash_command_edit, slash_query_at, snap_image_width_percent, t,
    table_column_flex_weights, table_column_flex_weights_with_authored,
    table_column_width_prefix_len, task_checkbox_toggle, tf, title_from_path, transform_block,
    url_auto_link_action, validate_block_target, workspace_relative_path,
};
use markion::{DEFAULT_LINE_SPACING, MAX_LINE_SPACING, MIN_LINE_SPACING, normalize_line_spacing};
#[cfg(test)]
use markion::{DEFAULT_RENDERED_FONT_SIZE, OrganizeCandidate};
use markion_git_sync::{
    BackgroundFetchScheduler, ConflictClaim, GitOperationRegistry, PolicyStore, ReadEpoch,
    WriteAdmission,
};
use unicode_segmentation::UnicodeSegmentation;

actions!(
    markion,
    [
        Backspace,
        Delete,
        Left,
        Right,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordLeft,
        DeleteWordRight,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        MoveBlocksUp,
        MoveBlocksDown,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        PageUp,
        PageDown,
        SelectPageUp,
        SelectPageDown,
        InsertNewline,
        SearchPreviousOrNewline,
        Indent,
        Outdent,
        Paste,
        PastePlainText,
        Cut,
        Copy,
        Undo,
        Redo,
        Bold,
        Italic,
        InlineCode,
        Underline,
        Strikethrough,
        InlineMath,
        Superscript,
        Subscript,
        ClearFormatting,
        InsertLink,
        InsertImage,
        InsertImageFile,
        InsertImageUrl,
        Paragraph,
        Heading1,
        Heading2,
        Heading3,
        Heading4,
        Heading5,
        Heading6,
        UnorderedList,
        OrderedList,
        TaskList,
        BlockQuote,
        CodeFence,
        FormatCodeBlock,
        FormatTable,
        TableAddRow,
        TableDeleteRow,
        TableMoveRowUp,
        TableMoveRowDown,
        TableAddColumn,
        TableDeleteColumn,
        ShowVisualBlockContextMenu,
        NewDocument,
        OpenDocument,
        OpenFolder,
        ImportDocx,
        CancelDocxImport,
        ImportDocument,
        ClearRecentFiles,
        SaveDocument,
        SaveDocumentAs,
        #[cfg(target_os = "macos")]
        SaveDocumentToPath,
        ShowGitSync,
        ShowFileVersionHistory,
        CommitLocally,
        CheckRemote,
        PullUpdates,
        PushCommits,
        SetupGitSync,
        SyncNow,
        ResolveGitConflict,
        ExportMarkdown,
        ExportHtml,
        ExportPlainHtml,
        ExportPdf,
        ExportLatex,
        ExportDocx,
        ExportPng,
        ExportJpeg,
        PublishWechat,
        OrganizeLocalImages,
        UploadSelectedImage,
        SaveSelectedImageLocally,
        UploadDocumentImages,
        SaveDocumentImagesLocally,
        CancelImageOperations,
        ToggleViewMode,
        ToggleSourceSplitMode,
        SetVisualEditMode,
        SetReadMode,
        ToggleSidebar,
        ToggleAiPanel,
        ToggleOutline,
        ToggleFileTree,
        FocusFileTreeSearch,
        ClearFileTreeSearch,
        RefreshFileTree,
        CreateTreeFile,
        CreateTreeFolder,
        RenameTreeEntry,
        DeleteTreeEntry,
        ConfirmPendingName,
        CycleTheme,
        ToggleFocusMode,
        QuickOpen,
        ToggleImmersion,
        ToggleTypewriterMode,
        ToggleCodeLineNumbers,
        ShowFind,
        ShowReplace,
        FindNext,
        FindPrevious,
        ReplaceCurrentMatch,
        ReplaceAllMatches,
        ToggleFindCaseSensitive,
        ToggleFindRegex,
        ShowShortcuts,
        ShowMarkdownReference,
        ShowExamplesTemplates,
        ShowPreferences,
        ResetPreferences,
        CheckForUpdates,
        ReportIssue,
        OpenOnlineDocs,
        AboutMarkion,
        Quit,
        NewTab,
        OpenInNewTab,
        CloseTab,
        NextTab,
        PrevTab,
        /// Developer-facing: write a per-site retained-memory report to the
        /// diagnostic log. Not advertised in menu chrome.
        ReportMemory,
    ]
);

// On Linux cargo-packager names the desktop entry after the executable.
const MARKION_APP_ID: &str = if markion::LOCAL_PREVIEW {
    "dev.markion.preview"
} else if cfg!(target_os = "linux") {
    "markion"
} else {
    "dev.markion.app"
};
const MARKION_WINDOW_TITLE: &str = if markion::LOCAL_PREVIEW {
    "Markion Preview"
} else {
    "Markion"
};

const MAX_HISTORY_LEN: usize = 200;
const MARKION_PROJECT_WEBSITE_URL: &str = "https://markion.app";
const GITHUB_REPO_URL: &str = "https://github.com/willmove/markion";
const GITHUB_ISSUES_URL: &str = "https://github.com/willmove/markion/issues/new";
const GITHUB_DOCS_URL: &str = "https://github.com/willmove/markion#readme";
const KENHUANG_MARKDOWN_TUTORIAL_ZH_URL: &str = "https://kenhuang.com/markdown/";
const KENHUANG_MARKDOWN_TUTORIAL_EN_URL: &str = "https://kenhuang.com/en/markdown/";

fn kenhuang_markdown_tutorial_url(language: Language) -> &'static str {
    match language {
        Language::ZhHans | Language::ZhHant => KENHUANG_MARKDOWN_TUTORIAL_ZH_URL,
        _ => KENHUANG_MARKDOWN_TUTORIAL_EN_URL,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AboutLink {
    ProjectWebsite,
    GithubRepository,
    GithubStar,
}

impl AboutLink {
    const ALL: [Self; 2] = [Self::ProjectWebsite, Self::GithubRepository];

    const fn label(self) -> Msg {
        match self {
            Self::ProjectWebsite => Msg::DialogAboutProjectWebsite,
            Self::GithubRepository => Msg::DialogAboutGithub,
            Self::GithubStar => Msg::DialogAboutStarLink,
        }
    }

    const fn url(self) -> &'static str {
        match self {
            Self::ProjectWebsite => MARKION_PROJECT_WEBSITE_URL,
            Self::GithubRepository | Self::GithubStar => GITHUB_REPO_URL,
        }
    }

    const fn row_selector(self) -> &'static str {
        match self {
            Self::ProjectWebsite => "about-project-website-row",
            Self::GithubRepository => "about-github-row",
            Self::GithubStar => "about-github-star-row",
        }
    }

    const fn link_selector(self) -> &'static str {
        match self {
            Self::ProjectWebsite => "about-project-website-link",
            Self::GithubRepository => "about-github-link",
            Self::GithubStar => "about-github-star-link",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppMenu {
    File,
    Edit,
    View,
    Paragraph,
    Format,
    Export,
    Help,
    All,
}

fn menu_after_hover(active: Option<AppMenu>, hovered: AppMenu) -> Option<AppMenu> {
    active.map(|_| hovered)
}

/// One source of truth for a customizable keyboard action: its stable id
/// (the `config.toml` `[shortcuts]` key), default GPUI binding, and the
/// curated text shown beside its in-window menu item and in the shortcut
/// reference. Explicit platform labels keep GPUI's internal `secondary`
/// modifier out of user-facing chrome; overridden bindings are rendered
/// through `markion::keystroke::format_keystroke_label` instead.
///
/// `binding` is `None` for factory-unbound actions (currently
/// `show-shortcuts`): they stay in the registry for Preferences capture but
/// are not installed in the keymap unless a valid override exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MenuShortcut {
    id: &'static str,
    binding: Option<&'static str>,
    windows_linux: &'static str,
    macos: &'static str,
}

impl MenuShortcut {
    const fn new(
        id: &'static str,
        binding: &'static str,
        windows_linux: &'static str,
        macos: &'static str,
    ) -> Self {
        Self {
            id,
            binding: Some(binding),
            windows_linux,
            macos,
        }
    }

    const fn unbound(id: &'static str) -> Self {
        Self {
            id,
            binding: None,
            windows_linux: "",
            macos: "",
        }
    }

    const fn label(self, platform: ShortcutPlatform) -> &'static str {
        match platform {
            ShortcutPlatform::WindowsLinux => self.windows_linux,
            ShortcutPlatform::MacOS => self.macos,
        }
    }

    /// The binding that should dispatch this action: a valid stored override
    /// when present, otherwise the factory default. `None` means the action
    /// has no keystroke until the user assigns one.
    fn effective_binding<'a>(&self, overrides: &'a BTreeMap<String, String>) -> Option<&'a str> {
        if let Some(binding) = overrides.get(self.id).filter(|binding| {
            markion::keystroke::KeystrokeParts::parse(binding, ShortcutPlatform::current())
                .is_some()
                && shortcuts::shortcut_keystroke_is_valid(binding)
        }) {
            return Some(binding.as_str());
        }
        if self.default_claimed(overrides, ShortcutPlatform::current()) {
            return None;
        }
        self.binding
    }

    /// The label shown in menus and the shortcut reference: the curated
    /// default label, or a formatted rendering of the override. Empty when
    /// the action is factory-unbound and has no override.
    fn effective_label(
        &self,
        overrides: &BTreeMap<String, String>,
        platform: ShortcutPlatform,
    ) -> String {
        if let Some(binding) = overrides.get(self.id).filter(|binding| {
            markion::keystroke::KeystrokeParts::parse(binding, platform).is_some()
        }) {
            markion::keystroke::format_keystroke_label(binding, platform)
        } else {
            if self.default_claimed(overrides, platform) {
                return String::new();
            }
            self.label(platform).to_string()
        }
    }
}

/// Look up a registry entry by its stable action id.
fn shortcut_by_id(id: &str) -> Option<&'static MenuShortcut> {
    menu_shortcuts::ALL
        .iter()
        .find(|shortcut| shortcut.id == id)
}

/// Shared descriptors for actions that appear in the six application menus
/// (plus the file-tree search focus shortcut, which lives in the same
/// customizable registry). Unbound menu actions intentionally have no entry
/// in this module.
mod menu_shortcuts {
    use super::MenuShortcut;

    pub const NEW_DOCUMENT: MenuShortcut =
        MenuShortcut::new("new-document", "secondary-n", "Ctrl+N", "Cmd+N");
    pub const OPEN_DOCUMENT: MenuShortcut =
        MenuShortcut::new("open-document", "secondary-o", "Ctrl+O", "Cmd+O");
    pub const OPEN_FOLDER: MenuShortcut = MenuShortcut::new(
        "open-folder",
        "secondary-shift-o",
        "Ctrl+Shift+O",
        "Cmd+Shift+O",
    );
    pub const SAVE_DOCUMENT: MenuShortcut =
        MenuShortcut::new("save-document", "secondary-s", "Ctrl+S", "Cmd+S");
    pub const SAVE_DOCUMENT_AS: MenuShortcut = MenuShortcut::new(
        "save-document-as",
        "secondary-shift-s",
        "Ctrl+Shift+S",
        "Cmd+Shift+S",
    );
    pub const OPEN_IN_NEW_TAB: MenuShortcut =
        MenuShortcut::new("open-in-new-tab", "secondary-t", "Ctrl+T", "Cmd+T");
    pub const NEW_TAB: MenuShortcut = MenuShortcut::new(
        "new-tab",
        "secondary-shift-n",
        "Ctrl+Shift+N",
        "Cmd+Shift+N",
    );
    pub const CLOSE_TAB: MenuShortcut =
        MenuShortcut::new("close-tab", "secondary-w", "Ctrl+W", "Cmd+W");
    pub const NEXT_TAB: MenuShortcut =
        MenuShortcut::new("next-tab", "ctrl-tab", "Ctrl+Tab", "Ctrl+Tab");
    pub const PREV_TAB: MenuShortcut = MenuShortcut::new(
        "prev-tab",
        "ctrl-shift-tab",
        "Ctrl+Shift+Tab",
        "Ctrl+Shift+Tab",
    );
    pub const SHOW_PREFERENCES: MenuShortcut =
        MenuShortcut::new("show-preferences", "secondary-comma", "Ctrl+,", "Cmd+,");
    pub const QUIT: MenuShortcut = MenuShortcut::new("quit", "secondary-q", "Ctrl+Q", "Cmd+Q");

    pub const UNDO: MenuShortcut = MenuShortcut::new("undo", "secondary-z", "Ctrl+Z", "Cmd+Z");
    pub const REDO: MenuShortcut = MenuShortcut::new("redo", "secondary-y", "Ctrl+Y", "Cmd+Y");
    pub const COPY: MenuShortcut = MenuShortcut::new("copy", "secondary-c", "Ctrl+C", "Cmd+C");
    pub const CUT: MenuShortcut = MenuShortcut::new("cut", "secondary-x", "Ctrl+X", "Cmd+X");
    pub const PASTE: MenuShortcut = MenuShortcut::new("paste", "secondary-v", "Ctrl+V", "Cmd+V");
    pub const PASTE_PLAIN: MenuShortcut = MenuShortcut::new(
        "paste-plain",
        "secondary-alt-v",
        "Ctrl+Alt+V",
        "Cmd+Option+V",
    );
    pub const SELECT_ALL: MenuShortcut =
        MenuShortcut::new("select-all", "secondary-a", "Ctrl+A", "Cmd+A");

    pub const QUICK_OPEN: MenuShortcut =
        MenuShortcut::new("quick-open", "secondary-p", "Ctrl+P", "Cmd+P");
    pub const TOGGLE_VIEW_MODE: MenuShortcut = MenuShortcut::new(
        "toggle-view-mode",
        "secondary-shift-v",
        "Ctrl+Shift+V",
        "Cmd+Shift+V",
    );
    // Keep the legacy id so existing Source shortcut overrides now control
    // the combined Source/Split Preview action without a preferences migration.
    pub const SOURCE_SPLIT_MODE: MenuShortcut =
        MenuShortcut::new("set-edit-mode", "secondary-/", "Ctrl+/", "Cmd+/");
    pub const SET_VISUAL_EDIT_MODE: MenuShortcut =
        MenuShortcut::new("set-visual-edit-mode", "secondary-e", "Ctrl+E", "Cmd+E");
    pub const SET_READ_MODE: MenuShortcut =
        MenuShortcut::new("set-read-mode", "secondary-r", "Ctrl+R", "Cmd+R");
    pub const TOGGLE_SIDEBAR: MenuShortcut = MenuShortcut::new(
        "toggle-sidebar",
        "secondary-shift-b",
        "Ctrl+Shift+B",
        "Cmd+Shift+B",
    );
    pub const TOGGLE_AI_PANEL: MenuShortcut = MenuShortcut::new(
        "toggle-ai-panel",
        "secondary-shift-a",
        "Ctrl+Shift+A",
        "Cmd+Shift+A",
    );
    pub const TOGGLE_FILE_TREE: MenuShortcut = MenuShortcut::new(
        "toggle-file-tree",
        "secondary-shift-f",
        "Ctrl+Shift+F",
        "Cmd+Shift+F",
    );
    pub const TOGGLE_OUTLINE: MenuShortcut = MenuShortcut::new("toggle-outline", "f6", "F6", "F6");
    pub const TOGGLE_FOCUS_MODE: MenuShortcut =
        MenuShortcut::new("toggle-focus-mode", "f7", "F7", "F7");
    pub const TOGGLE_TYPEWRITER_MODE: MenuShortcut =
        MenuShortcut::new("toggle-typewriter-mode", "f8", "F8", "F8");
    pub const TOGGLE_CODE_LINE_NUMBERS: MenuShortcut = MenuShortcut::new(
        "toggle-code-line-numbers",
        "secondary-shift-4",
        "Ctrl+Shift+4",
        "Cmd+Shift+4",
    );
    pub const SHOW_FIND: MenuShortcut =
        MenuShortcut::new("show-find", "secondary-f", "Ctrl+F", "Cmd+F");
    pub const SHOW_REPLACE: MenuShortcut =
        MenuShortcut::new("show-replace", "secondary-h", "Ctrl+H", "Cmd+H");
    pub const FIND_NEXT: MenuShortcut = MenuShortcut::new("find-next", "f3", "F3", "F3");
    pub const FIND_PREVIOUS: MenuShortcut =
        MenuShortcut::new("find-previous", "shift-f3", "Shift+F3", "Shift+F3");
    pub const CYCLE_THEME: MenuShortcut = MenuShortcut::new(
        "cycle-theme",
        "secondary-shift-t",
        "Ctrl+Shift+T",
        "Cmd+Shift+T",
    );
    pub const FOCUS_FILE_TREE_SEARCH: MenuShortcut = MenuShortcut::new(
        "focus-file-tree-search",
        "secondary-alt-f",
        "Ctrl+Alt+F",
        "Cmd+Option+F",
    );

    pub const BOLD: MenuShortcut = MenuShortcut::new("bold", "secondary-b", "Ctrl+B", "Cmd+B");
    pub const ITALIC: MenuShortcut = MenuShortcut::new("italic", "secondary-i", "Ctrl+I", "Cmd+I");
    pub const INLINE_CODE: MenuShortcut = MenuShortcut::new(
        "inline-code",
        // GPUI folds Shift into the shifted character for symbol keys on
        // every platform (Ctrl+Shift+` dispatches as `ctrl-~`), so the
        // binding must be written in that dispatched form; the curated
        // labels keep showing Ctrl+Shift+` on the menu rows.
        "secondary-~",
        "Ctrl+Shift+`",
        "Cmd+Shift+`",
    );
    pub const INSERT_LINK: MenuShortcut =
        MenuShortcut::new("insert-link", "secondary-k", "Ctrl+K", "Cmd+K");
    pub const INSERT_IMAGE: MenuShortcut = MenuShortcut::new(
        "insert-image",
        "secondary-shift-i",
        "Ctrl+Shift+I",
        "Cmd+Shift+I",
    );
    pub const PARAGRAPH: MenuShortcut =
        MenuShortcut::new("paragraph", "secondary-0", "Ctrl+0", "Cmd+0");
    pub const HEADING_1: MenuShortcut =
        MenuShortcut::new("heading-1", "secondary-1", "Ctrl+1", "Cmd+1");
    pub const HEADING_2: MenuShortcut =
        MenuShortcut::new("heading-2", "secondary-2", "Ctrl+2", "Cmd+2");
    pub const HEADING_3: MenuShortcut =
        MenuShortcut::new("heading-3", "secondary-3", "Ctrl+3", "Cmd+3");
    pub const HEADING_4: MenuShortcut =
        MenuShortcut::new("heading-4", "secondary-4", "Ctrl+4", "Cmd+4");
    pub const HEADING_5: MenuShortcut =
        MenuShortcut::new("heading-5", "secondary-5", "Ctrl+5", "Cmd+5");
    pub const HEADING_6: MenuShortcut =
        MenuShortcut::new("heading-6", "secondary-6", "Ctrl+6", "Cmd+6");
    // Ctrl+Shift+] dispatches as `ctrl-}` (and Cmd+Shift+] as `cmd-}`):
    // GPUI folds Shift into the shifted symbol and clears the modifier, so
    // the binding is written in that dispatched form while the labels keep
    // showing the conventional Ctrl+Shift+].
    pub const UNORDERED_LIST: MenuShortcut = MenuShortcut::new(
        "unordered-list",
        "secondary-}",
        "Ctrl+Shift+]",
        "Cmd+Shift+]",
    );
    pub const ORDERED_LIST: MenuShortcut =
        MenuShortcut::new("ordered-list", "secondary-{", "Ctrl+Shift+[", "Cmd+Shift+[");
    pub const TASK_LIST: MenuShortcut = MenuShortcut::new(
        "task-list",
        "secondary-shift-x",
        "Ctrl+Shift+X",
        "Cmd+Shift+X",
    );
    pub const BLOCK_QUOTE: MenuShortcut = MenuShortcut::new(
        "block-quote",
        "secondary-shift-q",
        "Ctrl+Shift+Q",
        "Cmd+Shift+Q",
    );
    pub const CODE_FENCE: MenuShortcut = MenuShortcut::new(
        "code-fence",
        "secondary-shift-k",
        "Ctrl+Shift+K",
        "Cmd+Shift+K",
    );
    pub const FORMAT_CODE_BLOCK: MenuShortcut = MenuShortcut::new(
        "format-code-block",
        "secondary-alt-l",
        "Ctrl+Alt+L",
        "Cmd+Option+L",
    );
    pub const FORMAT_TABLE: MenuShortcut = MenuShortcut::new(
        "format-table",
        "secondary-shift-m",
        "Ctrl+Shift+M",
        "Cmd+Shift+M",
    );
    pub const TABLE_ADD_ROW: MenuShortcut = MenuShortcut::new(
        "table-add-row",
        "secondary-alt-enter",
        "Ctrl+Alt+Enter",
        "Cmd+Option+Enter",
    );
    pub const TABLE_DELETE_ROW: MenuShortcut = MenuShortcut::new(
        "table-delete-row",
        "secondary-alt-backspace",
        "Ctrl+Alt+Backspace",
        "Cmd+Option+Backspace",
    );
    pub const TABLE_MOVE_ROW_UP: MenuShortcut = MenuShortcut::new(
        "table-move-row-up",
        "secondary-alt-up",
        "Ctrl+Alt+Up",
        "Cmd+Option+Up",
    );
    pub const TABLE_MOVE_ROW_DOWN: MenuShortcut = MenuShortcut::new(
        "table-move-row-down",
        "secondary-alt-down",
        "Ctrl+Alt+Down",
        "Cmd+Option+Down",
    );
    pub const TABLE_ADD_COLUMN: MenuShortcut = MenuShortcut::new(
        "table-add-column",
        "secondary-alt-right",
        "Ctrl+Alt+Right",
        "Cmd+Option+Right",
    );
    pub const TABLE_DELETE_COLUMN: MenuShortcut = MenuShortcut::new(
        "table-delete-column",
        "secondary-alt-left",
        "Ctrl+Alt+Left",
        "Cmd+Option+Left",
    );

    pub const EXPORT_HTML: MenuShortcut = MenuShortcut::new(
        "export-html",
        "secondary-shift-h",
        "Ctrl+Shift+H",
        "Cmd+Shift+H",
    );
    pub const EXPORT_PLAIN_HTML: MenuShortcut = MenuShortcut::new(
        "export-plain-html",
        "secondary-alt-shift-h",
        "Ctrl+Alt+Shift+H",
        "Cmd+Option+Shift+H",
    );
    pub const EXPORT_PDF: MenuShortcut = MenuShortcut::new(
        "export-pdf",
        "secondary-shift-p",
        "Ctrl+Shift+P",
        "Cmd+Shift+P",
    );
    pub const EXPORT_LATEX: MenuShortcut = MenuShortcut::new(
        "export-latex",
        "secondary-shift-l",
        "Ctrl+Shift+L",
        "Cmd+Shift+L",
    );
    pub const EXPORT_DOCX: MenuShortcut = MenuShortcut::new(
        "export-docx",
        "secondary-shift-d",
        "Ctrl+Shift+D",
        "Cmd+Shift+D",
    );
    pub const EXPORT_PNG: MenuShortcut = MenuShortcut::new(
        "export-png",
        "secondary-shift-g",
        "Ctrl+Shift+G",
        "Cmd+Shift+G",
    );
    pub const EXPORT_JPEG: MenuShortcut = MenuShortcut::new(
        "export-jpeg",
        "secondary-alt-shift-g",
        "Ctrl+Alt+Shift+G",
        "Cmd+Option+Shift+G",
    );

    pub const SHOW_MARKDOWN_REFERENCE: MenuShortcut =
        MenuShortcut::new("show-markdown-reference", "f1", "F1", "F1");
    /// Factory-unbound: Preferences → Shortcuts remains reachable from the
    /// Preferences panel; users may assign a keystroke later.
    pub const SHOW_GIT_SYNC: MenuShortcut = MenuShortcut::unbound("show-git-sync");
    pub const SYNC_NOW: MenuShortcut = MenuShortcut::unbound("sync-now");
    pub const COMMIT_LOCALLY: MenuShortcut = MenuShortcut::unbound("commit-locally");
    pub const CHECK_REMOTE: MenuShortcut = MenuShortcut::unbound("check-remote");
    pub const PULL_UPDATES: MenuShortcut = MenuShortcut::unbound("pull-updates");
    pub const PUSH_COMMITS: MenuShortcut = MenuShortcut::unbound("push-commits");
    pub const RESOLVE_GIT_CONFLICT: MenuShortcut = MenuShortcut::unbound("resolve-git-conflict");
    pub const SHOW_SHORTCUTS: MenuShortcut = MenuShortcut::unbound("show-shortcuts");

    /// Every customizable action, in registry order. Used for rebinding,
    /// conflict detection, and validating stored overrides.
    pub const ALL: &[MenuShortcut] = &[
        NEW_DOCUMENT,
        OPEN_DOCUMENT,
        OPEN_FOLDER,
        SAVE_DOCUMENT,
        SAVE_DOCUMENT_AS,
        OPEN_IN_NEW_TAB,
        NEW_TAB,
        CLOSE_TAB,
        NEXT_TAB,
        PREV_TAB,
        SHOW_PREFERENCES,
        QUIT,
        UNDO,
        REDO,
        COPY,
        CUT,
        PASTE,
        PASTE_PLAIN,
        SELECT_ALL,
        QUICK_OPEN,
        TOGGLE_VIEW_MODE,
        SOURCE_SPLIT_MODE,
        SET_VISUAL_EDIT_MODE,
        SET_READ_MODE,
        TOGGLE_SIDEBAR,
        TOGGLE_AI_PANEL,
        TOGGLE_FILE_TREE,
        TOGGLE_OUTLINE,
        TOGGLE_FOCUS_MODE,
        TOGGLE_TYPEWRITER_MODE,
        TOGGLE_CODE_LINE_NUMBERS,
        SHOW_FIND,
        SHOW_REPLACE,
        FIND_NEXT,
        FIND_PREVIOUS,
        CYCLE_THEME,
        FOCUS_FILE_TREE_SEARCH,
        BOLD,
        ITALIC,
        INLINE_CODE,
        INSERT_LINK,
        INSERT_IMAGE,
        PARAGRAPH,
        HEADING_1,
        HEADING_2,
        HEADING_3,
        HEADING_4,
        HEADING_5,
        HEADING_6,
        UNORDERED_LIST,
        ORDERED_LIST,
        TASK_LIST,
        BLOCK_QUOTE,
        CODE_FENCE,
        FORMAT_CODE_BLOCK,
        FORMAT_TABLE,
        TABLE_ADD_ROW,
        TABLE_DELETE_ROW,
        TABLE_MOVE_ROW_UP,
        TABLE_MOVE_ROW_DOWN,
        TABLE_ADD_COLUMN,
        TABLE_DELETE_COLUMN,
        EXPORT_HTML,
        EXPORT_PLAIN_HTML,
        EXPORT_PDF,
        EXPORT_LATEX,
        EXPORT_DOCX,
        EXPORT_PNG,
        EXPORT_JPEG,
        SHOW_MARKDOWN_REFERENCE,
        SHOW_SHORTCUTS,
        SHOW_GIT_SYNC,
        SYNC_NOW,
        COMMIT_LOCALLY,
        CHECK_REMOTE,
        PULL_UPDATES,
        PUSH_COMMITS,
        RESOLVE_GIT_CONFLICT,
    ];
}

impl AppMenu {
    /// Left offset of this menu's dropdown panel, read from the measured
    /// per-language offset table (see `measure_menu_dropdown_offsets`).
    fn dropdown_left(self, offsets: &[f32; 7]) -> Pixels {
        px(offsets.get(self.index()).copied().unwrap_or(8.))
    }

    fn index(self) -> usize {
        match self {
            AppMenu::File => 0,
            AppMenu::Edit => 1,
            AppMenu::View => 2,
            AppMenu::Paragraph => 3,
            AppMenu::Format => 4,
            AppMenu::Export => 5,
            AppMenu::Help => 6,
            AppMenu::All => 7,
        }
    }

    fn dropdown_width(self, _language: Language) -> Pixels {
        // Keep enough room for the longest localized label plus the menu's
        // right-aligned platform shortcut. Left offsets remain language-tuned
        // independently above, so widening a dropdown does not move its title.
        match self {
            AppMenu::File => px(280.),
            AppMenu::Edit => px(264.),
            AppMenu::View => px(304.),
            AppMenu::Paragraph => px(344.),
            AppMenu::Format => px(264.),
            AppMenu::Export => px(288.),
            AppMenu::Help => px(280.),
            AppMenu::All => px(198.),
        }
    }
}

/// Menu categories in the order shown in both in-window layouts.
const MENU_BAR_CATEGORIES: [(AppMenu, Msg); 7] = [
    (AppMenu::File, Msg::MenuFile),
    (AppMenu::Edit, Msg::MenuEdit),
    (AppMenu::View, Msg::MenuView),
    (AppMenu::Paragraph, Msg::MenuParagraph),
    (AppMenu::Format, Msg::MenuFormat),
    (AppMenu::Export, Msg::MenuExport),
    (AppMenu::Help, Msg::MenuHelp),
];

/// Cumulative left offsets of the menu-bar buttons from their label
/// widths: the bar starts with 8px padding, and each button adds its label
/// width plus 2×8px button padding and the 4px gap to the next button.
fn menu_dropdown_offsets_from_label_widths(widths: &[f32; 7]) -> [f32; 7] {
    let mut offsets = [8.; 7];
    for index in 1..offsets.len() {
        // GPUI rounds each measured text element's width up independently.
        offsets[index] = offsets[index - 1] + widths[index - 1].ceil() + 20.;
    }
    offsets
}

/// Measure the menu-bar labels with the same system UI font and text system
/// that render the menu bar, so the dropdown anchors match the real button
/// positions on every machine and in every language. Measuring with gpui's
/// own `layout_line` (rather than external font metrics) keeps button layout
/// and dropdown anchors in agreement by construction.
fn measure_menu_dropdown_offsets(language: Language, window: &Window) -> [f32; 7] {
    let font = Font {
        family: ".SystemUIFont".into(),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: FontWeight::default(),
        style: FontStyle::default(),
    };
    let widths = MENU_BAR_CATEGORIES.map(|(_, msg)| {
        let text = t(language, msg);
        let run = TextRun {
            len: text.len(),
            font: font.clone(),
            color: Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        f32::from(
            window
                .text_system()
                .layout_line(text, px(13.), &[run], None)
                .width,
        )
    });
    menu_dropdown_offsets_from_label_widths(&widths)
}

#[derive(Clone, Debug)]
struct FileTreeContextMenu {
    workspace: PathBuf,
    target: FileTreeContextTarget,
    position: Point<Pixels>,
}

/// Which create/rename operation an open inline name prompt is collecting a
/// name for. Determines the commit behavior and the pre-filled default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingNameKind {
    CreateFile,
    CreateFolder,
    Rename,
}

/// In-flight inline name editor for a file-tree create/rename action. The
/// buffer is the text the user is editing; on Enter the kind decides which
/// `FileTree` operation runs, and on Escape the editor is dropped without
/// touching the filesystem. The editor reuses the app's redirected-text-input
/// path (the same one the search field and file-tree filter use) so IME
/// composition is handled identically. `cursor` is the caret position as a
/// byte offset into `buffer`; `anchor` is the other end of the selection, so
/// the selection spans `cursor..anchor` in either order and is collapsed
/// when the two are equal.
#[derive(Clone, Debug)]
struct PendingNameInput {
    kind: PendingNameKind,
    /// Directory the new entry is created in (create), or the parent of the
    /// entry being renamed (rename).
    parent: PathBuf,
    /// The entry being renamed; `None` for create actions.
    target: Option<PathBuf>,
    buffer: String,
    /// Caret position (byte offset into `buffer`, always on a char boundary).
    cursor: usize,
    /// Selection anchor (byte offset). Shift+arrows move the cursor while the
    /// anchor stays put; plain arrows collapse both.
    anchor: usize,
}

impl PendingNameInput {
    /// Build an editor for `kind` with `prefill` as the initial buffer. For
    /// renames the base name is selected and the extension preserved, so
    /// typing replaces the base name in one stroke; other kinds select the
    /// whole prefilled name.
    fn new(kind: PendingNameKind, parent: PathBuf, target: Option<PathBuf>, prefill: &str) -> Self {
        let selected_len = match kind {
            PendingNameKind::Rename => base_name_len(prefill),
            PendingNameKind::CreateFile | PendingNameKind::CreateFolder => prefill.len(),
        };
        Self {
            kind,
            parent,
            target,
            buffer: prefill.to_string(),
            cursor: selected_len,
            anchor: 0,
        }
    }

    /// The selection as an ordered, boundary-clamped byte range.
    fn selection(&self) -> Range<usize> {
        let len = self.buffer.len();
        let (start, end) = if self.cursor <= self.anchor {
            (self.cursor, self.anchor)
        } else {
            (self.anchor, self.cursor)
        };
        start.min(len)..end.min(len)
    }

    /// Clamp cursor/anchor back onto char boundaries inside the buffer (the
    /// buffer shrinks on edits; stale offsets must never panic a slice).
    fn clamp_to_boundaries(&mut self) {
        let len = self.buffer.len();
        self.cursor = self.cursor.min(len);
        while self.cursor > 0 && !self.buffer.is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
        self.anchor = self.anchor.min(len);
        while self.anchor > 0 && !self.buffer.is_char_boundary(self.anchor) {
            self.anchor -= 1;
        }
    }
}

/// Length in bytes of the base-name portion of `name` — everything before the
/// extension separator. The final `.` of the last path component starts the
/// extension, unless it is the first character (dotfiles like `.gitignore`
/// have no separate base name).
fn base_name_len(name: &str) -> usize {
    let component = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match component.rfind('.') {
        Some(dot) if dot > 0 => name.len() - (component.len() - dot),
        _ => name.len(),
    }
}

/// Byte offset of the previous char boundary before `offset` in `s`.
fn previous_name_boundary(s: &str, offset: usize) -> usize {
    let mut i = offset.min(s.len());
    if i == 0 {
        return 0;
    }
    i -= 1;
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Byte offset of the next char boundary after `offset` in `s`.
fn next_name_boundary(s: &str, offset: usize) -> usize {
    let mut i = offset.min(s.len());
    if i >= s.len() {
        return s.len();
    }
    i += 1;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

/// Directions the inline name editor's caret can move. Shared by the Left /
/// Right / Home / End / Select* action handlers so every redirected key
/// mutates the name buffer instead of the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NameCaretMove {
    Left,
    Right,
    Home,
    End,
    SelectLeft,
    SelectRight,
    SelectAll,
}

#[derive(Clone, Debug)]
struct PendingImageInput {
    label: String,
    title: Option<String>,
    input: markion::ImageInput,
    source_kind: PendingImageSourceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingImageSourceKind {
    Clipboard,
    Local,
    Remote,
}

#[derive(Clone, Debug)]
struct PendingImageBatch {
    document: DocumentInstanceId,
    selection: Range<usize>,
    inputs: Vec<PendingImageInput>,
    block_below: Option<BlockTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FileTreeContextTarget {
    Workspace,
    Directory(PathBuf),
    File(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileTreeContextTargetKind {
    Workspace,
    Directory,
    File,
}

impl FileTreeContextTarget {
    fn kind(&self) -> FileTreeContextTargetKind {
        match self {
            Self::Workspace => FileTreeContextTargetKind::Workspace,
            Self::Directory(_) => FileTreeContextTargetKind::Directory,
            Self::File(_) => FileTreeContextTargetKind::File,
        }
    }

    fn path(&self, workspace_root: &Path) -> PathBuf {
        match self {
            Self::Workspace => workspace_root.to_path_buf(),
            Self::Directory(path) | Self::File(path) => path.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileTreeContextAction {
    Open,
    OpenInNewTab,
    VersionHistory,
    CreateFile,
    CreateFolder,
    Rename,
    Duplicate,
    Delete,
    ShowInFileManager,
    CopyPath,
    CopyRelativePath,
    Refresh,
    FilterFiles,
}

const FILE_TREE_FILE_CONTEXT_ACTIONS: &[FileTreeContextAction] = &[
    FileTreeContextAction::Open,
    FileTreeContextAction::OpenInNewTab,
    FileTreeContextAction::VersionHistory,
    FileTreeContextAction::Rename,
    FileTreeContextAction::Duplicate,
    FileTreeContextAction::Delete,
    FileTreeContextAction::ShowInFileManager,
    FileTreeContextAction::CopyPath,
    FileTreeContextAction::CopyRelativePath,
    FileTreeContextAction::Refresh,
];

const FILE_TREE_DIRECTORY_CONTEXT_ACTIONS: &[FileTreeContextAction] = &[
    FileTreeContextAction::CreateFile,
    FileTreeContextAction::CreateFolder,
    FileTreeContextAction::Rename,
    FileTreeContextAction::Duplicate,
    FileTreeContextAction::Delete,
    FileTreeContextAction::ShowInFileManager,
    FileTreeContextAction::CopyPath,
    FileTreeContextAction::CopyRelativePath,
    FileTreeContextAction::Refresh,
];

const FILE_TREE_WORKSPACE_CONTEXT_ACTIONS: &[FileTreeContextAction] = &[
    FileTreeContextAction::CreateFile,
    FileTreeContextAction::CreateFolder,
    FileTreeContextAction::Refresh,
    FileTreeContextAction::ShowInFileManager,
    FileTreeContextAction::FilterFiles,
];

fn file_tree_context_actions(kind: FileTreeContextTargetKind) -> &'static [FileTreeContextAction] {
    match kind {
        FileTreeContextTargetKind::File => FILE_TREE_FILE_CONTEXT_ACTIONS,
        FileTreeContextTargetKind::Directory => FILE_TREE_DIRECTORY_CONTEXT_ACTIONS,
        FileTreeContextTargetKind::Workspace => FILE_TREE_WORKSPACE_CONTEXT_ACTIONS,
    }
}

fn file_tree_context_action_label(
    language: Language,
    action: FileTreeContextAction,
) -> &'static str {
    match action {
        FileTreeContextAction::VersionHistory => git_t(language, GitMsg::VersionHistory),
        FileTreeContextAction::Open => t(language, Msg::FileTreeContextOpen),
        FileTreeContextAction::OpenInNewTab => t(language, Msg::FileTreeContextOpenInNewTab),
        FileTreeContextAction::CreateFile => t(language, Msg::FileTreeContextCreateFile),
        FileTreeContextAction::CreateFolder => t(language, Msg::FileTreeContextCreateFolder),
        FileTreeContextAction::Rename => t(language, Msg::FileTreeContextRename),
        FileTreeContextAction::Duplicate => t(language, Msg::FileTreeContextDuplicate),
        FileTreeContextAction::Delete => t(language, Msg::FileTreeContextDelete),
        FileTreeContextAction::ShowInFileManager => {
            t(language, Msg::FileTreeContextShowInFileManager)
        }
        FileTreeContextAction::CopyPath => t(language, Msg::FileTreeContextCopyPath),
        FileTreeContextAction::CopyRelativePath => {
            t(language, Msg::FileTreeContextCopyRelativePath)
        }
        FileTreeContextAction::Refresh => t(language, Msg::FileTreeContextRefresh),
        FileTreeContextAction::FilterFiles => t(language, Msg::FileTreeContextFilterFiles),
    }
}

fn tab_context_action_label(language: Language, action: TabContextAction) -> &'static str {
    match action {
        TabContextAction::VersionHistory => git_t(language, GitMsg::VersionHistory),
        TabContextAction::CloseTab => t(language, Msg::ItemTabClose),
        TabContextAction::CloseOthers => t(language, Msg::ItemTabCloseOthers),
        TabContextAction::CloseToTheRight => t(language, Msg::ItemTabCloseToTheRight),
        TabContextAction::Rename => t(language, Msg::ItemTabRename),
        TabContextAction::CopyPath => t(language, Msg::ItemTabCopyPath),
        TabContextAction::RevealInFileManager => t(language, Msg::ItemTabRevealInFileManager),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchField {
    Find,
    Replace,
    Git(usize),
    GitSetup(usize),
    GitCommit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchOverlayControl {
    FindField,
    ReplaceField,
    Previous,
    Next,
    MatchCase,
    Regex,
    ReplaceCurrent,
    ReplaceAll,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchCaretMove {
    Left,
    Right,
    Home,
    End,
    SelectLeft,
    SelectRight,
    SelectAll,
}

/// UTF-8-safe state for one single-line search overlay field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SearchFieldState {
    buffer: String,
    cursor: usize,
    anchor: usize,
    marked_range: Option<Range<usize>>,
}

impl SearchFieldState {
    fn new(buffer: impl Into<String>) -> Self {
        let buffer = buffer.into();
        let end = buffer.len();
        Self {
            buffer,
            cursor: end,
            anchor: end,
            marked_range: None,
        }
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn clamp_to_boundaries(&mut self) {
        self.cursor = clamp_search_boundary(&self.buffer, self.cursor);
        self.anchor = clamp_search_boundary(&self.buffer, self.anchor);
        self.marked_range = self.marked_range.take().map(|range| {
            clamp_search_boundary(&self.buffer, range.start)
                ..clamp_search_boundary(&self.buffer, range.end)
        });
    }

    fn set_text(&mut self, text: impl Into<String>) {
        self.buffer = text.into();
        self.cursor = self.buffer.len();
        self.anchor = self.cursor;
        self.marked_range = None;
    }

    fn move_caret(&mut self, movement: SearchCaretMove) {
        self.clamp_to_boundaries();
        let selection = self.selection();
        match movement {
            SearchCaretMove::Left => {
                self.cursor = if selection.is_empty() {
                    previous_search_boundary(&self.buffer, self.cursor)
                } else {
                    selection.start
                };
                self.anchor = self.cursor;
            }
            SearchCaretMove::Right => {
                self.cursor = if selection.is_empty() {
                    next_search_boundary(&self.buffer, self.cursor)
                } else {
                    selection.end
                };
                self.anchor = self.cursor;
            }
            SearchCaretMove::Home => {
                self.cursor = 0;
                self.anchor = 0;
            }
            SearchCaretMove::End => {
                self.cursor = self.buffer.len();
                self.anchor = self.cursor;
            }
            SearchCaretMove::SelectLeft => {
                self.cursor = previous_search_boundary(&self.buffer, self.cursor);
            }
            SearchCaretMove::SelectRight => {
                self.cursor = next_search_boundary(&self.buffer, self.cursor);
            }
            SearchCaretMove::SelectAll => {
                self.anchor = 0;
                self.cursor = self.buffer.len();
            }
        }
        self.marked_range = None;
    }

    fn replace_selection(&mut self, text: &str, marked: bool) {
        self.clamp_to_boundaries();
        let range = self
            .marked_range
            .clone()
            .unwrap_or_else(|| self.selection());
        self.buffer.replace_range(range.clone(), text);
        self.cursor = range.start + text.len();
        self.anchor = self.cursor;
        self.marked_range = marked.then_some(range.start..self.cursor);
    }

    fn backspace(&mut self) -> bool {
        self.clamp_to_boundaries();
        let had_marked = self.marked_range.is_some();
        let selection = self
            .marked_range
            .clone()
            .unwrap_or_else(|| self.selection());
        let range = if selection.is_empty() {
            previous_search_boundary(&self.buffer, self.cursor)..self.cursor
        } else {
            selection
        };
        let changed = had_marked || !range.is_empty();
        self.buffer.replace_range(range.clone(), "");
        self.cursor = range.start;
        self.anchor = self.cursor;
        self.marked_range = None;
        changed
    }

    fn delete_forward(&mut self) -> bool {
        self.clamp_to_boundaries();
        let had_marked = self.marked_range.is_some();
        let selection = self
            .marked_range
            .clone()
            .unwrap_or_else(|| self.selection());
        let range = if selection.is_empty() {
            self.cursor..next_search_boundary(&self.buffer, self.cursor)
        } else {
            selection
        };
        let changed = had_marked || !range.is_empty();
        self.buffer.replace_range(range.clone(), "");
        self.cursor = range.start;
        self.anchor = self.cursor;
        self.marked_range = None;
        changed
    }

    fn selected_text(&self) -> Option<&str> {
        let range = self.selection();
        (!range.is_empty()).then(|| &self.buffer[range])
    }

    fn byte_to_utf16(&self, byte: usize) -> usize {
        self.buffer[..clamp_search_boundary(&self.buffer, byte)]
            .encode_utf16()
            .count()
    }

    fn utf16_to_byte(&self, utf16: usize) -> usize {
        let mut units = 0;
        for (byte, ch) in self.buffer.char_indices() {
            if units >= utf16 {
                return byte;
            }
            let next = units + ch.len_utf16();
            if next > utf16 {
                return byte;
            }
            units = next;
        }
        self.buffer.len()
    }

    fn range_from_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.utf16_to_byte(range.start)..self.utf16_to_byte(range.end)
    }
}

fn clamp_search_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// The word around `offset` for double-click selection: a run of
/// non-whitespace characters other than ASCII punctuation (`_` and CJK
/// included), or the single
/// character there when it is whitespace or punctuation.
fn search_word_range(text: &str, offset: usize) -> Range<usize> {
    let offset = clamp_search_boundary(text, offset);
    let is_word = |ch: char| !ch.is_whitespace() && (ch == '_' || !ch.is_ascii_punctuation());
    let next = text[offset..].chars().next();
    let previous = text[..offset].chars().next_back();
    if !next.is_some_and(is_word) && !previous.is_some_and(is_word) {
        return match next {
            Some(ch) => offset..offset + ch.len_utf8(),
            None => offset..offset,
        };
    }
    let start = text[..offset]
        .char_indices()
        .rev()
        .take_while(|(_, ch)| is_word(*ch))
        .last()
        .map_or(offset, |(index, _)| index);
    let end = text[offset..]
        .char_indices()
        .take_while(|(_, ch)| is_word(*ch))
        .last()
        .map_or(offset, |(index, ch)| offset + index + ch.len_utf8());
    start..end
}

/// Margin kept between a moved Find / Replace overlay and the window edges.
const SEARCH_OVERLAY_MARGIN: f32 = 16.;

/// Clamps a moved overlay's top-left so the whole panel stays inside the
/// viewport with a margin; a panel larger than the viewport pins to the
/// leading margin.
fn clamp_search_overlay_origin(
    origin: Point<Pixels>,
    panel: Size<Pixels>,
    viewport: Size<Pixels>,
) -> Point<Pixels> {
    let axis = |value: Pixels, extent: Pixels, limit: Pixels| {
        let min = px(SEARCH_OVERLAY_MARGIN);
        let max = (limit - extent - min).max(min);
        value.max(min).min(max)
    };
    point(
        axis(origin.x, panel.width, viewport.width),
        axis(origin.y, panel.height, viewport.height),
    )
}

fn previous_search_boundary(text: &str, offset: usize) -> usize {
    let offset = clamp_search_boundary(text, offset);
    text[..offset]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(index, _)| index)
}

fn next_search_boundary(text: &str, offset: usize) -> usize {
    let offset = clamp_search_boundary(text, offset);
    text[offset..]
        .grapheme_indices(true)
        .nth(1)
        .map_or(text.len(), |(index, _)| offset + index)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchPanelForm {
    Find,
    Replace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchDomain {
    Source,
    ReadPreview,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PreviewSearchMatch {
    block_index: usize,
    run_id: PreviewTextRunId,
    range: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SearchTarget {
    Source(SearchMatchRange),
    ReadPreview(PreviewSearchMatch),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SearchResultState {
    Idle,
    PendingPreview,
    InvalidPattern(String),
    NoMatches,
    Ready,
}

impl Default for SearchResultState {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchGenerationKey {
    document: DocumentInstanceId,
    document_version: u64,
    domain: SearchDomain,
    query: String,
    case_sensitive: bool,
    regex: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LinkEditorField {
    Label,
    Url,
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverlayTextDrag {
    Link(LinkEditorField),
    Token,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LinkEditorKind {
    Link,
    Image,
    ImageProperties,
    ImageDirectory,
    PicGoEndpoint,
    PicGoCoreArguments,
    ImageCommandArguments,
}

impl LinkEditorKind {
    fn is_preference(self) -> bool {
        matches!(
            self,
            Self::ImageDirectory
                | Self::PicGoEndpoint
                | Self::PicGoCoreArguments
                | Self::ImageCommandArguments
        )
    }
}

#[derive(Clone, Debug)]
struct LinkEditorState {
    kind: LinkEditorKind,
    source_range: Range<usize>,
    document_version: u64,
    label: String,
    url: String,
    title: String,
    field: LinkEditorField,
    /// Confirm writes an HTML `<a>` instead of a Markdown link.
    html_anchor: bool,
    /// Caret in the active field, as a byte offset on a char boundary.
    cursor: usize,
    /// Selection anchor. Equal to `cursor` when the selection is collapsed.
    anchor: usize,
    /// When set, confirming inserts the link/image as a new block below this target.
    block_below: Option<BlockTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenEditorKind {
    /// Exact authored slice, including a non-simple inline HTML element.
    Raw,
    /// Delimiter-free inline math payload. Confirm keeps the surrounding `$`.
    MathPayload,
}

#[derive(Clone, Debug)]
struct TokenEditorState {
    kind: TokenEditorKind,
    source_range: Range<usize>,
    document_version: u64,
    draft: String,
    /// Caret in `draft`, as a byte offset on a char boundary.
    cursor: usize,
    /// Selection anchor. Equal to `cursor` when the selection is collapsed.
    anchor: usize,
    /// When set, confirming inserts the formula as a new block below this target.
    block_below: Option<BlockTarget>,
}

#[derive(Clone, Debug)]
struct RecoveryManagerState {
    entries: Vec<RecoveryInventoryEntry>,
}

#[derive(Clone, Debug)]
struct SlashCommandState {
    query: SlashQuery,
    selected: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlashPaletteCommand {
    Block(SlashCommand),
    Link,
    Formula,
    Image,
}

impl SlashPaletteCommand {
    const ALL: [Self; 16] = [
        Self::Block(SlashCommand::Text),
        Self::Block(SlashCommand::Heading(1)),
        Self::Block(SlashCommand::Heading(2)),
        Self::Block(SlashCommand::Heading(3)),
        Self::Block(SlashCommand::Heading(4)),
        Self::Block(SlashCommand::Heading(5)),
        Self::Block(SlashCommand::BulletedList),
        Self::Block(SlashCommand::NumberedList),
        Self::Block(SlashCommand::TaskList),
        Self::Block(SlashCommand::Quote),
        Self::Block(SlashCommand::CodeBlock),
        Self::Block(SlashCommand::Divider),
        Self::Block(SlashCommand::Table),
        Self::Link,
        Self::Formula,
        Self::Image,
    ];

    fn is_compact(self) -> bool {
        matches!(self, Self::Block(command) if command != SlashCommand::Table)
    }

    fn search_terms(self) -> &'static str {
        match self {
            Self::Block(command) => command.search_terms(),
            Self::Link => "link url hyperlink insert",
            Self::Formula => "formula math latex equation insert",
            Self::Image => "image picture photo insert",
        }
    }
}

#[derive(Clone, Debug)]
struct EmojiCompleterState {
    query: EmojiQuery,
    selected: usize,
}

const EMOJI_PALETTE_LIMIT: usize = 36;

#[derive(Clone, Debug)]
struct BlockMenuState {
    owner: (DocumentInstanceId, u64),
    order: std::cell::OnceCell<Vec<BlockMenuItem>>,
    source_expanded: bool,
    quoted_table: bool,
    target: BlockTarget,
    from_grip: bool,
    editing_context: Option<EditorContextTarget>,
    scroll: ScrollHandle,
    selection_copy: Option<Range<usize>>,
    selection_format: Option<VisualSelectionFormatTarget>,
    is_image: bool,
    is_table: bool,
    can_equalize_table_columns: bool,
    can_wrap_table: bool,
    is_fenced_code: bool,
    image_object_selected: bool,
    anchor: Point<Pixels>,
    root_selected: usize,
    submenu_selected: usize,
    submenu_focused: bool,
    suppressed_hover: Option<BlockContextSubmenu>,
    keyboard_navigation: bool,
    pointer_position: Option<Point<Pixels>>,
    submenu_scroll: ScrollHandle,
    geometry: Rc<RefCell<BlockMenuGeometry>>,
    context: BlockMenuContext,
    insertion_range: Option<Range<usize>>,
    empty_paragraph_offset: Option<usize>,
    table_context: Option<VisualTableContext>,
    submenu: Option<BlockContextSubmenu>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockContextSubmenu {
    Object,
    Convert,
    TableRows,
    TableColumns,
    Insertion,
    ImageScale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockMenuContext {
    Code,
    Diagram,
    Math,
    Paragraph,
    Heading(u8),
    Table,
    Image,
    Block,
}

#[derive(Default, Debug)]
struct BlockMenuGeometry {
    root: Option<Bounds<Pixels>>,
    child: Option<(BlockContextSubmenu, Bounds<Pixels>)>,
    parents: Vec<(BlockContextSubmenu, Bounds<Pixels>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct VisualTableContext {
    row: VisualTableAxisTarget,
    column: VisualTableAxisTarget,
    alignment: TableAlignment,
}

/// Row/column menu opened from a Visual Edit table grip. `alignment` is the
/// targeted column's alignment when the menu opened (Default for rows).
#[derive(Clone, Copy, Debug, PartialEq)]
struct VisualTableMenuState {
    target: VisualTableAxisTarget,
    anchor: Point<Pixels>,
    alignment: TableAlignment,
}

/// An exact non-empty text selection that can safely receive one of the
/// Visual Edit inline-format commands from a contextual menu.
#[derive(Clone, Debug, PartialEq, Eq)]
struct VisualSelectionFormatTarget {
    document_instance: DocumentInstanceId,
    document_version: u64,
    range: Range<usize>,
    block_id: VisualBlockId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionFormatAction {
    Bold,
    Italic,
    InlineCode,
    Strikethrough,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockMenuGroup {
    GripInsert,
    GripActions,
    Below,
    Clipboard,
    BlockClipboard,
    Selection,
    Transforms,
    InsertBlocks,
    InsertCallouts,
    Insertion,
    CodeBlock,
    Operations,
    TableRows,
    TableColumns,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockMenuItem {
    ToggleSource,
    CopySelection,
    CutSelection,
    DeleteSelection,
    SelectAll,
    CopyBlock,
    CutBlock,
    Paste,
    AddBelow,
    AddDividerBelow,
    AddTableBelow,
    SelectionFormat(SelectionFormatAction),
    Insert(SlashPaletteCommand),
    InsertDisplayMath,
    InsertCallout(AlertKind),
    Transform(BlockTransform),
    Submenu(BlockContextSubmenu),
    TableRow(VisualTableMenuItem),
    TableColumn(VisualTableMenuItem),
    EqualizeTableColumns,
    CodeBlockFormat,
    ImageWidth(u8),
    ImageAlignment(ImageAlignment),
    ImageProperties,
    ImageReplace,
    ImageSaveLocal,
    ImageUpload,
    Duplicate,
    MoveUp,
    MoveDown,
    Delete,
}

const BLOCK_MENU_SELECTION_FORMAT_ITEMS: [BlockMenuItem; 5] = [
    BlockMenuItem::SelectionFormat(SelectionFormatAction::Bold),
    BlockMenuItem::SelectionFormat(SelectionFormatAction::Italic),
    BlockMenuItem::SelectionFormat(SelectionFormatAction::InlineCode),
    BlockMenuItem::SelectionFormat(SelectionFormatAction::Strikethrough),
    BlockMenuItem::SelectionFormat(SelectionFormatAction::Link),
];

const BLOCK_MENU_TEXT_ITEMS: [BlockMenuItem; 6] = [
    BlockMenuItem::Transform(BlockTransform::Text),
    BlockMenuItem::Transform(BlockTransform::Heading(1)),
    BlockMenuItem::Transform(BlockTransform::Heading(2)),
    BlockMenuItem::Transform(BlockTransform::Heading(3)),
    BlockMenuItem::Transform(BlockTransform::Heading(4)),
    BlockMenuItem::Transform(BlockTransform::Heading(5)),
];

const BLOCK_MENU_LIST_ITEMS: [BlockMenuItem; 3] = [
    BlockMenuItem::Transform(BlockTransform::BulletedList),
    BlockMenuItem::Transform(BlockTransform::NumberedList),
    BlockMenuItem::Transform(BlockTransform::TaskList),
];

const BLOCK_MENU_IMAGE_WIDTH_ITEMS: [BlockMenuItem; 4] = [
    BlockMenuItem::ImageWidth(25),
    BlockMenuItem::ImageWidth(50),
    BlockMenuItem::ImageWidth(75),
    BlockMenuItem::ImageWidth(100),
];

const BLOCK_MENU_IMAGE_ALIGNMENT_ITEMS: [BlockMenuItem; 3] = [
    BlockMenuItem::ImageAlignment(ImageAlignment::Left),
    BlockMenuItem::ImageAlignment(ImageAlignment::Center),
    BlockMenuItem::ImageAlignment(ImageAlignment::Right),
];

const BLOCK_MENU_IMAGE_ACTIONS: [BlockMenuItem; 4] = [
    BlockMenuItem::ImageProperties,
    BlockMenuItem::ImageReplace,
    BlockMenuItem::ImageSaveLocal,
    BlockMenuItem::ImageUpload,
];

const BLOCK_MENU_OPERATIONS: [BlockMenuItem; 7] = [
    BlockMenuItem::CopyBlock,
    BlockMenuItem::CutBlock,
    BlockMenuItem::Paste,
    BlockMenuItem::Duplicate,
    BlockMenuItem::MoveUp,
    BlockMenuItem::MoveDown,
    BlockMenuItem::AddBelow,
];

impl BlockMenuState {
    fn is_table_block_menu(&self) -> bool {
        self.is_table && self.editing_context.is_none()
    }

    fn special(&self) -> bool {
        matches!(
            self.context,
            BlockMenuContext::Code | BlockMenuContext::Math | BlockMenuContext::Diagram
        )
    }

    fn selection_present(&self) -> bool {
        self.editing_context
            .as_ref()
            .is_some_and(|t| !t.selection.is_empty() || t.structured.is_some())
    }

    fn root_items(&self) -> Vec<BlockMenuItem> {
        self.order.get_or_init(|| self.compose_root()).clone()
    }

    fn compose_root(&self) -> Vec<BlockMenuItem> {
        let mut items = Vec::new();
        if let Some(context) = &self.editing_context {
            if self.selection_present() {
                items.extend([BlockMenuItem::CopySelection, BlockMenuItem::CutSelection]);
            }
            items.extend([BlockMenuItem::Paste, BlockMenuItem::SelectAll]);
            if self.selection_format.is_some() {
                items.extend(BLOCK_MENU_SELECTION_FORMAT_ITEMS);
            } else if context.link_range.is_some() {
                items.push(BlockMenuItem::SelectionFormat(SelectionFormatAction::Link));
            }
            if self.selection_present() && !self.image_object_selected {
                items.push(BlockMenuItem::DeleteSelection);
            }
            if self.is_image {
                items.push(BlockMenuItem::ImageProperties);
                items.push(BlockMenuItem::Submenu(BlockContextSubmenu::ImageScale));
                items.extend(BLOCK_MENU_IMAGE_ALIGNMENT_ITEMS);
                items.extend([
                    BlockMenuItem::ImageReplace,
                    BlockMenuItem::ImageSaveLocal,
                    BlockMenuItem::ImageUpload,
                ]);
                if !self.image_object_selected {
                    items.extend([BlockMenuItem::CopyBlock, BlockMenuItem::CutBlock]);
                }
                items.extend([
                    BlockMenuItem::Duplicate,
                    BlockMenuItem::MoveUp,
                    BlockMenuItem::MoveDown,
                    BlockMenuItem::Delete,
                ]);
            } else if self.is_table {
                items.extend([
                    BlockMenuItem::Submenu(BlockContextSubmenu::TableRows),
                    BlockMenuItem::Submenu(BlockContextSubmenu::TableColumns),
                    BlockMenuItem::CopyBlock,
                    BlockMenuItem::Duplicate,
                    BlockMenuItem::MoveUp,
                    BlockMenuItem::MoveDown,
                    BlockMenuItem::Delete,
                ]);
            } else {
                if self.is_fenced_code && !self.special() {
                    items.push(BlockMenuItem::CodeBlockFormat);
                }
                items.push(BlockMenuItem::Submenu(BlockContextSubmenu::Object));
                items.push(BlockMenuItem::Submenu(BlockContextSubmenu::Insertion));
            }
            return items;
        }
        if self.is_table_block_menu() {
            items.extend([
                BlockMenuItem::CopyBlock,
                BlockMenuItem::CutBlock,
                BlockMenuItem::Duplicate,
                BlockMenuItem::MoveUp,
                BlockMenuItem::MoveDown,
            ]);
            items.extend(
                self.can_equalize_table_columns
                    .then_some(BlockMenuItem::EqualizeTableColumns),
            );
            items.extend(
                self.can_wrap_table
                    .then_some(BlockMenuItem::Transform(BlockTransform::Quote)),
            );
            items.extend([
                BlockMenuItem::Submenu(BlockContextSubmenu::Insertion),
                BlockMenuItem::Delete,
            ]);
            return items;
        }
        if self.selection_copy.is_some() {
            items.push(BlockMenuItem::CopySelection);
        }
        if self.selection_format.is_some() {
            items.extend(
                BLOCK_MENU_SELECTION_FORMAT_ITEMS
                    .into_iter()
                    .filter(|item| {
                        self.is_image
                            || *item != BlockMenuItem::SelectionFormat(SelectionFormatAction::Link)
                    }),
            );
        }
        if self.is_image {
            items.extend(BLOCK_MENU_IMAGE_WIDTH_ITEMS);
            items.extend(BLOCK_MENU_IMAGE_ALIGNMENT_ITEMS);
            items.extend(BLOCK_MENU_IMAGE_ACTIONS);
        } else if self.special() {
            if matches!(
                self.context,
                BlockMenuContext::Diagram | BlockMenuContext::Math
            ) {
                items.push(BlockMenuItem::ToggleSource);
            }
            if self.is_fenced_code {
                items.push(BlockMenuItem::CodeBlockFormat);
            }
            items.push(BlockMenuItem::Submenu(BlockContextSubmenu::Convert));
        } else {
            items.extend(BLOCK_MENU_TEXT_ITEMS);
            if self.from_grip {
                items.push(BlockMenuItem::Transform(BlockTransform::Heading(6)));
            }
            items.extend(BLOCK_MENU_LIST_ITEMS);
            items.extend([
                BlockMenuItem::Transform(BlockTransform::Quote),
                BlockMenuItem::Transform(BlockTransform::CodeBlock),
                BlockMenuItem::Insert(SlashPaletteCommand::Link),
                BlockMenuItem::Insert(SlashPaletteCommand::Formula),
                BlockMenuItem::Insert(SlashPaletteCommand::Image),
            ]);
        }
        items.extend(BLOCK_MENU_OPERATIONS);
        if !self.is_image {
            items.extend([BlockMenuItem::AddDividerBelow, BlockMenuItem::AddTableBelow]);
        }
        items.push(BlockMenuItem::Delete);
        items
    }

    fn submenu_items(&self, page: BlockContextSubmenu) -> Vec<BlockMenuItem> {
        let mut items = Vec::new();
        match page {
            BlockContextSubmenu::Object | BlockContextSubmenu::Convert => {
                if page == BlockContextSubmenu::Object && self.special() {
                    if self.context != BlockMenuContext::Code {
                        items.push(BlockMenuItem::ToggleSource);
                    }
                    if self.is_fenced_code {
                        items.push(BlockMenuItem::CodeBlockFormat);
                    }
                }
                items.extend(BLOCK_MENU_TEXT_ITEMS);
                if self.from_grip {
                    items.push(BlockMenuItem::Transform(BlockTransform::Heading(6)));
                }
                items.extend(BLOCK_MENU_LIST_ITEMS);
                items.extend([
                    BlockMenuItem::Transform(BlockTransform::Quote),
                    BlockMenuItem::Transform(BlockTransform::CodeBlock),
                ]);
                if page == BlockContextSubmenu::Object {
                    items.extend([
                        BlockMenuItem::CopyBlock,
                        BlockMenuItem::CutBlock,
                        BlockMenuItem::Duplicate,
                        BlockMenuItem::MoveUp,
                        BlockMenuItem::MoveDown,
                        BlockMenuItem::AddBelow,
                        BlockMenuItem::AddDividerBelow,
                        BlockMenuItem::AddTableBelow,
                        BlockMenuItem::Delete,
                    ]);
                }
            }
            BlockContextSubmenu::TableRows | BlockContextSubmenu::TableColumns => {
                if let Some(table) = self.table_context {
                    let rows = page == BlockContextSubmenu::TableRows;
                    let axis = if rows {
                        table.row.axis
                    } else {
                        table.column.axis
                    };
                    items.extend(visual_table_menu_items(axis).iter().copied().map(|item| {
                        if rows {
                            BlockMenuItem::TableRow(item)
                        } else {
                            BlockMenuItem::TableColumn(item)
                        }
                    }));
                }
            }
            BlockContextSubmenu::Insertion => {
                items.extend(
                    SlashCommand::ALL
                        .into_iter()
                        .filter(|command| *command != SlashCommand::Heading(6))
                        .map(|command| BlockMenuItem::Insert(SlashPaletteCommand::Block(command))),
                );
                items.extend(
                    [
                        AlertKind::Note,
                        AlertKind::Tip,
                        AlertKind::Important,
                        AlertKind::Warning,
                        AlertKind::Caution,
                    ]
                    .map(BlockMenuItem::InsertCallout),
                );
                items.extend([
                    BlockMenuItem::Insert(SlashPaletteCommand::Link),
                    if self.is_table_block_menu() {
                        BlockMenuItem::Insert(SlashPaletteCommand::Formula)
                    } else {
                        BlockMenuItem::InsertDisplayMath
                    },
                    BlockMenuItem::Insert(SlashPaletteCommand::Image),
                ]);
            }
            BlockContextSubmenu::ImageScale => {
                items.extend([25, 33, 50, 67, 75, 80, 100].map(BlockMenuItem::ImageWidth));
            }
        }
        items
    }

    fn visible_items(&self) -> Vec<BlockMenuItem> {
        if self.submenu_focused
            && let Some(page) = self.submenu
        {
            self.submenu_items(page)
        } else {
            self.root_items()
        }
    }

    fn offers(&self, item: BlockMenuItem) -> bool {
        self.root_items().contains(&item)
            || self
                .submenu
                .is_some_and(|page| self.submenu_items(page).contains(&item))
    }

    fn selected_index(&self) -> usize {
        if self.submenu_focused {
            self.submenu_selected
        } else {
            self.root_selected
        }
    }

    fn item_group(&self, item: BlockMenuItem) -> BlockMenuGroup {
        // One row model drives both paint and keyboard scrolling. Keep indices
        // and special object menus unchanged when compacting a prose grip.
        if self.from_grip && !self.is_image && !self.is_table && !self.special() {
            match item {
                BlockMenuItem::Insert(
                    SlashPaletteCommand::Link
                    | SlashPaletteCommand::Formula
                    | SlashPaletteCommand::Image,
                ) => return BlockMenuGroup::GripInsert,
                BlockMenuItem::CopyBlock
                | BlockMenuItem::CutBlock
                | BlockMenuItem::Paste
                | BlockMenuItem::Duplicate
                | BlockMenuItem::MoveUp
                | BlockMenuItem::MoveDown => return BlockMenuGroup::GripActions,
                _ => {}
            }
        }
        match item {
            BlockMenuItem::CopyBlock | BlockMenuItem::CutBlock
                if self.is_image || (self.is_table && self.editing_context.is_some()) =>
            {
                BlockMenuGroup::Operations
            }
            BlockMenuItem::Transform(BlockTransform::Quote) if self.is_table_block_menu() => {
                BlockMenuGroup::Insertion
            }
            _ => item.group(),
        }
    }

    fn sections_for(
        &self,
        items: Vec<BlockMenuItem>,
    ) -> Vec<(BlockMenuGroup, Vec<(usize, BlockMenuItem)>)> {
        let mut sections: Vec<(BlockMenuGroup, Vec<(usize, BlockMenuItem)>)> = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            let group = self.item_group(item);
            if sections.last().is_none_or(|(last, _)| *last != group) {
                sections.push((group, Vec::new()));
            }
            sections.last_mut().unwrap().1.push((index, item));
        }
        sections
    }

    fn rows_for(
        &self,
        page: Option<BlockContextSubmenu>,
    ) -> Vec<(bool, Vec<(usize, BlockMenuItem)>)> {
        let items = page.map_or_else(|| self.root_items(), |page| self.submenu_items(page));
        self.sections_for(items)
            .into_iter()
            .enumerate()
            .flat_map(|(section, (group, items))| {
                let columns = if group.is_compact() && page != Some(BlockContextSubmenu::ImageScale)
                {
                    if group == BlockMenuGroup::Transforms && self.from_grip && !self.is_image {
                        7
                    } else {
                        6
                    }
                } else {
                    1
                };
                items
                    .chunks(columns)
                    .enumerate()
                    .map(|(row, cells)| (section > 0 && row == 0, cells.to_vec()))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn scroll_selection_into_view(&self) {
        let page = self.submenu.filter(|_| self.submenu_focused);
        if let Some(row) = self.rows_for(page).iter().position(|(_, items)| {
            items
                .iter()
                .any(|(index, _)| *index == self.selected_index())
        }) {
            let scroll = if page.is_some() {
                &self.submenu_scroll
            } else {
                &self.scroll
            };
            scroll.scroll_to_item(row + 1);
        }
    }
}

impl BlockMenuItem {
    fn group(self) -> BlockMenuGroup {
        match self {
            Self::CopySelection | Self::CutSelection | Self::Paste | Self::SelectAll => {
                BlockMenuGroup::Clipboard
            }
            Self::CopyBlock | Self::CutBlock => BlockMenuGroup::BlockClipboard,
            Self::SelectionFormat(_) => BlockMenuGroup::Selection,
            Self::Insert(SlashPaletteCommand::Block(command)) if command != SlashCommand::Table => {
                BlockMenuGroup::InsertBlocks
            }
            Self::InsertCallout(_) => BlockMenuGroup::InsertCallouts,
            Self::Transform(BlockTransform::Table)
            | Self::Insert(_)
            | Self::InsertDisplayMath
            | Self::EqualizeTableColumns
            | Self::ImageProperties
            | Self::ImageReplace
            | Self::ImageSaveLocal
            | Self::ImageUpload => BlockMenuGroup::Insertion,
            Self::Transform(_) | Self::ImageWidth(_) | Self::ImageAlignment(_) => {
                BlockMenuGroup::Transforms
            }
            Self::Delete | Self::DeleteSelection => BlockMenuGroup::Delete,
            Self::AddBelow | Self::AddDividerBelow | Self::AddTableBelow => BlockMenuGroup::Below,
            Self::TableRow(_) => BlockMenuGroup::TableRows,
            Self::CodeBlockFormat => BlockMenuGroup::CodeBlock,
            Self::TableColumn(_) => BlockMenuGroup::TableColumns,
            Self::Submenu(_) => BlockMenuGroup::TableRows,
            _ => BlockMenuGroup::Operations,
        }
    }
}

impl BlockMenuGroup {
    fn is_compact(self) -> bool {
        matches!(
            self,
            BlockMenuGroup::Below
                | BlockMenuGroup::GripInsert
                | BlockMenuGroup::GripActions
                | BlockMenuGroup::Selection
                | BlockMenuGroup::Transforms
                | BlockMenuGroup::InsertBlocks
                | BlockMenuGroup::InsertCallouts
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BlockMenuPresentation {
    current: Option<BlockTransform>,
    list_styles_only: bool,
    is_image: bool,
    image: Option<ImagePresentation>,
    can_duplicate_or_delete: bool,
    can_move_up: bool,
    can_move_down: bool,
    can_insert_inline: bool,
    can_insert_block: bool,
    is_empty_paragraph: bool,
    editing_context: bool,
    can_edit_selection: bool,
    can_paste: bool,
    can_format_code: bool,
    can_equalize_table_columns: bool,
    table_context: Option<VisualTableContext>,
}

impl BlockMenuPresentation {
    fn item_enabled(self, item: BlockMenuItem) -> bool {
        match item {
            BlockMenuItem::CopySelection
            | BlockMenuItem::CutSelection
            | BlockMenuItem::DeleteSelection => self.can_edit_selection,
            BlockMenuItem::ToggleSource | BlockMenuItem::SelectAll => true,
            BlockMenuItem::Submenu(BlockContextSubmenu::ImageScale) => self.image.is_some(),
            BlockMenuItem::Submenu(
                BlockContextSubmenu::TableRows | BlockContextSubmenu::TableColumns,
            ) => self.table_context.is_some(),
            BlockMenuItem::Submenu(_) => true,
            BlockMenuItem::Paste => self.can_paste,
            BlockMenuItem::Insert(SlashPaletteCommand::Block(_))
            | BlockMenuItem::InsertDisplayMath
            | BlockMenuItem::InsertCallout(_)
            | BlockMenuItem::AddDividerBelow
            | BlockMenuItem::AddTableBelow => self.can_insert_block,
            BlockMenuItem::Insert(_) => self.can_insert_inline,
            BlockMenuItem::MoveUp => self.can_move_up,
            BlockMenuItem::MoveDown => self.can_move_down,
            BlockMenuItem::Duplicate
            | BlockMenuItem::Delete
            | BlockMenuItem::CopyBlock
            | BlockMenuItem::CutBlock
            | BlockMenuItem::AddBelow => self.can_duplicate_or_delete,
            BlockMenuItem::ImageWidth(_) | BlockMenuItem::ImageAlignment(_) => self.image.is_some(),
            BlockMenuItem::ImageProperties
            | BlockMenuItem::ImageReplace
            | BlockMenuItem::ImageSaveLocal
            | BlockMenuItem::ImageUpload => self.is_image,
            BlockMenuItem::SelectionFormat(_) => {
                self.editing_context || self.current.is_some() || self.is_image
            }
            BlockMenuItem::Transform(transform) => {
                (self.current.is_some() || self.is_image)
                    && (!self.list_styles_only || transform.is_list_style())
            }
            BlockMenuItem::TableRow(item) => self.table_context.is_some_and(|table| {
                visual_table_menu_item_edit(table.row, item, table.alignment).is_some()
            }),
            BlockMenuItem::CodeBlockFormat => self.can_format_code,
            BlockMenuItem::EqualizeTableColumns => self.can_equalize_table_columns,
            BlockMenuItem::TableColumn(item) => self.table_context.is_some_and(|table| {
                visual_table_menu_item_edit(table.column, item, table.alignment).is_some()
            }),
        }
    }
}

fn slash_command_label(language: Language, command: SlashPaletteCommand) -> String {
    let command = match command {
        SlashPaletteCommand::Link => return t(language, Msg::ItemLink).to_string(),
        SlashPaletteCommand::Formula => {
            return t(language, Msg::VisualInlineFormulaLabel).to_string();
        }
        SlashPaletteCommand::Image => return t(language, Msg::ItemImage).to_string(),
        SlashPaletteCommand::Block(command) => command,
    };
    match command {
        SlashCommand::Text => p1_t(language, P1Msg::TextBlock).to_string(),
        SlashCommand::Heading(level) => {
            p1_tf(language, P1Msg::Heading, &[&level.clamp(1, 6).to_string()])
        }
        SlashCommand::BulletedList => p1_t(language, P1Msg::BulletedList).to_string(),
        SlashCommand::NumberedList => p1_t(language, P1Msg::NumberedList).to_string(),
        SlashCommand::TaskList => p1_t(language, P1Msg::TaskList).to_string(),
        SlashCommand::Quote => p1_t(language, P1Msg::Quote).to_string(),
        SlashCommand::CodeBlock => p1_t(language, P1Msg::CodeBlock).to_string(),
        SlashCommand::Divider => p1_t(language, P1Msg::Divider).to_string(),
        SlashCommand::Table => p1_t(language, P1Msg::Table).to_string(),
    }
}

fn localized_slash_commands(language: Language, query: &str) -> Vec<SlashPaletteCommand> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return SlashPaletteCommand::ALL.to_vec();
    }
    SlashPaletteCommand::ALL
        .into_iter()
        .filter(|command| {
            command.search_terms().contains(&needle)
                || slash_command_label(language, *command)
                    .to_lowercase()
                    .contains(&needle)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppTheme {
    Paper,
    Ink,
    Solar,
    Forest,
    Rose,
    Graphite,
}

impl AppTheme {
    const ALL: [Self; 6] = [
        Self::Paper,
        Self::Ink,
        Self::Solar,
        Self::Forest,
        Self::Rose,
        Self::Graphite,
    ];

    #[cfg(test)]
    fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|theme| *theme == self)
            .unwrap_or_default();
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Paper => "Paper",
            Self::Ink => "Ink",
            Self::Solar => "Solar",
            Self::Forest => "Forest",
            Self::Rose => "Rose",
            Self::Graphite => "Graphite",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|theme| theme.name().eq_ignore_ascii_case(name.trim()))
    }
}

#[derive(Clone, Copy)]
struct ThemePalette {
    app_bg: Rgba,
    panel_bg: Rgba,
    surface_bg: Rgba,
    text: Rgba,
    muted: Rgba,
    border: Rgba,
    active_bg: Rgba,
    active_text: Rgba,
    input_selection: Rgba,
    search_match: Rgba,
    search_current: Rgba,
    invalid: Rgba,
    table_header_bg: Rgba,
    table_body_bg: Rgba,
    control_border: Rgba,
    table_selected_bg: Rgba,
    table_drop_target_bg: Rgba,
    control_bg: Rgba,
    control_hover_bg: Rgba,
    control_text: Rgba,
    control_hover_text: Rgba,
    destructive_text: Rgba,
}

impl ThemePalette {
    fn controls(self) -> crate::ui::control::Colors {
        let surface = rgb(0xffffff).blend(self.app_bg).blend(self.panel_bg);
        let backdrop = rgba_luminance(surface);
        let fallback = if backdrop > 0.179 {
            rgb(0)
        } else {
            rgb(0xffffff)
        };
        let legible = |color: Rgba, min: f32| {
            let actual = surface.blend(color);
            let light = rgba_luminance(actual);
            if (light.max(backdrop) + 0.05) / (light.min(backdrop) + 0.05) >= min {
                actual
            } else {
                fallback
            }
        };
        markion_ui::Palette {
            surface,
            hover: surface.blend(self.control_hover_bg),
            pressed: self.active_bg,
            text: legible(self.text, 4.5),
            disabled: legible(self.muted, 3.),
            accent: self.active_text,
            selection: self.active_bg,
            focus: legible(self.active_text, 3.),
            danger: legible(self.destructive_text, 4.5),
            edge: self.border,
        }
    }
}

fn rgba_luminance(color: Rgba) -> f32 {
    fn linear(channel: f32) -> f32 {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let la = rgba_luminance(a);
    let lb = rgba_luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn mix_rgba(a: Rgba, b: Rgba, weight_b: f32) -> Rgba {
    let wb = weight_b.clamp(0.0, 1.0);
    let wa = 1.0 - wb;
    Rgba {
        r: (a.r * wa + b.r * wb).clamp(0.0, 1.0),
        g: (a.g * wa + b.g * wb).clamp(0.0, 1.0),
        b: (a.b * wa + b.b * wb).clamp(0.0, 1.0),
        a: 1.0,
    }
}

fn rgb_distance(a: Rgba, b: Rgba) -> f32 {
    let dr = a.r - b.r;
    let dg = a.g - b.g;
    let db = a.b - b.b;
    (dr * dr + dg * dg + db * db).sqrt()
}

fn is_valid_surface_for_polarity(bg: Rgba, text: Rgba, is_dark: bool) -> bool {
    let lum = rgba_luminance(bg);
    contrast_ratio(bg, text) >= 4.5 && if is_dark { lum < 0.45 } else { lum > 0.45 }
}

fn resolve_destructive_text(backgrounds: [Rgba; 3], is_dark: bool) -> Rgba {
    let (red, extreme) = if is_dark {
        (rgb(0xf87171), rgb(0xffffff))
    } else {
        (rgb(0xdc2626), rgb(0x000000))
    };
    if backgrounds
        .into_iter()
        .all(|bg| contrast_ratio(red, bg) >= 4.5)
    {
        red
    } else {
        mix_rgba(red, extreme, 0.40)
    }
}

fn theme_palette_from_definition(theme: &ThemeDefinition) -> ThemePalette {
    let colors = theme.colors;
    let is_dark = theme.is_dark;
    let app_bg = rgb(colors.app_bg);
    let panel_bg = rgb(colors.panel_bg);
    let surface_bg = rgb(colors.surface_bg);
    let text = rgb(colors.text);
    let muted = rgb(colors.muted);
    let border = rgb(colors.border);
    let active_bg = rgb(colors.active_bg);
    let active_text = rgb(colors.active_text);

    let black = rgb(0x000000);
    let white = rgb(0xffffff);
    let valid_surface = |bg| is_valid_surface_for_polarity(bg, text, is_dark);
    let table_body_bg = if valid_surface(surface_bg) {
        surface_bg
    } else if valid_surface(app_bg) {
        app_bg
    } else if valid_surface(panel_bg) {
        panel_bg
    } else if is_dark {
        black
    } else {
        white
    };
    let valid_header = |bg| valid_surface(bg) && rgb_distance(bg, table_body_bg) >= 0.025;
    let table_header_bg = if valid_header(panel_bg) {
        panel_bg
    } else if valid_header(app_bg) {
        app_bg
    } else if is_dark {
        mix_rgba(table_body_bg, black, 0.25)
    } else {
        mix_rgba(table_body_bg, text, 0.07)
    };
    let control_border = if (!is_dark || rgba_luminance(border) < 0.45)
        && contrast_ratio(border, table_body_bg) >= 1.12
        && contrast_ratio(border, table_header_bg) >= 1.12
    {
        border
    } else {
        mix_rgba(table_body_bg, text, 0.32)
    };

    let valid_accent = |bg| {
        valid_surface(bg)
            && rgb_distance(bg, table_body_bg) >= 0.055
            && rgb_distance(bg, table_header_bg) >= 0.055
    };
    let table_selected_bg = if valid_accent(active_bg) {
        active_bg
    } else if is_dark {
        // 深色主题以强调文字的色相为基础，降低亮度以保留单元格文字对比度。
        mix_rgba(black, active_text, 0.40)
    } else {
        // 浅色主题加深强调背景，保留 Solarized Light 等主题的暖色。
        mix_rgba(active_bg, black, 0.17)
    };
    let table_drop_target_bg =
        if valid_accent(active_text) && rgb_distance(active_text, table_selected_bg) >= 0.035 {
            active_text
        } else if is_dark {
            mix_rgba(black, active_bg, 0.20)
        } else {
            mix_rgba(table_body_bg, active_text, 0.20)
        };

    let control_bg = if valid_surface(panel_bg) {
        panel_bg
    } else {
        table_header_bg
    };
    let control_hover_bg =
        if valid_surface(active_bg) && rgb_distance(active_bg, control_bg) >= 0.04 {
            active_bg
        } else {
            table_selected_bg
        };
    let control_hover_text = if contrast_ratio(active_text, control_hover_bg) >= 4.5 {
        active_text
    } else {
        text
    };
    let destructive_text =
        resolve_destructive_text([control_bg, control_hover_bg, table_header_bg], is_dark);

    ThemePalette {
        app_bg,
        panel_bg,
        surface_bg,
        text,
        muted,
        border,
        active_bg,
        active_text,
        input_selection: Rgba {
            a: 0.24,
            ..active_bg
        },
        search_match: Rgba {
            a: 0.18,
            ..active_bg
        },
        search_current: Rgba {
            a: 0.46,
            ..active_bg
        },
        invalid: rgb(0xdc2626),
        table_header_bg,
        table_body_bg,
        control_border,
        table_selected_bg,
        table_drop_target_bg,
        control_bg,
        control_hover_bg,
        control_text: text,
        control_hover_text,
        destructive_text,
    }
}

/// Width of the invisible "grab" zone centered on a resize divider. The visual
/// divider is 1px, but a hit target that thin is nearly impossible to grab, so
/// we overlay a wider transparent handle on top of it (mirrors Zed's split view).
const RESIZE_HANDLE_WIDTH: f32 = 8.;
const PANE_OUTER_PADDING: f32 = 0.;
const PANE_INNER_PADDING: f32 = 9.;
const PREVIEW_SCROLLBAR_SAFE_RIGHT_PADDING: f32 =
    PANE_INNER_PADDING + PANE_SCROLLBAR_RESERVED_WIDTH;
const SIDEBAR_COMPACT_PADDING: f32 = 2.5;
const SIDEBAR_TAB_CONTENT_GAP: f32 = 4.;
const OUTLINE_ROW_VERTICAL_PADDING: f32 = 1.;
const OUTLINE_ROW_LINE_HEIGHT: f32 = 17.;
const OUTLINE_ROW_GAP: f32 = 0.;
const OUTLINE_DISCLOSURE_SLOT_SIZE: f32 = 16.;
const OUTLINE_DISCLOSURE_ICON_SIZE: f32 = 12.;
const READ_MODE_PREVIEW_MAX_WIDTH: f32 = 800.;
// Design units for headings, math and line heights predate the reading
// default. Preserve the geometry of every explicitly configured size.
const RENDERED_REFERENCE_SIZE: f32 = 14.;
const PANE_SCROLLBAR_RESERVED_WIDTH: f32 = 15.;
const PANE_SCROLLBAR_HIDDEN_WIDTH: f32 = 3.;
const PANE_SCROLLBAR_IDLE_WIDTH: f32 = 4.;
const PANE_SCROLLBAR_HOVER_WIDTH: f32 = 7.;
#[cfg(test)]
const PANE_SCROLLBAR_THUMB_WIDTH: f32 = PANE_SCROLLBAR_HOVER_WIDTH;
const PANE_SCROLLBAR_HIT_WIDTH: f32 = 14.;
const PANE_SCROLLBAR_RIGHT_INSET: f32 = 3.;
const PANE_SCROLLBAR_MIN_THUMB_HEIGHT: f32 = 32.;
const PANE_SCROLLBAR_EDGE_INSET: f32 = 3.;
/// Nominal line height (px) of the source editor: 1.6x the default font size
/// (14px), so the derived ratio in `DocumentTypographyMetrics` stays 1.6 for
/// every size. Update together with `DEFAULT_EDITOR_FONT_SIZE`. Used both when
/// painting the editor text and by the line-based scroll helpers, so the two
/// stay in sync; the actual per-line height is measured during layout for
/// hit-testing.
const EDITOR_LINE_HEIGHT: f32 = 22.4;
/// Line height (px) of the preview pane. Independent of the editor: the preview
/// scrolls natively via its `ListState`, not by line-index math.
const PREVIEW_LINE_HEIGHT: f32 = 23.;

/// Resolved presentation metrics for one render. Preferences store only the
/// three user-facing values; every dependent metric is derived here so shaping,
/// painting, hit-testing, math rendering, and virtual-list measurement stay in
/// lockstep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DocumentTypographyMetrics {
    pub(super) editor_font_size: f32,
    pub(super) editor_line_height: f32,
    pub(super) rendered_font_size: f32,
    pub(super) preview_row_line_height: f32,
    pub(super) paragraph_line_height: f32,
    pub(super) paragraph_spacing: f32,
    pub(super) line_spacing_scale: f32,
    pub(super) list_line_height: f32,
    pub(super) quote_font_size: f32,
    pub(super) quote_line_height: f32,
    pub(super) source_island_font_size: f32,
    pub(super) source_island_line_height: f32,
    pub(super) code_font_size: f32,
    pub(super) code_line_height: f32,
    pub(super) small_font_size: f32,
    pub(super) table_font_size: f32,
    pub(super) inline_math_font_size: f32,
    pub(super) display_math_font_size: f32,
}

impl DocumentTypographyMetrics {
    /// Derived-only construction (code size follows the reading size); used
    /// by tests. Production code passes an explicit code-size preference via
    /// [`Self::new_with_code_font_size`].
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn new(
        editor_font_size: u16,
        rendered_font_size: u16,
        paragraph_spacing: u16,
    ) -> Self {
        Self::new_with_code_font_size(
            editor_font_size,
            rendered_font_size,
            paragraph_spacing,
            None,
        )
    }

    pub(super) fn new_with_code_font_size(
        editor_font_size: u16,
        rendered_font_size: u16,
        paragraph_spacing: u16,
        code_font_size: Option<u16>,
    ) -> Self {
        Self::new_with_line_spacing(
            editor_font_size,
            rendered_font_size,
            paragraph_spacing,
            code_font_size,
            DEFAULT_LINE_SPACING,
        )
    }

    pub(super) fn new_with_line_spacing(
        editor_font_size: u16,
        rendered_font_size: u16,
        paragraph_spacing: u16,
        code_font_size: Option<u16>,
        line_spacing: u16,
    ) -> Self {
        let editor_font_size = normalize_editor_font_size(editor_font_size as i64) as f32;
        let rendered_font_size = normalize_rendered_font_size(rendered_font_size as i64) as f32;
        let paragraph_spacing = normalize_paragraph_spacing(paragraph_spacing as i64) as f32;
        let line_spacing_scale = f32::from(normalize_line_spacing(line_spacing as i64)) / 100.;
        let rendered_scale = rendered_font_size / RENDERED_REFERENCE_SIZE;
        let code_font_size = match code_font_size {
            Some(size) => normalize_code_font_size(size as i64) as f32,
            None => 12. * rendered_scale,
        };
        let code_line_height = code_font_size * (19. / 12.) * line_spacing_scale;
        Self {
            editor_font_size,
            editor_line_height: editor_font_size
                * (EDITOR_LINE_HEIGHT / DEFAULT_EDITOR_FONT_SIZE as f32)
                * line_spacing_scale,
            rendered_font_size,
            preview_row_line_height: PREVIEW_LINE_HEIGHT * rendered_scale * line_spacing_scale,
            paragraph_line_height: 24. * rendered_scale * line_spacing_scale,
            paragraph_spacing,
            line_spacing_scale,
            list_line_height: 24. * rendered_scale * line_spacing_scale,
            quote_font_size: 16. * rendered_scale,
            quote_line_height: 26. * rendered_scale * line_spacing_scale,
            source_island_font_size: 13. * rendered_scale,
            source_island_line_height: 21. * rendered_scale * line_spacing_scale,
            code_font_size,
            code_line_height,
            small_font_size: 11. * rendered_scale,
            table_font_size: 12. * rendered_scale,
            inline_math_font_size: MATH_INLINE_FONT_SIZE * rendered_scale,
            display_math_font_size: MATH_DISPLAY_FONT_SIZE * rendered_scale,
        }
    }

    pub(super) fn heading_font_size(self, level: u32) -> f32 {
        let default = match level {
            1 => 24.,
            2 => 20.,
            3 => 18.,
            _ => 16.,
        };
        default * (self.rendered_font_size / RENDERED_REFERENCE_SIZE)
    }

    pub(super) fn text_line_height(self, font_size: f32) -> f32 {
        font_size * std::f32::consts::GOLDEN_RATIO * self.line_spacing_scale
    }

    pub(super) fn math_font_size(self, style: MathLayoutStyle) -> f32 {
        match style {
            MathLayoutStyle::Text => self.inline_math_font_size,
            MathLayoutStyle::Display => self.display_math_font_size,
        }
    }
}

/// Resolved font family per document plane (preference over active-theme
/// contribution over built-in default). Precomputed on every change so render
/// code reads a ready value instead of re-deriving per frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ResolvedFontFamilies {
    pub(super) editor: SharedString,
    pub(super) rendered: SharedString,
    pub(super) code: SharedString,
}

/// One document font slot, addressed by the Preferences panel's capture input
/// and the family setter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FontSlot {
    Word,
    Editor,
    Rendered,
    Code,
}

impl FontSlot {
    /// The slot's resolved family.
    pub(super) fn select(self, fonts: &ResolvedFontFamilies) -> &SharedString {
        match self {
            FontSlot::Editor => &fonts.editor,
            FontSlot::Rendered | FontSlot::Word => &fonts.rendered,
            FontSlot::Code => &fonts.code,
        }
    }
}

/// Which document font slot currently has its installed-font selection list
/// open in the Preferences panel. Only one list is open at a time.
pub(super) type FontPicker = FontSlot;

/// The code-slot font with its monospace fallback chain, so code text never
/// degrades to a proportional family when the resolved primary is missing.
pub(super) fn code_slot_font(family: &SharedString) -> Font {
    Font {
        family: family.clone(),
        features: FontFeatures::default(),
        fallbacks: Some(FontFallbacks::from_fonts(vec![
            "Cascadia Code".to_string(),
            "Consolas".to_string(),
            "SFMono-Regular".to_string(),
            "Menlo".to_string(),
            "DejaVu Sans Mono".to_string(),
            "Liberation Mono".to_string(),
            "Noto Sans Mono".to_string(),
        ])),
        weight: FontWeight::default(),
        style: FontStyle::default(),
    }
}

impl MarkionApp {
    pub(super) fn typography_metrics(&self) -> DocumentTypographyMetrics {
        DocumentTypographyMetrics::new_with_line_spacing(
            self.editor_font_size,
            self.rendered_font_size,
            self.paragraph_spacing,
            self.code_font_size,
            self.line_spacing,
        )
    }

    /// Recomputes the resolved per-plane families from the current font
    /// preferences and the active theme. Returns the new values so callers
    /// can detect an actual change and invalidate measurements only then.
    pub(super) fn recompute_resolved_font_families(&mut self) -> ResolvedFontFamilies {
        let theme_fonts = self.active_theme_definition().fonts;
        self.resolved_font_families = ResolvedFontFamilies {
            editor: resolve_font_family(
                self.editor_font_family.as_deref(),
                theme_fonts.editor.as_deref(),
                SYSTEM_UI_FONT_FAMILY,
            )
            .into(),
            rendered: resolve_font_family(
                self.rendered_font_family.as_deref(),
                theme_fonts.rendered.as_deref(),
                SYSTEM_UI_FONT_FAMILY,
            )
            .into(),
            code: resolve_font_family(
                self.code_font_family.as_deref(),
                theme_fonts.code.as_deref(),
                DEFAULT_CODE_FONT_FAMILY,
            )
            .into(),
        };
        self.resolved_font_families.clone()
    }
}
/// Extra vertical margin (px) the preview `list` renders beyond the visible
/// viewport so a fast scroll or drag does not flash blank rows before the
/// newly-revealed blocks are measured. Larger = smoother scroll, more per-frame
/// element construction; ~2 screens' worth of a typical block is plenty.
const PREVIEW_LIST_OVERDRAW: f32 = 800.;
/// How long typing must pause before the preview pane re-parses the document.
/// While keystrokes arrive faster than this, Split/Read renders keep showing the
/// previous blocks (stale by at most a few keystrokes) instead of paying a
/// full-document parse on every key.
const PREVIEW_DEBOUNCE: Duration = Duration::from_millis(80);
/// Upper bound on preview staleness during *continuous* typing: if the last
/// parse is older than this, the next render parses even though the debounce
/// window has not elapsed, so the preview never freezes mid-typing-burst.
const PREVIEW_MAX_STALE: Duration = Duration::from_millis(400);
/// Clamp range for the editor/preview split ratio so neither pane can collapse.
const EDITOR_SPLIT_RATIO_MIN: f32 = markion::EDITOR_SPLIT_RATIO_MIN;
const EDITOR_SPLIT_RATIO_MAX: f32 = markion::EDITOR_SPLIT_RATIO_MAX;
/// Default and clamp range for the sidebar pixel width.
const SIDEBAR_MIN_WIDTH: f32 = markion::SIDEBAR_MIN_WIDTH;
const SIDEBAR_MAX_WIDTH: f32 = markion::SIDEBAR_MAX_WIDTH;
const SIDEBAR_DIVIDER_WIDTH: f32 = 1.;
const DOCUMENT_TAB_BAND_HEIGHT: f32 = 30.;
/// Width bounds for one document tab in the strip. Tabs truncate their title
/// past the max and shrink toward the min as more tabs open; once every tab
/// is at the minimum the strip scrolls instead of shrinking further.
const DOCUMENT_TAB_MAX_WIDTH: f32 = 220.;
const DOCUMENT_TAB_MIN_WIDTH: f32 = 96.;

fn document_tab_band_visible(tab_count: usize) -> bool {
    tab_count > 1
}

fn document_tab_band_height(tab_count: usize) -> f32 {
    if document_tab_band_visible(tab_count) {
        DOCUMENT_TAB_BAND_HEIGHT
    } else {
        0.
    }
}

/// Drag value types used only to key `on_drag` / `on_drag_move` / `on_drop` —
/// they carry no data, they just let each divider's drag be tracked
/// independently (mirrors Zed's `DraggedSplitHandle`).
#[derive(Debug, Clone)]
struct DraggedEditorSplitHandle;

/// Drag payload of the Find / Replace overlay's move grip.
#[derive(Debug, Clone)]
struct DraggedSearchOverlay;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarPane {
    Left,
    RightOutline,
}
#[derive(Debug, Clone)]
struct DraggedTableColumnHandle {
    block_id: VisualBlockId,
    left_column: usize,
    document_version: u64,
    table_offset: usize,
}
#[derive(Debug, Clone)]
struct DraggedImageResizeHandle {
    offset: usize,
    document_version: u64,
}
/// Pointer travel threshold (in logical pixels) before a dual click-and-drag
/// Visual Edit grip enters drag mode instead of completing a click.
const VISUAL_BLOCK_GRIP_DRAG_THRESHOLD: f32 = 6.0;
/// Accumulated scroll-wheel displacement (in logical pixels) required before
/// dismissing an open Visual Edit block/table menu, filtering macOS zero-delta
/// touch phases (`MayBegin`/`Ended`) and tiny residual momentum ticks.
const VISUAL_BLOCK_MENU_SCROLL_DISMISS_THRESHOLD: f32 = 4.0;
/// Maximum age for matching a synchronous platform IME commit immediately
/// preceding a grip `MouseDown` (macOS `NSTextInputContext handleEvent:`).
const RECENT_IME_COMMIT_WINDOW: Duration = Duration::from_millis(250);

#[derive(Clone, Debug)]
struct PendingBlockGripPress {
    document_id: DocumentInstanceId,
    target: BlockTarget,
    down_position: Point<Pixels>,
}

#[derive(Clone, Copy, Debug)]
struct RecentImeCommit {
    document: (DocumentInstanceId, u64),
    before_version: u64,
    at: Instant,
}

#[derive(Debug, Clone)]
struct DraggedVisualBlock {
    target: BlockTarget,
}

struct VisualBlockDragPreview {
    label: SharedString,
    background: Hsla,
    foreground: Hsla,
    border: Hsla,
}

impl gpui::Render for VisualBlockDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded_md()
            .shadow_md()
            .border_1()
            .bg(self.background)
            .text_color(self.foreground)
            .border_color(self.border)
            .text_size(px(12.))
            .child(self.label.clone())
    }
}

#[derive(Debug, Clone)]
struct DraggedFileTreeEntry {
    path: PathBuf,
    #[allow(dead_code)]
    kind: FileTreeEntryKind,
}

/// Resolve a hovered tree row to the folder a drop would move into.
/// Folder rows are themselves the destination; file rows use their parent.
fn file_tree_drop_parent_for_target(path: &Path, kind: FileTreeEntryKind) -> PathBuf {
    match kind {
        FileTreeEntryKind::Directory => path.to_path_buf(),
        FileTreeEntryKind::File => path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.to_path_buf()),
    }
}

fn file_tree_drop_into_is_actionable(source: &Path, dest_parent: &Path) -> bool {
    let source = comparable_document_path(source);
    let dest_parent = comparable_document_path(dest_parent);
    if dest_parent == source || dest_parent.starts_with(&source) {
        return false;
    }
    match source.parent() {
        Some(parent) if comparable_document_path(parent) == dest_parent => false,
        _ => true,
    }
}

fn remap_path_after_move(old: &Path, source: &Path, new_source: &Path) -> Option<PathBuf> {
    let old = comparable_document_path(old);
    let source = comparable_document_path(source);
    let new_source = comparable_document_path(new_source);
    if old == source {
        return Some(new_source);
    }
    old.strip_prefix(&source)
        .ok()
        .map(|relative| new_source.join(relative))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PaneScrollTarget {
    Editor,
    Preview,
    /// Visual Edit list overlay. Drag identity only; never a Sync scroll driver.
    Visual,
    /// Preferences panel General tab body. Drag identity only.
    PreferencesGeneral,
    /// Preferences panel Appearance tab body. Drag identity only.
    PreferencesAppearance,
    /// Preferences panel Images tab body. Drag identity only.
    PreferencesImages,
    /// Preferences panel Shortcuts tab category sidebar. Drag identity only.
    PreferencesShortcutCategories,
    /// Preferences panel Shortcuts tab action list. Drag identity only.
    PreferencesShortcutActions,
    /// Preferences panel Export tab body. Drag identity only.
    PreferencesExport,
    /// Preferences panel Editor tab body. Drag identity only.
    PreferencesEditor,
    /// Files sidebar tree list. Drag identity only; never a Sync scroll driver.
    FileTree,
    /// Outline sidebar heading list. Drag identity only; never a Sync scroll driver.
    Outline,
    /// Help → Markdown Reference overlay body. Drag identity only.
    MarkdownReference,
    /// Help → Examples and Templates gallery. Drag identity only.
    ExamplesGallery,
}

/// Identity of a selectable plain-text run inside one preview list item.
/// Decorative chrome (list markers, code line numbers, table buttons) is never
/// a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewTextRunId {
    Body,
    /// Text of the n-th nested child block inside a blockquote.
    QuoteChild(usize),
    QuoteTableCell {
        child: usize,
        row: usize,
        col: usize,
    },
    CodeBody,
    CodeLine(usize),
    MathLatex,
    HtmlText,
    TableCell {
        row: usize,
        col: usize,
    },
}

impl PreviewTextRunId {
    /// Stable document order of runs within a single preview block.
    fn rank(self) -> (u8, usize, usize, usize) {
        match self {
            Self::Body => (0, 0, 0, 0),
            Self::QuoteChild(i) => (0, 1 + i, 0, 0),
            Self::QuoteTableCell { child, row, col } => (0, 1 + child, row, col),
            Self::CodeBody => (1, 0, 0, 0),
            Self::CodeLine(i) => (2, i, 0, 0),
            Self::MathLatex => (3, 0, 0, 0),
            Self::HtmlText => (4, 0, 0, 0),
            Self::TableCell { row, col } => (5, row, col, 0),
        }
    }
}

/// A caret into preview textual content (block + run + UTF-8 byte offset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PreviewCaret {
    block_index: usize,
    run_id: PreviewTextRunId,
    offset: usize,
}

impl PreviewCaret {
    fn cmp_doc_order(self, other: Self) -> std::cmp::Ordering {
        (self.block_index, self.run_id.rank(), self.offset).cmp(&(
            other.block_index,
            other.run_id.rank(),
            other.offset,
        ))
    }
}

/// App-owned free-range preview selection. `anchor` is where the drag started;
/// `head` is the current end. Ordered endpoints are derived for highlight/copy.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PreviewSelection {
    anchor: PreviewCaret,
    head: PreviewCaret,
}

impl PreviewSelection {
    fn ordered_carets(&self) -> (PreviewCaret, PreviewCaret) {
        if self.anchor.cmp_doc_order(self.head) == std::cmp::Ordering::Greater {
            (self.head, self.anchor)
        } else {
            (self.anchor, self.head)
        }
    }

    fn is_empty_carets(&self) -> bool {
        self.anchor == self.head
    }
}

/// Right-click menu for the preview pane (mirrors [`FileTreeContextMenu`]).
#[derive(Debug, Clone)]
struct PreviewContextMenu {
    owner: (DocumentInstanceId, u64),
    selection: Option<PreviewSelection>,
    mode: ViewMode,
    here: Option<usize>,
    position: Point<Pixels>,
    link_url: Option<String>,
}

#[derive(Debug, Clone)]
struct EditorContextMenu {
    owner: (DocumentInstanceId, u64),
    mode: ViewMode,
    position: Point<Pixels>,
    selection: Range<usize>,
}

/// Immutable document selection captured by the ordinary Visual editing menu.
#[derive(Debug, Clone)]
struct EditorContextTarget {
    document: (DocumentInstanceId, u64),
    selection: Range<usize>,
    structured: Option<markion::selection::SelectionState>,
    edit_range: Option<Range<usize>>,
    link_range: Option<Range<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorContextAction {
    Cut,
    Copy,
    Paste,
    SelectAll,
    FormatCodeBlock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewContextAction {
    CopyPlain,
    CopyMarkdown,
    CopyHtml,
    SelectAll,
    CopyLinkAddress,
}

/// Right-click menu for a workspace tab-bar item (mirrors
/// [`FileTreeContextMenu`]). Actions use switch-then-operate semantics: the
/// clicked tab becomes active before the action runs.
#[derive(Debug, Clone)]
struct TabContextMenu {
    target: TabContextTarget,
    position: Point<Pixels>,
}

/// Identity snapshot of the tab a context menu targets, captured when the
/// menu opens. The menu can stay open across tab mutations, so the stored
/// index is re-validated against this identity at dispatch time; a mismatch
/// cancels the action instead of operating on whatever tab now sits at the
/// index. `recovery_id` is globally unique per document tab state and
/// survives renames, distinguishing untitled tabs that share `path: None`.
#[derive(Debug, Clone, PartialEq)]
struct TabContextTarget {
    index: usize,
    path: Option<PathBuf>,
    recovery_id: Option<u64>,
}

impl TabContextTarget {
    fn capture(index: usize, tab: &EditorTab) -> Self {
        Self {
            index,
            path: tab.path().map(Path::to_path_buf),
            recovery_id: tab.document_tab().map(|tab| tab.recovery_id),
        }
    }

    /// True when `tab` is still the tab this target was captured from.
    fn matches(&self, tab: &EditorTab) -> bool {
        if tab.path() != self.path.as_deref() {
            return false;
        }
        match (tab.document_tab(), self.recovery_id) {
            (Some(state), Some(id)) => state.recovery_id == id,
            (None, None) => true,
            _ => false,
        }
    }

    /// Like [`Self::matches`], but follows a document across Save As (path
    /// changes, `recovery_id` does not).
    fn matches_document_identity(&self, tab: &EditorTab) -> bool {
        match (tab.document_tab(), self.recovery_id) {
            (Some(state), Some(id)) => state.recovery_id == id,
            _ => self.matches(tab),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnsavedChoice {
    Save,
    Discard,
    Cancel,
}

impl UnsavedChoice {
    fn from_prompt(answer: Option<usize>) -> Self {
        match answer {
            Some(0) => Self::Save,
            Some(1) => Self::Discard,
            _ => Self::Cancel,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnsavedExitKind {
    MenuQuit,
    WindowClose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamedSave {
    Saved,
    Untitled,
    Conflict,
    Deferred,
    Failed,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TabContextAction {
    CloseTab,
    CloseOthers,
    CloseToTheRight,
    Rename,
    CopyPath,
    RevealInFileManager,
    VersionHistory,
}

/// Menu items in display order; each inner slice becomes one group separated
/// by a hairline. Grouping lives outside the action enum so the enum stays a
/// pure dispatcher vocabulary.
const TAB_CONTEXT_ACTION_GROUPS: &[&[TabContextAction]] = &[
    &[
        TabContextAction::CloseTab,
        TabContextAction::CloseOthers,
        TabContextAction::CloseToTheRight,
    ],
    &[
        TabContextAction::VersionHistory,
        TabContextAction::Rename,
        TabContextAction::CopyPath,
        TabContextAction::RevealInFileManager,
    ],
];

/// Tabs inside the Preferences panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum PreferencesTab {
    #[default]
    General,
    Appearance,
    Images,
    Shortcuts,
    Export,
    Editor,
    Ai,
}

/// Which system appearance slot is being configured in Preferences → Appearance
/// while follow-system mode is enabled. Transient UI state, not persisted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum SystemAppearanceSlot {
    #[default]
    Light,
    Dark,
}

impl SystemAppearanceSlot {
    pub(super) fn from_window_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }

    pub(super) fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub(super) fn default_theme_name(self) -> &'static str {
        match self {
            Self::Light => DEFAULT_SYSTEM_LIGHT_THEME,
            Self::Dark => DEFAULT_SYSTEM_DARK_THEME,
        }
    }
}

/// A shortcut row waiting for the user to press a new key combination.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ShortcutCapture {
    action_id: String,
    error: Option<ShortcutCaptureError>,
}

/// Why a captured keystroke was rejected; rendered through the i18n layer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ShortcutCaptureError {
    /// Bare printable key or otherwise unassignable keystroke.
    NotAssignable,
    /// Matches another action's effective binding or a reserved fixed key;
    /// payload is the display name of the conflicting target.
    Conflict(String),
}

#[derive(Debug, Clone, Copy)]
struct PaneScrollbarDrag {
    target: PaneScrollTarget,
    thumb_grab_offset_y: Pixels,
}

mod ai_input;
mod ai_panel;
/// Farthest the grapheme-boundary helpers look back for a line start before
/// giving up and scanning from an arbitrary char boundary. Only pathological
/// newline-free lines hit the cap; real grapheme clusters are tens of bytes at
/// most, so a 1 KB lookback never changes the result in practice.
mod appearance;
mod application;
mod bootstrap;
mod code_format_prefs;
mod code_language;
mod compact_chrome;
mod delivery;
mod desktop;
mod diagram;
mod doc_import;
mod documents;
mod docx_import;
mod editing;
mod editor_element;
mod examples_gallery;
mod export_prefs;
mod external_open;
mod file_icons;
mod git_conflicts;
mod git_panel;
mod git_refresh;
mod git_sync;
mod image_operations;
mod image_preferences;
pub(super) mod layout;
#[cfg(target_os = "linux")]
mod linux_renderer;
mod math_render;
mod memory;
mod native_smoke;
mod network;
mod overlay;
mod palette_controls;
mod performance;
mod preference_search;
mod preview;
mod preview_image;
mod process_memory;
mod publishing;
mod quick_open;
mod reading_place;
mod renderer_fallback;
mod root_view;
mod save_dialog;
mod scrollbar;
mod search;
mod shortcuts;
mod startup_alert;
mod startup_restore;
mod state;
mod status_bar;
mod structured_editing;
mod themed_dialog;
mod tree_projection;
mod update;
mod window_controls;
mod word_prefs;
mod workspace;
mod writing;

use workspace::OpenPathIntent;
#[cfg(test)]
use workspace::{ExternalDropIntent, classify_external_drop_path};

#[cfg(test)]
mod advanced_editing_tests;
#[cfg(test)]
mod block_context_tests;
#[cfg(test)]
mod block_grip_tests;
#[cfg(test)]
mod code_scroll_tests;
#[cfg(test)]
mod compact_chrome_tests;
#[cfg(test)]
mod deferred_caret_tests;
#[cfg(test)]
mod emoji_palette_tests;
#[cfg(test)]
mod focus_mode_tests;
#[cfg(test)]
mod mutation_tests;
#[cfg(test)]
mod scrollbar_tests;
#[cfg(test)]
mod sidebar_layout_tests;
#[cfg(test)]
mod slash_preference_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod typewriter_content_tests;

use bootstrap::{bind_app_keys, install_menus};
use diagram::*;
use editor_element::EditorElement;
use math_render::*;
use preview::*;
use preview_image::*;
use process_memory::*;
use root_view::*;
use save_dialog::*;
use shortcuts::sanitized_shortcut_overrides;
use state::*;
use status_bar::*;

pub(super) fn run() {
    bootstrap::run();
}

type HighlightCache = RefCell<HashMap<(Option<String>, String), Rc<Vec<Vec<HighlightedSpan>>>>>;

struct MarkionApp {
    tabs: Vec<EditorTab>,
    active_tab: usize,
    focus_handle: FocusHandle,
    active_menu: Option<AppMenu>,
    menu_navigation: desktop::MenuNavigation,
    mode_panel: bool,
    reading_origin: Option<desktop::ReadingOrigin>,
    width_preview: Option<desktop::PageWidth>,
    /// Measured dropdown left offsets for the six top-level menus, valid for
    /// `menu_dropdown_offsets_language`. Re-measured lazily at render entry
    /// (the window text system is not available before the first render) so
    /// dropdowns always align with the rendered buttons.
    menu_dropdown_offsets: [f32; 7],
    menu_dropdown_offsets_language: Option<Language>,
    /// File → Open Recent nested submenu visibility. Cleared whenever
    /// `active_menu` leaves File or the whole menu closes.
    open_recent_submenu_open: bool,
    /// Format → Images nested submenu visibility.
    format_images_submenu_open: bool,
    /// File → Backup and Sync nested submenu visibility.
    backup_sync_submenu_open: bool,
    /// File → Advanced Git Tools nested submenu visibility.
    advanced_git_submenu_open: bool,
    /// Files-panel workspace-name recent-folder switcher visibility.
    workspace_switcher_open: bool,
    /// Window-space anchor for the root-hosted workspace switcher overlay.
    /// Set when opening so the menu is not clipped under the file-tree scroll.
    workspace_switcher_anchor: Option<Point<Pixels>>,
    /// Whether the transient, root-hosted About Markion modal is visible.
    /// This is application chrome only and is never persisted.
    about_dialog_open: bool,
    markdown_reference_open: bool,
    /// Scroll handle for the Markdown Reference overlay body so it can show a
    /// draggable right-side scrollbar when content overflows.
    markdown_reference_scroll: ScrollHandle,
    examples_gallery: Option<examples_gallery::ExamplesGallery>,
    examples_gallery_focus: FocusHandle,
    status: SharedString,
    /// Last caption sent to the native window title. Compared before
    /// `set_window_title` so unchanged identity does not hit the platform.
    applied_window_title: Option<String>,
    /// Process-owned, lazily created loopback publishing service. `None`
    /// keeps ordinary startup/editing entirely free of bundle and socket work.
    publishing_service: Option<wechat_workspace::WorkspaceService>,
    /// Coordinates one bounded worker and rejects canceled/superseded results.
    docx_import: docx_import::DocxImportCoordinator,
    /// Tracks explicit image jobs by originating document identity. Progress
    /// stays outside canonical Markdown and its per-version caches.
    image_operations: ImageOperationController,
    image_cancellations: HashMap<ImageOperationId, markion::external_command::CommandCancellation>,
    image_recovery_entries: Vec<markion::ImageRecoveryEntry>,
    browser_launcher: Arc<dyn publishing::BrowserLauncher>,
    /// Filesystem-derived Git context is cached separately from documents so
    /// render/input never perform repository I/O and undo snapshots stay pure.
    status_details_open: bool,
    git_branch_state: GitBranchState,
    /// Repository-wide admission and reload epochs shared by app writes and
    /// local Git mutations.
    git_operations: GitOperationRegistry,
    /// Guards the conflicted paths of the active conflict session. Other
    /// paths in that repository stay writable.
    git_conflict_admission: Option<ConflictClaim>,
    git_background_scheduler: BackgroundFetchScheduler,
    git_ui: git_panel::GitUi,
    confirming_close: bool,
    allow_close: bool,
    /// Press origin for the client-side-decorations drag region on the menu
    /// bar, held between press and move-start/click. `None` when no drag is
    /// in progress (and on every server-side-decorated platform).
    csd_drag: Option<Point<Pixels>>,
    preferences_path: PathBuf,
    session_path: PathBuf,
    /// Last workspace root, open saved tabs, and recent files.
    session: SessionState,
    startup_restore: Option<startup_restore::StartupRestore>,
    theme: AppTheme,
    manual_theme: String,
    manual_custom_theme: Option<String>,
    follow_system_appearance: bool,
    system_light_theme: String,
    system_dark_theme: String,
    system_theme_slot: SystemAppearanceSlot,
    appearance_subscription: Option<Subscription>,
    custom_themes: Vec<ThemeDefinition>,
    themes_dir: PathBuf,
    /// Effective theme used for rendering and the swatch marker.
    selected_theme_name: String,
    theme_palette: ThemePalette,
    /// Whether the in-app Preferences panel (theme + language picker +
    /// shortcut editor) is open.
    preferences_panel_open: bool,
    /// Active tab inside the Preferences panel. Transient UI state,
    /// deliberately not persisted with editor preferences.
    preferences_tab: PreferencesTab,
    preferences_panel_focus: FocusHandle,
    preference_search: preference_search::PreferenceSearch,
    picker: quick_open::Picker,
    reading_history: Vec<(TabContextTarget, markion::ReadingPosition)>,
    /// Scroll handles for the Preferences panel's scrollable regions, so each
    /// region can show a draggable overlay scrollbar and keep its position.
    preferences_general_scroll: ScrollHandle,
    preferences_appearance_scroll: ScrollHandle,
    preferences_images_scroll: ScrollHandle,
    preferences_categories_scroll: ScrollHandle,
    preferences_actions_scroll: ScrollHandle,
    preferences_export_scroll: ScrollHandle,
    preferences_editor_scroll: ScrollHandle,
    /// Cached `pandoc --version` probe result for the Export tab's
    /// availability line. `None` = not probed (or probing in flight).
    pandoc_available_cached: Option<bool>,
    code_block_preferences: markion::CodeBlockFormatPreferences,
    code_formatter_registry: Arc<markion::code_format::CodeFormatterRegistry>,
    code_formatter_availability_cached: Option<markion::code_format::FormatterAvailability>,
    code_format_generation: u64,
    code_format_cancellation: Option<markion::external_command::CommandCancellation>,
    shortcut_platform: ShortcutPlatform,
    shortcut_category: ShortcutCategory,
    /// Menu-action shortcut overrides loaded from `config.toml`
    /// (`[shortcuts]`, action id -> GPUI keystroke string).
    shortcut_overrides: BTreeMap<String, String>,
    /// Shortcut row currently capturing a new binding, if any. While this is
    /// set the application keymap is cleared so the captured keystroke cannot
    /// dispatch an action; ending capture rebinds everything.
    shortcut_capture: Option<ShortcutCapture>,
    focus_mode: bool,
    typewriter_mode: bool,
    code_line_numbers: bool,
    visual_source_lines: bool,
    read_outline_follows_scroll: bool,
    code_theme: CodeTheme,
    code_long_line_wrap: bool,
    visual_code_folding: bool,
    code_font_size: Option<u16>,
    preview_adaptive_width: bool,
    reading_measure: Option<u16>,
    writing_draft: Option<writing::WritingDraft>,
    immersion: Option<writing::Immersion>,
    editor_font_size: u16,
    rendered_font_size: u16,
    paragraph_spacing: u16,
    line_spacing: u16,
    /// Explicit font-family preferences. `None` follows the active theme's
    /// `[fonts]` entry, then the built-in default.
    editor_font_family: Option<String>,
    rendered_font_family: Option<String>,
    code_font_family: Option<String>,
    /// Resolved per-plane families (preference over theme over default),
    /// recomputed whenever a font preference or the active theme changes so
    /// render code never re-derives per frame.
    resolved_font_families: ResolvedFontFamilies,
    /// Font slot whose installed-font selection list is open in the
    /// Preferences panel, if any.
    font_picker: Option<FontPicker>,
    /// Installed font family names, refreshed when the Preferences panel
    /// opens; powers the panel's advisory not-installed warning.
    installed_font_names: Vec<String>,
    heading_menu_max_level: u8,
    compact_interface: bool,
    compact_translucency: bool,
    interface_zoom: u16,
    /// None when disabled, Some(false) when the native backdrop is unavailable.
    compact_backdrop_applied: Option<bool>,
    /// Whether the active platform compositor advertises behind-window blur for
    /// the applied translucent backdrop.
    compact_backdrop_blurred: bool,
    /// When enabled and the view mode is Split, the editor and preview panes
    /// follow the same source-backed document location. Persisted; disabled by
    /// default.
    sync_scroll: bool,
    /// When enabled, the file-tree panel lists hidden entries (dotfile names,
    /// plus Windows-hidden-attribute entries on Windows). Persisted; disabled
    /// by default. The always-excluded noise list stays excluded regardless.
    show_hidden_files: bool,
    /// When enabled, the file-tree panel also lists P1 source-code files
    /// (`FileTreeFileKind::Code`). Persisted; disabled by default.
    show_code_files: bool,
    /// Keep rendered inline and block syntax stable during Visual Edit.
    /// Inverse of the user-facing `show_syntax_markers` preference.
    stable_visual_inline: bool,
    block_handle_menu: bool,
    slash_commands_enabled: bool,
    selection_toolbar_enabled: bool,
    punctuation_adjacent_bold: bool,
    /// Set only while the eligible row lays out the selection toolbar.
    selection_toolbar_geometry: Cell<Option<SelectionToolbarGeometry>>,
    /// Presentation-only suppression after a canonical edit or until selection changes.
    selection_toolbar_suppressed: bool,
    /// Presentation-only suppression of transient block grips after typing.
    typing_chrome_suppressed: bool,
    /// When enabled, non-explicit opens (File → Open, file-tree click,
    /// drag-drop, Open Recent) replace a safe-to-replace active tab instead
    /// of appending a new tab. Persisted; enabled by default.
    open_in_current_tab: bool,
    single_instance: bool,
    external_open_task: Option<gpui::Task<()>>,
    /// When enabled, typing a Markdown opener inserts the matching closer.
    /// Persisted; enabled by default.
    markdown_auto_pair: bool,
    view_mode: ViewMode,
    workspace_root: PathBuf,
    // Draggable layout widths. Restored from `session.toml` `[layout]`.
    editor_split_ratio: f32,
    sidebar_width: f32,
    outline_width: f32,
    /// Keeps `observe_window_bounds` alive for the window lifetime.
    layout_bounds_subscription: Option<Subscription>,
    /// Generation token so only the latest layout-persist debounce writes.
    layout_persist_generation: u64,
    file_tree: Option<FileTree>,
    // Left placement shares tabs; Right placement keeps Files on the left
    // and renders an independently visible and resizable Outline on the right.
    sidebar_visible: bool,
    sidebar_visibility_override: Option<bool>,
    sidebar_tab: SidebarTab,
    outline_position: OutlinePosition,
    outline_visible: bool,
    sidebar_overlay: Option<SidebarPane>,
    file_tree_query: String,
    file_tree_query_focused: bool,
    tree_projection: RefCell<Option<Rc<tree_projection::TreeProjection>>>,
    file_tree_list: gpui::UniformListScrollHandle,
    file_tree_scroll: ScrollHandle,
    outline_scroll: ScrollHandle,
    /// Horizontal scroll position of the document tab strip. Window-
    /// presentation state: deliberately not per-tab, so switching tabs never
    /// restores a foreign strip offset.
    tab_bar_scroll: ScrollHandle,
    /// Test seam: the tab index most recently requested by
    /// `reveal_active_tab_in_strip`. GPUI's pending-reveal state is private,
    /// so behavioral tests assert against this instead.
    #[cfg(test)]
    last_tab_strip_reveal: Option<usize>,
    // Byte length of the trailing IME composition inside whichever redirected
    // text field (file-tree filter / search) currently has logical focus.
    input_marked_len: usize,
    /// Suppresses typing-only conversions while a paste synchronously reuses
    /// the shared checked document-input pipeline.
    suppress_typing_transforms: bool,
    /// Last document identity/version reported to the platform text service.
    /// A callback for another tab or an older version is rejected instead of
    /// being reinterpreted against the current active document.
    document_input_target: Option<(DocumentInstanceId, u64)>,
    /// Version chain owned by the active IME composition.
    ime_input_target: Option<(DocumentInstanceId, u64)>,
    selected_tree_path: Option<PathBuf>,
    collapsed_tree_paths: HashSet<PathBuf>,
    /// True between the start of an in-tree row drag and the mouse-up that
    /// consumes it, so that mouse-up does not also open a file or toggle a folder.
    file_tree_drag_active: bool,
    /// Set when a replacement workspace root still needs its first successful
    /// scan to seed the one-level default tree view.
    file_tree_needs_initial_collapse: bool,
    file_tree_scan_gate: FileTreeScanGate,
    /// Bumped when the watched workspace root changes so the previous watch
    /// or poll loop exits.
    file_tree_watch_generation: u64,
    file_tree_context_menu: Option<FileTreeContextMenu>,
    /// Right-click menu for the rendered preview pane.
    preview_context_menu: Option<PreviewContextMenu>,
    /// Ordinary editing menu for the source surface.
    editor_context_menu: Option<EditorContextMenu>,
    /// Right-click menu for a tab-bar item.
    tab_context_menu: Option<TabContextMenu>,
    /// Open inline name editor for a file-tree create/rename action; reuses
    /// the redirected-text-input path so keystrokes route into its buffer.
    pending_name_input: Option<PendingNameInput>,
    /// True between the mouse-down that click-away-committed the inline name
    /// editor and the mouse-up that consumes the same click. Tree-row and
    /// tab-strip mouse-up handlers check it so the click that committed a
    /// rename does not also open a file or switch tabs.
    name_editor_click_away: bool,
    /// Image bytes waiting for a durable Markdown base path. Set when an image
    /// is pasted/dropped into an untitled tab and consumed after Save As.
    pending_image_import: Option<PendingImageBatch>,
    link_editor: Option<LinkEditorState>,
    token_editor: Option<TokenEditorState>,
    /// Startup crash snapshots awaiting an explicit per-entry decision. This
    /// remains open independently of the active editor tab so unreadable or
    /// deferred snapshots are never silently removed.
    recovery_manager: Option<RecoveryManagerState>,
    slash_commands: Option<SlashCommandState>,
    dismissed_slash_query: Option<SlashQuery>,
    emoji_completer: Option<EmojiCompleterState>,
    dismissed_emoji_query: Option<EmojiQuery>,
    block_menu: Option<BlockMenuState>,
    visual_table_menu: Option<VisualTableMenuState>,
    code_language_menu: Option<code_language::LanguageMenu>,
    /// Accumulated scroll distance while a Visual Edit block or table menu is
    /// open; resets whenever a menu opens or closes.
    visual_menu_scroll_dismiss_accum: f32,
    /// Unmodified left-button press on a Visual Edit block grip waiting for
    /// either drag initiation or click release.
    pending_block_grip: Option<PendingBlockGripPress>,
    /// Most recent canonical commit triggered while an IME marked range was
    /// active, used to relocate a same-tick grip press on macOS.
    recent_ime_commit: Option<RecentImeCommit>,
    search_visible: bool,
    /// Whether replacement controls are currently available. The requested
    /// form is retained separately so Read mode can temporarily present Find.
    replace_visible: bool,
    search_form: SearchPanelForm,
    search_query: SearchFieldState,
    replace_text: SearchFieldState,
    search_case_sensitive: bool,
    search_regex: bool,
    search_focus: Option<SearchField>,
    search_control_focus: Option<SearchOverlayControl>,
    search_matches: Vec<SearchTarget>,
    current_search_index: Option<usize>,
    search_result: SearchResultState,
    search_generation: Option<SearchGenerationKey>,
    search_debounce_generation: u64,
    visual_drag_scroll: Option<(DocumentInstanceId, u64, f32, u64)>,
    visual_drag_epoch: u64,
    search_field_bounds: [Option<Bounds<Pixels>>; 13],
    /// The single-line field a left-button drag selection started in; moves
    /// extend that field's selection until the button is released.
    search_field_drag: Option<SearchField>,
    /// Drag selection inside the link editor or the floating token editor.
    overlay_text_drag: Option<OverlayTextDrag>,
    /// Session-only top-left of a moved Find / Replace overlay in window
    /// coordinates; `None` keeps the default upper-right layout.
    search_overlay_origin: Option<Point<Pixels>>,
    /// The overlay panel's painted bounds, for clamping and grab offsets.
    search_overlay_bounds: Option<Bounds<Pixels>>,
    /// Pointer position minus the panel origin when a grip drag started.
    search_overlay_grab: Point<Pixels>,
    pane_scrollbar_drag: Option<PaneScrollbarDrag>,
    pane_scrollbars: HashMap<PaneScrollTarget, scrollbar::PaneScrollbarVisualState>,
    /// Auto-save settings from `[auto_save]`. `silent_save` and `delay_secs`
    /// are editable in Preferences → General; `enabled` remains file-only.
    auto_save_preferences: AutoSavePreferences,
    /// Additive `[git]` preferences. Repository policy is deliberately kept
    /// outside this resettable global preferences value.
    git_preferences: GitPreferences,
    /// Export settings from the config file ([export] table). Not editable
    /// in the Preferences panel; kept to round-trip on save.
    export_preferences: ExportPreferences,
    word_cover_inputs: [Entity<ai_input::AiInput>; 3],
    image_preferences: ImagePreferences,
    ai_preferences: markion_ai::AiPreferences,
    ai_ui: ai_panel::AiUi,
    recovery_dir: PathBuf,
    /// One background external-change round at a time: while the disk work of
    /// `check_external_changes` is in flight, further poll ticks are skipped
    /// so a stalled filesystem cannot pile up blocked background tasks.
    external_check_in_flight: bool,
    external_poll: Option<gpui::Task<()>>,
    file_tree_watch: Option<gpui::Task<()>>,
    /// Memoized heavy-slot classification for preview-image decode
    /// scheduling. The probe opens the image header on disk, so it runs on
    /// the background executor and the result is cached here; keys are image
    /// identities, so a stale entry can at worst misclassify a slot, never
    /// corrupt a decode.
    preview_probe_results: HashMap<PreviewImageKey, bool>,
    preview_probes_in_flight: HashSet<PreviewImageKey>,
    /// Memoized syntax highlighting keyed by (language, code). Preview blocks
    /// are re-collected on every edit, but the code blocks themselves rarely
    /// change while typing prose, so their token spans are reused across
    /// edits instead of being re-lexed on every keystroke.
    highlight_cache: HighlightCache,
    /// Shared across tabs and frames; pending entries are never evicted.
    diagram_cache: DiagramCache,
    diagram_zoom: Option<DiagramZoom>,
    /// Decoded Markdown preview images owned by Markion (not GPUI loading_assets).
    preview_image_cache: PreviewImageCache,
    /// SHA-256 identities of data-URI destinations whose decode failed.
    /// The image source toggle matches against this set to force the payload
    /// editor visible without re-deriving a multi-megabyte cache key per
    /// frame. Bounded by the number of distinct failed destinations seen.
    pub(super) failed_data_uri_fingerprints: std::collections::HashSet<[u8; 32]>,
    /// Field projections built this session (interior-mutable: element
    /// construction runs inside the render borrow). The collapsed-affordance
    /// gate asserts this stays flat while payload editors are hidden.
    #[cfg(test)]
    pub(super) visual_field_projection_builds: std::cell::Cell<usize>,
    /// Presentation-only formula results shared across tabs and document versions.
    math_cache: MathCache,
    /// Active interface language. Persisted via `AppPreferences::language`.
    language: Language,
    startup: StartupBehavior,
    /// Legacy override requesting an early startup check regardless of the
    /// regular five-hour interval.
    check_for_updates_on_startup: bool,
    automatically_download_updates: bool,
    update_state: update::UpdateState,
    /// ISO-8601 timestamp of the most recent update check. Persisted via
    /// `AppPreferences::last_update_check`; used to throttle automatic checks.
    last_update_check: Option<String>,
}
