use std::{
    collections::{HashMap, VecDeque},
    fs,
    hash::{Hash, Hasher},
    io,
    ops::Range,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use pulldown_cmark::{Alignment, CodeBlockKind, CowStr, Event, Parser, Tag, TagEnd, html};
use regex::RegexBuilder;

pub mod ai_actions;
pub mod ai_credentials;
pub mod ai_i18n;
mod auto_pair;
pub mod block_edit;
pub mod change_set;
pub mod code_format;
pub mod code_format_i18n;
pub use code_format_i18n::{CodeFormatMsg, code_format_t, code_format_tf};
pub mod delivery;
mod diagram;
mod document_memory;
mod editing;
mod emoji;
mod escape;
mod export;
pub use export::{configure_generic_font_families, system_fontdb};
pub mod external_command;
mod frontmatter;
mod highlight;
pub mod i18n;
pub mod image_operations;
pub mod image_transfer;
mod incremental_stats;
mod inline_edit;
#[cfg(test)]
mod inline_html_tests;
mod input_rules;
pub mod keystroke;
mod math;
pub mod model;
mod parse;
mod paths;
pub use paths::LOCAL_PREVIEW;
mod publishing;
mod render;
pub mod selection;
mod source_mapped;
mod storage;
mod table;
mod text_util;
mod visual;
mod work_counters;

pub use document_memory::{DocumentMemoryBreakdown, DocumentMemorySite};
use inline_edit::image_presentation_from_title;
pub use inline_edit::{
    ImageAlignment, ImagePresentation, InlineMarkdownTarget, SimpleHtmlAnchor,
    clamp_image_width_percent, inline_image_at, inline_link_at, serialize_html_anchor,
    serialize_inline_image, serialize_inline_image_with_authored_label, serialize_inline_link,
    serialize_inline_link_with_authored_label, simple_html_anchor_at, snap_image_width_percent,
};

/// The comprehensive writing tour available from the examples gallery.
pub const DEFAULT_WELCOME_MARKDOWN: &str = include_str!("../assets/examples/tours/welcome.md");

pub use model::{
    AlertKind, AppPreferences, AutoSavePreferences, AutosaveOutcome, ClipboardImagePolicy,
    CodeBlockFormatPreferences, CodeTheme, CustomImageCommandPreferences,
    DATA_URI_IDENTITY_HASH_BYTES, DATA_URI_PAYLOAD_CLONE_BYTES, DEFAULT_CODE_FONT_FAMILY,
    DEFAULT_EDITOR_FONT_SIZE, DEFAULT_EDITOR_SPLIT_RATIO, DEFAULT_HEADING_MENU_MAX_LEVEL,
    DEFAULT_LINE_SPACING, DEFAULT_PARAGRAPH_SPACING, DEFAULT_RENDERED_FONT_SIZE,
    DEFAULT_SIDEBAR_WIDTH, DEFAULT_SYSTEM_DARK_THEME, DEFAULT_SYSTEM_LIGHT_THEME,
    DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, DocumentBasicStats, DocumentStats,
    DocxExportOptions, DocxImagePolicy, DocxPageSize, EDITOR_SPLIT_RATIO_MAX,
    EDITOR_SPLIT_RATIO_MIN, EXTENDED_HEADING_MENU_MAX_LEVEL, EngineFailureCategory, ExportBackend,
    ExportBackendPreference, ExportFormat, ExportOutcome, ExportPreferences, Footnote,
    FrontMatterError, GitPreferences, Heading, HighlightKind, HighlightedSpan, HtmlImageDescriptor,
    HtmlImgLength, ImagePreferences, ImageSourceIdentity, ImageUploaderKind, InlineImage,
    InlineSpan, InlineStyle, JsTsFormatterBackend, LocalImagePolicy, MAX_AUTO_SAVE_DELAY_SECS,
    MAX_CODE_FONT_SIZE, MAX_EDITOR_FONT_SIZE, MAX_IMAGE_TRANSFER_TIMEOUT_SECS, MAX_LINE_SPACING,
    MAX_PARAGRAPH_SPACING, MAX_RECENT_FILES, MAX_RECENT_WORKSPACES, MAX_RENDERED_FONT_SIZE,
    MIN_AUTO_SAVE_DELAY_SECS, MIN_CODE_FONT_SIZE, MIN_EDITOR_FONT_SIZE,
    MIN_IMAGE_TRANSFER_TIMEOUT_SECS, MIN_LINE_SPACING, MIN_PARAGRAPH_SPACING,
    MIN_RENDERED_FONT_SIZE, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, MarkdownFormat, MathDelimiter,
    MathExpression, MathLayoutStyle, MathSource, OutlinePosition, PdfExportOptions, PdfPageSize,
    PicGoCorePreferences, PicGoHttpPreferences, PreviewBlock, ReadingPosition, RecoveryDocument,
    RemoteImagePolicy, RenderedMath, ReplaceResult, RichText, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH,
    SYSTEM_UI_FONT_FAMILY, SearchError, SearchMatch, SearchMatchRange, SearchOptions,
    SessionLayout, SessionState, SidebarTab, StartupBehavior, TableAlignment, TableEdit,
    TableEditResult, TableStructureEdit, ThemeColors, ThemeDefinition, ThemeFonts, ViewMode,
    VisualBlock, VisualBlockEdit, VisualBlockEditor, VisualBlockId, VisualBlockKind,
    VisualBlockPrefix, VisualBlockPrefixKind, VisualBoundaryCandidates, VisualCaretAffinity,
    VisualEditorField, VisualEditorFieldKind, VisualHtmlImage, VisualInlineRun,
    VisualNavigationTarget, VisualProjection, VisualProjectionSegment, VisualProjectionSpan,
    VisualQuoteContext, VisualQuoteGroupEdge, VisualRevealGroup, VisualRevealKind,
    VisualSourceIslandKind, VisualStructuralEdit, VisualTableCell, WordLayout, WordPreset,
    WorkspaceSnapshot, YamlFrontMatter, builtin_theme_definitions, filter_paths_in_workspace_root,
    layout_rect_is_visible, normalize_auto_save_delay_secs, normalize_code_font_size,
    normalize_editor_font_size, normalize_editor_split_ratio, normalize_font_family,
    normalize_heading_menu_max_level, normalize_image_transfer_timeout_secs,
    normalize_line_spacing, normalize_paragraph_spacing, normalize_rendered_font_size,
    normalize_sidebar_width, normalize_system_theme_name, normalize_window_size,
    record_data_uri_payload_clone, reset_data_uri_work_counters, resolve_font_family,
    touch_recent_file, touch_workspace_snapshot, with_image_identity_interner,
};
pub use model::{DEFAULT_INTERFACE_ZOOM, INTERFACE_ZOOM_OPTIONS};
pub use visual::{
    build_visual_projection, build_visual_projection_with_marked_range, data_uri_payload_ranges,
    destination_data_uri_fingerprint, elided_payload_token, fenced_code_display, format_byte_size,
    indented_code_display, indented_code_indent_unit, indented_code_line_indent,
    quoted_code_display, quoted_code_line_prefix, task_checkbox_toggle,
    visual_word_selection_range, whitespace_collapses_separator, whitespace_visible_line_count,
};

/// Parsed fenced-code text for Copy: trailing blank lines survive and the
/// opening fence's leading-space margin is removed from every payload line.
pub fn fenced_code_copy_text(text: &str, source_range: Range<usize>) -> Option<String> {
    let (_, _, opening, closing) =
        visual::fenced_payload_ranges(text, source_range.clone(), '`', '~', false)?;
    let opening_line_start = text[..opening.start]
        .rfind('\n')
        .map_or(0, |index| index + 1);
    let margin = text[opening_line_start..opening.start]
        .bytes()
        .take_while(|byte| *byte == b' ')
        .count();
    if opening_line_start + margin != opening.start {
        return None;
    }
    let opening_end = text[opening.end..]
        .find('\n')
        .map(|index| opening.end + index + 1)
        .unwrap_or(source_range.end);
    let closing_line_start = if closing.is_empty() {
        source_range.end
    } else {
        text[..closing.start]
            .rfind('\n')
            .map_or(0, |index| index + 1)
    };
    let payload = text.get(opening_end..closing_line_start)?;
    let mut code = String::with_capacity(payload.len());
    for line in payload.split_inclusive('\n') {
        let remove = line
            .bytes()
            .take(margin)
            .take_while(|byte| *byte == b' ')
            .count();
        code.push_str(&line[remove..]);
    }
    Some(code)
}

/// A compiled find pattern shared by source-document and rendered-preview
/// search. Compiling once keeps literal/regex, case sensitivity, Unicode and
/// zero-width match behavior identical across both domains.
#[derive(Debug, Clone)]
pub struct SearchPattern {
    regex: regex::Regex,
    empty_query: bool,
}

impl SearchPattern {
    pub fn compile(options: &SearchOptions) -> Result<Self, SearchError> {
        let pattern = if options.regex {
            options.query.clone()
        } else {
            regex::escape(&options.query)
        };
        RegexBuilder::new(&pattern)
            .case_insensitive(!options.case_sensitive)
            .build()
            .map(|regex| Self {
                regex,
                empty_query: options.query.is_empty(),
            })
            .map_err(|err| SearchError {
                message: err.to_string(),
            })
    }

    /// Return ordered, non-overlapping UTF-8 byte ranges. `regex::find_iter`
    /// guarantees progress for zero-width expressions.
    pub fn find_ranges(&self, text: &str) -> Vec<Range<usize>> {
        if self.empty_query {
            return Vec::new();
        }
        self.regex
            .find_iter(text)
            .map(|found| found.start()..found.end())
            .collect()
    }
}

pub use auto_pair::{AutoPairAction, auto_pair_action, is_auto_pair_restricted_field};
pub use block_edit::{
    BlockEdit, BlockEditError, BlockPlacement, BlockTarget, BlockTransform, SlashCommand,
    SlashQuery, adjacent_reorder_target, block_can_reorder, block_can_reorder_at,
    block_can_transform, block_can_transform_at, delete_block, duplicate_block,
    filtered_slash_commands, reorder_block, slash_command_edit, slash_query_at, transform_block,
    validate_block_target,
};
pub use diagram::{builtin_diagram_registry, diagram_backend_id};
pub use emoji::{
    EmojiQuery, emoji_confirm_replacement, emoji_for_shortcode, emoji_query_at,
    emoji_shortcodes_matching, emoji_tokens_in,
};
pub use highlight::{
    highlight_code, highlight_data_document, highlight_source_document,
    supported_highlight_languages, warm_highlighter,
};
pub use i18n::{
    Language, MarkdownReferenceSection, Msg, P0Msg, P1Msg, ShortcutAction, ShortcutCatalog,
    ShortcutCategory, ShortcutPlatform, ShortcutSection, markdown_reference, p0_t, p0_tf, p1_t,
    p1_tf, shortcut_catalog, sidebar_tab_label, t, tf,
};
pub use input_rules::url_auto_link_action;
pub use math::{render_math, validate_latex};
pub use parse::{
    HtmlAlign, HtmlListMarker, HtmlPreview, HtmlPreviewPart, HtmlTableCell, HtmlTableCellImage,
    HtmlTableGrid, document_heading_fragment, html_image_descriptors, html_preview_parts,
    html_preview_plain_text, html_table_column_weights, html_table_grid_line_end,
    html_table_row_has_visible_header, resolve_html_img_display_size,
};
pub use publishing::build_publishing_snapshot;
pub use text_util::{next_word_boundary, previous_word_boundary};

pub use image_operations::{
    CancellationGeneration, ImageApplicationPlan, ImageInput, ImageInputGroup, ImageItemResult,
    ImageItemState, ImageJobConfig, ImageOccurrence, ImageOccurrenceId, ImageOccurrenceScan,
    ImageOccurrenceSyntax, ImageOccurrenceTarget, ImageOperationController, ImageOperationId,
    ImageOperationKind, ImageOperationPlan, ImageOperationProgress, ImageOperationStatus,
    ImagePlanIssue, ImagePlanSelection, ImageRecoveryAction, ImageRecoveryRecord,
    ImageRecoveryTransition, ImageReferenceKind, ImageSkipReason, ImageSourceReplacement,
    PendingImageOperation, SkippedImageOccurrence, TrackedImageAnchor,
    build_image_application_plan, plan_image_operation, prepare_image_recovery_action,
};
pub use storage::{
    CODE_EXTENSIONS, DATA_EXTENSIONS, DATA_FILENAMES, DIAGRAM_EXTENSIONS, DocumentKind, FileTree,
    FileTreeEntry, FileTreeEntryKind, FileTreeFileKind, IMAGE_EXTENSIONS, ImageRecoveryEntry,
    ImportedImage, MARKDOWN_EXTENSIONS, OrganizeCandidate, PublishedDocxImport,
    RecoveryInventoryEntry, RecoverySourceState, ResourceDirectory, StagedImagePublication,
    TEXT_EXTENSIONS, default_image_recovery_dir, delete_recovery_file,
    discard_image_recovery_record, document_asset_dir, document_kind_for_path, document_scope_root,
    encode_local_reference_url, file_tree_watch_path_is_relevant, image_extension_supported,
    import_image_bytes, import_image_bytes_to, import_image_file, import_image_file_to,
    init_logging, inspect_recovery_files, is_code_path, is_data_path, is_diagram_path,
    is_markdown_path, is_openable_text_path, is_text_path, list_image_recovery_records,
    list_recovery_files, list_theme_definitions, load_app_preferences, load_recovery_file,
    load_session_state, load_theme_definition, organize_candidates, parse_app_preferences,
    parse_legacy_app_preferences, parse_session_state, parse_theme_definition, publish_docx_import,
    publish_staged_image, render_app_preferences, render_session_state, render_theme_definition,
    resolve_local_reference, resolve_resource_directory, save_app_preferences,
    save_image_recovery_record, save_session_state, save_theme_definition, stage_image_bytes,
    stage_image_file, workspace_relative_path,
};

use table::{
    TableDraft, adjust_column_percents_for_delete, adjust_column_percents_for_insert,
    format_markdown_table, format_table_column_width_comment, formatted_table_cell_range,
    leading_table_column_width_comment_range, normalize_column_percents, parse_markdown_table,
    permute_column_percents, selection_is_within_one_table_cell, table_cell_source_ranges,
    table_position_at, table_preview_source_range, table_source_range,
};
pub use table::{
    authored_table_column_percents, equal_column_percents, parse_table_column_width_comment,
    percents_from_flex_weights, redistribute_adjacent_column_percents, table_column_flex_weights,
    table_column_flex_weights_with_authored, table_column_width_prefix_len,
};

use parse::{
    ImageDraft, InlineStateDraft, ListItemDestination, ListItemDraft, ListLevelDraft,
    absorb_table_of_contents, append_definition_spans, append_preview_image, append_span,
    clean_preview_text, coalesced_offset_events, finish_rich_text, flush_list_item, gfm_alert_kind,
    heading_anchor_base, heading_level_to_u8, markdown_options, push_nonempty_block,
    push_preview_footnote, push_preview_math, push_preview_rich, render_extended_html_text_nodes,
    split_titled_alert, standalone_inline_images, uniquify_heading_anchors,
};

use diagram::collect_html_diagrams;
use render::{
    DEFAULT_CSS, annotate_math_html, collect_html_math, escape_latex, escape_latex_path,
    latex_listing_language, render_latex_list, render_latex_rich_text, render_latex_table,
};

pub use export::{backend_status_msg, pandoc_available};
use export::{write_docx, write_image_export};

use frontmatter::{parse_front_matter, split_front_matter};

use editing::{
    ListMarker, ListMarkerKind, adjust_offset_for_line_insert,
    adjust_offset_for_line_marker_removal, heading_level_at, heading_marker_len_at,
    is_empty_list_marker, line_outdent_len, list_marker_at, markdown_continuation,
    paragraph_range_at, selected_line_starts,
};

use storage::{
    atomic::{atomic_create, publish_document, with_document_write_lock},
    atomic_write,
    recovery::{new_recovery_file_path, recovery_file_path, stable_recovery_file_path},
};

/// The list shapes [`MarkdownDocument::apply_list`] produces, with toggle
/// semantics per kind: `Task` toggles the `[ ]` box against a plain bullet,
/// while `Unordered`/`Ordered` toggle their whole marker against plain text.
#[derive(Clone, Copy)]
enum ListFormat {
    Unordered,
    Ordered,
    Task,
}

impl ListFormat {
    fn prefix(self, number: usize) -> String {
        match self {
            Self::Unordered => "- ".to_string(),
            Self::Ordered => format!("{number}. "),
            Self::Task => "- [ ] ".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskIdentity {
    pub modified: Option<SystemTime>,
    pub len: u64,
    pub digest: u64,
}

impl DiskIdentity {
    fn for_bytes(path: &Path, bytes: &[u8]) -> io::Result<Self> {
        let metadata = fs::metadata(path)?;
        Ok(Self {
            modified: metadata.modified().ok(),
            len: metadata.len(),
            digest: content_digest(bytes),
        })
    }

    fn read(path: &Path) -> io::Result<(Self, Vec<u8>)> {
        let bytes = fs::read(path)?;
        let identity = Self::for_bytes(path, &bytes)?;
        Ok((identity, bytes))
    }

    fn metadata_matches(&self, path: &Path) -> io::Result<bool> {
        let metadata = fs::metadata(path)?;
        Ok(self.len == metadata.len() && self.modified == metadata.modified().ok())
    }
}

fn content_digest(bytes: &[u8]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskState {
    Unchanged,
    Modified,
    Missing,
}

fn external_change_error(path: &Path, missing: bool) -> io::Error {
    let detail = if missing {
        "was removed"
    } else {
        "changed on disk"
    };
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "{} {detail}; reload, overwrite, or save a copy",
            path.display()
        ),
    )
}

/// Outcome of one document destination's disk-side freshness check. Produced
/// by [`check_path_state`], which touches only its arguments, so the whole
/// check (metadata probe, plus the full read a mismatch requires) can run off
/// the UI thread; the caller applies the outcome to its document afterwards.
#[derive(Debug)]
pub enum ExternalCheckOutcome {
    /// Destination still matches `known`. `refreshed` carries the new cheap
    /// identity when only metadata drifted (same digest), so the caller can
    /// absorb metadata-only touches exactly like
    /// [`MarkdownDocument::check_disk_state`] does.
    Unchanged {
        refreshed: Option<DiskIdentity>,
    },
    /// Destination content diverged. `reload` holds the destination's current
    /// source when the caller asked for it (`read_for_reload`), letting a
    /// clean document reload without a second read on the UI thread.
    Modified {
        reload: Option<io::Result<(String, DiskIdentity)>>,
    },
    Missing,
    /// The check itself failed (I/O error on the metadata or content read).
    Failed(io::Error),
}

/// Disk-side half of [`MarkdownDocument::check_disk_state`], free of `&self`
/// so it can run on a background thread against a captured `path` + `known`
/// identity snapshot.
pub fn check_path_state(
    path: &Path,
    known: Option<&DiskIdentity>,
    read_for_reload: bool,
) -> ExternalCheckOutcome {
    if !path.exists() {
        return ExternalCheckOutcome::Missing;
    }
    let Some(known) = known else {
        let reload = read_for_reload.then(|| read_document_source(path));
        return ExternalCheckOutcome::Modified { reload };
    };
    match known.metadata_matches(path) {
        Ok(true) => return ExternalCheckOutcome::Unchanged { refreshed: None },
        Ok(false) => {}
        Err(err) => return ExternalCheckOutcome::Failed(err),
    }
    let (current, bytes) = match DiskIdentity::read(path) {
        Ok(read) => read,
        Err(err) => return ExternalCheckOutcome::Failed(err),
    };
    if current.digest == known.digest {
        ExternalCheckOutcome::Unchanged {
            refreshed: Some(current),
        }
    } else {
        let reload =
            read_for_reload.then(|| decode_utf8_text_bytes(bytes).map(|text| (text, current)));
        ExternalCheckOutcome::Modified { reload }
    }
}

fn decode_utf8_text_bytes(bytes: Vec<u8>) -> io::Result<String> {
    if bytes.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file appears to be binary (contains NUL bytes)",
        ));
    }
    String::from_utf8(bytes).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

/// Background-safe read of a document destination: full content + identity.
/// This is the disk-side half of [`MarkdownDocument::open`].
pub fn read_document_source(path: &Path) -> io::Result<(String, DiskIdentity)> {
    let (identity, bytes) = DiskIdentity::read(path)?;
    let text = decode_utf8_text_bytes(bytes)?;
    Ok((text, identity))
}

/// Disk-side half of [`MarkdownDocument::save`] for a text snapshot captured
/// on the UI thread: refuses to clobber external changes (the same
/// `ErrorKind::AlreadyExists` contract as `save`), then atomically writes the
/// snapshot and returns the written destination's identity.
pub fn save_text_snapshot(
    path: &Path,
    known: Option<&DiskIdentity>,
    text: &str,
) -> io::Result<DiskIdentity> {
    save_text_snapshot_before_commit(path, known, text, || {})
}

fn save_text_snapshot_before_commit(
    path: &Path,
    known: Option<&DiskIdentity>,
    text: &str,
    before_commit: impl FnOnce(),
) -> io::Result<DiskIdentity> {
    with_document_write_lock(path, || {
        match check_path_state(path, known, false) {
            ExternalCheckOutcome::Unchanged { .. } => {}
            ExternalCheckOutcome::Modified { .. } => {
                return Err(external_change_error(path, false));
            }
            ExternalCheckOutcome::Missing => return Err(external_change_error(path, true)),
            ExternalCheckOutcome::Failed(err) => return Err(err),
        }
        before_commit();
        publish_document(path, text.as_bytes(), true)?;
        DiskIdentity::for_bytes(path, text.as_bytes())
    })
}

/// Number of content-free mutation records retained per live document.
pub const MUTATION_JOURNAL_CAPACITY: usize = 256;

/// Session-local identity of one canonical document value. Clones used by
/// undo snapshots preserve this identity; constructing or opening another
/// document allocates a new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentInstanceId(u64);

impl DocumentInstanceId {
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Attributable source of a canonical text mutation.
/// How a structural table edit reshapes the leading column-width comment.
#[derive(Clone, Copy, Debug)]
enum ColumnPercentEdit {
    Insert(usize),
    Delete(usize),
    Move { from: usize, to: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MutationOrigin {
    Trusted,
    PlatformTextInput,
    ImeComposition,
    StructuralEdit,
    MarkdownFormat,
    ExactBlockEdit,
    TableEdit,
    SearchReplace,
    SearchReplaceAll,
    ImageOperation,
    AiWriting,
    Undo,
    Redo,
    ExternalReload,
    Recovery,
}

impl MutationOrigin {
    fn allows_whole_document(self) -> bool {
        matches!(
            self,
            Self::Trusted
                | Self::SearchReplaceAll
                | Self::Undo
                | Self::Redo
                | Self::ExternalReload
                | Self::Recovery
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CheckedMutationEdit {
    Range {
        range: Range<usize>,
        expected_source: String,
        replacement: String,
    },
    Whole {
        replacement: String,
    },
}

/// A mutation prepared against one exact document instance and version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedMutation {
    target: DocumentInstanceId,
    expected_version: u64,
    origin: MutationOrigin,
    edit: CheckedMutationEdit,
}

impl CheckedMutation {
    pub fn range(
        target: DocumentInstanceId,
        expected_version: u64,
        origin: MutationOrigin,
        range: Range<usize>,
        expected_source: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Self {
        Self {
            target,
            expected_version,
            origin,
            edit: CheckedMutationEdit::Range {
                range,
                expected_source: expected_source.into(),
                replacement: replacement.into(),
            },
        }
    }

    pub fn whole(
        target: DocumentInstanceId,
        expected_version: u64,
        origin: MutationOrigin,
        replacement: impl Into<String>,
    ) -> Self {
        Self {
            target,
            expected_version,
            origin,
            edit: CheckedMutationEdit::Whole {
                replacement: replacement.into(),
            },
        }
    }

    pub fn origin(&self) -> MutationOrigin {
        self.origin
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutationRejectionReason {
    WrongDocument,
    StaleVersion,
    ReversedRange,
    OutOfBounds,
    InvalidUtf8Boundary,
    SourceMismatch,
    UnauthorizedWholeDocument,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MutationRejection {
    pub sequence: u64,
    pub reason: MutationRejectionReason,
    pub expected_version: u64,
    pub current_version: u64,
}

impl std::fmt::Display for MutationRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "mutation {} rejected: {:?} (expected version {}, current {})",
            self.sequence, self.reason, self.expected_version, self.current_version
        )
    }
}

impl std::error::Error for MutationRejection {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MutationReceipt {
    pub sequence: u64,
    pub document: DocumentInstanceId,
    pub origin: MutationOrigin,
    pub before_version: u64,
    pub after_version: u64,
    pub changed: bool,
    pub changes: Option<change_set::ChangeSet>,
}

/// Content-free evidence for one accepted or rejected canonical mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MutationJournalEntry {
    pub sequence: u64,
    pub document: DocumentInstanceId,
    pub origin: MutationOrigin,
    pub expected_version: u64,
    pub before_version: u64,
    pub after_version: u64,
    pub range: Option<Range<usize>>,
    pub replaced_len: usize,
    pub replacement_len: usize,
    pub expected_fingerprint: u64,
    pub observed_fingerprint: Option<u64>,
    pub replacement_fingerprint: u64,
    pub rejection: Option<MutationRejectionReason>,
}

fn mutation_fingerprint(text: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[derive(Debug)]
pub struct MarkdownDocument {
    instance_id: DocumentInstanceId,
    text: String,
    path: Option<PathBuf>,
    dirty: bool,
    /// Content identity captured at open or the last successful save. This is
    /// persistence metadata only and never participates in derived caches.
    disk_identity: Option<DiskIdentity>,
    punctuation_adjacent_bold: bool,
    // --- Derived-state cache (lazily computed, invalidated on text change) ---
    // Parsing markdown is the dominant per-frame cost during typing: a single
    // render used to trigger up to five full pulldown-cmark passes plus a
    // table-range scan. We memoize the three heaviest derived values behind a
    // monotonically increasing `text_version` so each is parsed at most once
    // between edits, no matter how many times the render path asks for it.
    // The caches use interior mutability so they can be populated from the
    // `&self` accessors used throughout the render path.
    text_version: u64,
    cached_preview_blocks: std::cell::RefCell<Option<Cached<std::sync::Arc<Vec<PreviewBlock>>>>>,
    cached_visual_blocks: std::cell::RefCell<Option<Cached<std::sync::Arc<Vec<VisualBlock>>>>>,
    cached_outline: std::cell::RefCell<Option<Cached<Vec<Heading>>>>,
    cached_stats: std::cell::RefCell<Option<Cached<DocumentStats>>>,
    cached_basic_stats: std::cell::RefCell<Option<Cached<DocumentBasicStats>>>,
    cached_line_count: std::cell::Cell<Option<(u64, usize)>>,
    source_mapped_cache: std::cell::RefCell<Option<source_mapped::SourceMappedCache>>,
    pending_source_edits: std::cell::RefCell<source_mapped::PendingSourceEdits>,
    mutation_sequence: u64,
    mutation_journal: VecDeque<MutationJournalEntry>,
    last_change: Option<change_set::ChangeSet>,
}

/// Cloning a document (undo/redo snapshots take one per edit) must stay cheap:
/// only the text and metadata are copied, never the derived caches. The clone
/// lazily recomputes derived state if it is ever rendered.
impl Clone for MarkdownDocument {
    fn clone(&self) -> Self {
        Self {
            instance_id: self.instance_id,
            text: self.text.clone(),
            path: self.path.clone(),
            dirty: self.dirty,
            disk_identity: self.disk_identity.clone(),
            punctuation_adjacent_bold: self.punctuation_adjacent_bold,
            text_version: self.text_version,
            cached_preview_blocks: std::cell::RefCell::new(None),
            cached_visual_blocks: std::cell::RefCell::new(None),
            cached_outline: std::cell::RefCell::new(None),
            cached_stats: std::cell::RefCell::new(None),
            cached_basic_stats: std::cell::RefCell::new(None),
            cached_line_count: std::cell::Cell::new(None),
            source_mapped_cache: std::cell::RefCell::new(None),
            pending_source_edits: std::cell::RefCell::new(source_mapped::PendingSourceEdits::Full),
            mutation_sequence: self.mutation_sequence,
            // Undo snapshots are authored-state clones, not diagnostic logs.
            mutation_journal: VecDeque::new(),
            last_change: None,
        }
    }
}

/// Diagnostic work attributed to one VisualBlock cache read. Elapsed stages
/// are informational; candidate checks are deterministic work evidence.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VisualDerivationProfile {
    pub cache_hit: bool,
    pub semantic_update: Duration,
    pub visual_build: Duration,
    pub identity_reconcile: Duration,
    pub preview_blocks: usize,
    pub visual_blocks: usize,
    pub identity_candidates: usize,
    pub rebuilt_visual_blocks: usize,
    pub reused_visual_blocks: usize,
}

/// A value paired with the `text_version` it was computed for. A request with
/// a matching version reuses the stored value; any text mutation bumps the
/// version and discards stale caches.
#[derive(Debug, Clone)]
struct Cached<T> {
    version: u64,
    value: T,
}

impl Default for MarkdownDocument {
    fn default() -> Self {
        Self::new()
    }
}

struct OutlineHeadingDraft {
    level: u8,
    offset: usize,
    authored_id: Option<String>,
    title: String,
    anchor_text: Option<String>,
}

impl OutlineHeadingDraft {
    fn new(level: u8, offset: usize, authored_id: Option<&str>) -> Self {
        Self {
            level,
            offset,
            authored_id: authored_id.filter(|id| !id.is_empty()).map(str::to_owned),
            title: String::new(),
            anchor_text: None,
        }
    }

    fn push_text(&mut self, value: &str) {
        self.title.push_str(value);
        if let Some(anchor_text) = &mut self.anchor_text {
            anchor_text.push_str(value);
        }
    }

    fn push_math(&mut self, latex: &str) {
        // Preserve the fragment targets that were derived before formulas
        // appeared in outline labels.
        if self.authored_id.is_none() && self.anchor_text.is_none() {
            self.anchor_text = Some(self.title.clone());
        }
        self.title.push_str(&math::outline_math_text(latex));
    }

    fn finish(self) -> Heading {
        Heading {
            level: self.level,
            offset: self.offset,
            anchor: heading_anchor_base(
                self.authored_id.as_deref(),
                self.anchor_text.as_deref().unwrap_or(&self.title),
            ),
            title: self.title,
        }
    }
}

pub(crate) fn markdown_body_and_offset(text: &str) -> (&str, usize) {
    let bom_len = if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    split_front_matter(&text[bom_len..])
        .map(|(_, body_start)| (&text[bom_len + body_start..], bom_len + body_start))
        .unwrap_or((&text[bom_len..], bom_len))
}

impl MarkdownDocument {
    fn next_instance_id() -> DocumentInstanceId {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        DocumentInstanceId(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// Monotonic counter shared across every `MarkdownDocument` instance so
    /// that freshly created/opened documents never reuse an older document's
    /// `text_version`. The editor caches derived values (wrapped-text layout,
    /// shared text handle) keyed on `version()`; if a brand-new document
    /// restarted at `0`, it could collide with a stale cache entry left by the
    /// previous document and render a blank editor even though the preview
    /// (which reads `text()` directly) showed the new content.
    fn next_text_version() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    }

    fn with_state(text: String, path: Option<PathBuf>, dirty: bool) -> Self {
        Self {
            instance_id: Self::next_instance_id(),
            text,
            path,
            dirty,
            disk_identity: None,
            punctuation_adjacent_bold: false,
            text_version: Self::next_text_version(),
            cached_preview_blocks: std::cell::RefCell::new(None),
            cached_visual_blocks: std::cell::RefCell::new(None),
            cached_outline: std::cell::RefCell::new(None),
            cached_stats: std::cell::RefCell::new(None),
            cached_basic_stats: std::cell::RefCell::new(None),
            cached_line_count: std::cell::Cell::new(None),
            source_mapped_cache: std::cell::RefCell::new(None),
            pending_source_edits: std::cell::RefCell::new(source_mapped::PendingSourceEdits::Full),
            mutation_sequence: 0,
            mutation_journal: VecDeque::with_capacity(MUTATION_JOURNAL_CAPACITY),
            last_change: None,
        }
    }

    pub fn new() -> Self {
        Self::with_state(String::new(), None, false)
    }

    pub fn from_text(text: impl Into<String>) -> Self {
        Self::with_state(text.into(), None, false)
    }

    pub fn recovered(text: impl Into<String>, path: Option<PathBuf>) -> Self {
        Self::with_state(text.into(), path, true)
    }

    pub fn recovered_with_identity(
        text: impl Into<String>,
        path: Option<PathBuf>,
        disk_identity: Option<DiskIdentity>,
    ) -> Self {
        let mut document = Self::with_state(text.into(), path, true);
        document.disk_identity = disk_identity;
        document
    }

    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let (text, identity) = read_document_source(path)?;
        Ok(Self::from_loaded(text, path.to_path_buf(), identity))
    }

    /// Rebuilds a document from [`read_document_source`] output, producing
    /// exactly what [`MarkdownDocument::open`] would for the same bytes. This
    /// is the UI-thread half of an open whose read ran on a background thread.
    pub fn from_loaded(text: String, path: PathBuf, identity: DiskIdentity) -> Self {
        let mut document = Self::with_state(text, Some(path), false);
        document.disk_identity = Some(identity);
        document
    }

    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?
            .clone();
        with_document_write_lock(&path, || match self.check_disk_state()? {
            DiskState::Unchanged => self.write_to_path(&path),
            DiskState::Modified => Err(external_change_error(&path, false)),
            DiskState::Missing => Err(external_change_error(&path, true)),
        })
    }

    /// Explicitly replaces the current destination even when its on-disk
    /// identity diverged. Callers must obtain user confirmation first.
    pub fn force_save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?
            .clone();
        with_document_write_lock(&path, || self.write_to_path(&path))
    }

    fn write_to_path(&mut self, path: &Path) -> io::Result<()> {
        publish_document(path, self.text.as_bytes(), true)?;
        self.disk_identity = Some(DiskIdentity::for_bytes(path, self.text.as_bytes())?);
        self.dirty = false;
        Ok(())
    }

    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        with_document_write_lock(path, || {
            self.write_to_path(path)?;
            self.path = Some(path.to_path_buf());
            Ok(())
        })
    }

    /// A deferred Save As must not replace a file that appeared while Git
    /// owned the destination. Publish with create-only semantics even when
    /// another process races the final rename.
    pub fn save_as_new(&mut self, path: &Path) -> io::Result<()> {
        with_document_write_lock(path, || {
            publish_document(path, self.text.as_bytes(), false)?;
            self.disk_identity = Some(DiskIdentity::for_bytes(path, self.text.as_bytes())?);
            self.path = Some(path.to_path_buf());
            self.dirty = false;
            Ok(())
        })
    }

    pub fn disk_identity(&self) -> Option<&DiskIdentity> {
        self.disk_identity.as_ref()
    }

    /// Checks the current destination against the bytes opened or last saved.
    /// Metadata-only touches are accepted and refresh the cheap identity.
    pub fn check_disk_state(&mut self) -> io::Result<DiskState> {
        let Some(path) = self.path.as_ref() else {
            return Ok(DiskState::Unchanged);
        };
        if !path.exists() {
            return Ok(DiskState::Missing);
        }
        let Some(known) = self.disk_identity.as_ref() else {
            return Ok(DiskState::Modified);
        };
        if known.metadata_matches(path)? {
            return Ok(DiskState::Unchanged);
        }
        let (current, _) = DiskIdentity::read(path)?;
        if current.digest == known.digest {
            self.disk_identity = Some(current);
            Ok(DiskState::Unchanged)
        } else {
            Ok(DiskState::Modified)
        }
    }

    /// Reloads the destination as the new clean canonical source. The read is
    /// synchronous, so the reload is inherently bound to the current
    /// document generation; the checked boundary still attributes it.
    pub fn reload_from_disk(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?
            .clone();
        let (text, identity) = read_document_source(&path)?;
        let target = self.instance_id;
        let version = self.text_version;
        let _ = self.apply_external_reload_checked(target, version, text, identity);
        Ok(())
    }

    /// Applies an external reload whose read ran off the UI thread; test
    /// convenience equivalent of the synchronous [`Self::reload_from_disk`].
    /// Production reloads carry the document generation they were captured
    /// against through [`Self::apply_external_reload_checked`].
    #[doc(hidden)]
    pub fn apply_external_reload(&mut self, text: String, identity: DiskIdentity) {
        let target = self.instance_id;
        let version = self.text_version;
        let _ = self.apply_external_reload_checked(target, version, text, identity);
    }

    pub fn apply_external_reload_checked(
        &mut self,
        target: DocumentInstanceId,
        expected_version: u64,
        text: String,
        identity: DiskIdentity,
    ) -> Result<MutationReceipt, MutationRejection> {
        let mutation = CheckedMutation::whole(
            target,
            expected_version,
            MutationOrigin::ExternalReload,
            text,
        );
        let receipt = self.apply_checked_mutation(mutation)?;
        self.dirty = false;
        self.disk_identity = Some(identity);
        Ok(receipt)
    }

    pub fn apply_external_move_checked(
        &mut self,
        target: DocumentInstanceId,
        expected_version: u64,
        path: PathBuf,
        text: String,
        identity: DiskIdentity,
    ) -> Result<MutationReceipt, MutationRejection> {
        let receipt =
            self.apply_external_reload_checked(target, expected_version, text, identity)?;
        self.path = Some(path);
        Ok(receipt)
    }

    /// Records the destination identity a background write or check produced.
    /// When `clean`, the in-memory text is exactly what that identity
    /// describes, so the dirty flag clears; otherwise later edits keep the
    /// document dirty while the identity still reflects our own write (so the
    /// external-change poll does not mistake it for a foreign modification).
    pub fn record_disk_identity(&mut self, identity: DiskIdentity, clean: bool) {
        self.disk_identity = Some(identity);
        if clean {
            self.dirty = false;
        }
    }

    pub fn export_to(
        &self,
        path: impl AsRef<Path>,
        format: ExportFormat,
    ) -> io::Result<ExportBackend> {
        self.export_to_with(path, format, &ExportPreferences::default(), &HashMap::new())
            .map(|outcome| outcome.backend)
    }

    /// Exports with explicit export settings (the app passes the `[export]`
    /// config values). Returns which backend produced the file: PDF/DOCX
    /// follow the backend preference — `pandoc` tries the Typune pandoc
    /// engine first and falls back to the built-in writers on any failure,
    /// `builtin` (the default) writes through the built-in writers without
    /// spawning pandoc — and every other format is always built-in. When the
    /// engine was attempted and failed, the outcome carries the failure
    /// category for status-bar disclosure. `remote_images` carries the
    /// export flow's prefetched remote-image bytes (keyed by source URL);
    /// the built-in DOCX writer embeds them, URLs missing from the map keep
    /// the text fallback.
    pub fn export_to_with(
        &self,
        path: impl AsRef<Path>,
        format: ExportFormat,
        settings: &ExportPreferences,
        remote_images: &HashMap<String, Vec<u8>>,
    ) -> io::Result<ExportOutcome> {
        let path = path.as_ref();
        if matches!(format, ExportFormat::Docx | ExportFormat::Pdf) {
            delivery::check_destination(self, path)?;
        }
        let engine_ok = || ExportOutcome {
            backend: ExportBackend::PandocEngine,
            engine_failure: None,
        };
        let builtin = |engine_failure| ExportOutcome {
            backend: ExportBackend::BuiltIn,
            engine_failure,
        };
        match format {
            ExportFormat::Markdown => {
                publish_document(path, self.text.as_bytes(), true)?;
                Ok(builtin(None))
            }
            ExportFormat::Html => {
                fs::write(path, self.render_html_document())?;
                Ok(builtin(None))
            }
            ExportFormat::PlainHtml => {
                fs::write(path, self.render_plain_html_document())?;
                Ok(builtin(None))
            }
            ExportFormat::Pdf => {
                match if settings.backend == ExportBackendPreference::Pandoc {
                    export::engine_pdf(&self.text, settings, self.path().and_then(Path::parent))
                } else {
                    Err(EngineFailureCategory::BinaryMissing)
                } {
                    Ok(bytes) => {
                        atomic_write(path, bytes)?;
                        Ok(engine_ok())
                    }
                    Err(failure) => {
                        let ir = export::build_pdf_ir(
                            self,
                            &settings.pdf,
                            self.path().and_then(Path::parent),
                            remote_images,
                        );
                        let bytes = markion_pdf::render(&ir)
                            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
                        atomic_write(path, bytes)?;
                        // Only the pandoc preference attempted the engine, so
                        // only it reports a real failure category.
                        Ok(builtin(
                            (settings.backend == ExportBackendPreference::Pandoc)
                                .then_some(failure),
                        ))
                    }
                }
            }
            ExportFormat::Latex => {
                fs::write(path, self.render_latex_document())?;
                Ok(builtin(None))
            }
            ExportFormat::Docx => {
                match if settings.backend == ExportBackendPreference::Pandoc {
                    export::engine_docx(&self.text, settings, self.path().and_then(Path::parent))
                } else {
                    Err(EngineFailureCategory::BinaryMissing)
                } {
                    Ok(bytes) => {
                        atomic_write(path, bytes)?;
                        Ok(engine_ok())
                    }
                    Err(failure) => {
                        write_docx(path, self, &settings.docx, remote_images)?;
                        // Only the pandoc preference attempted the engine, so
                        // only it reports a real failure category.
                        Ok(builtin(
                            (settings.backend == ExportBackendPreference::Pandoc)
                                .then_some(failure),
                        ))
                    }
                }
            }
            ExportFormat::Png => {
                write_image_export(path, self, settings, image::ImageFormat::Png)?;
                Ok(builtin(None))
            }
            ExportFormat::Jpeg => {
                write_image_export(path, self, settings, image::ImageFormat::Jpeg)?;
                Ok(builtin(None))
            }
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn instance_id(&self) -> DocumentInstanceId {
        self.instance_id
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// A draft has no disk identity to compare against. Only a history
    /// entry captured as a clean untitled document can make it clean again.
    /// A subsequent Save As takes precedence over that earlier state.
    pub fn refresh_dirty_after_history(&mut self, was_clean_untitled: bool) {
        if self.path.is_none() {
            self.dirty = !was_clean_untitled;
        } else {
            self.refresh_dirty_against_known_disk();
        }
    }

    /// Recomputes `dirty` against the last-known destination identity without
    /// touching the filesystem. The identity's digest describes the bytes last
    /// read from or written to the destination, and the external-change poll
    /// keeps it current when the file changes underneath — so this stays pure
    /// in-memory work on the undo/redo path, where the previous
    /// implementation re-read the whole file on the UI thread every step.
    pub fn refresh_dirty_against_known_disk(&mut self) {
        if self.path.is_none() {
            return;
        }
        self.dirty = match &self.disk_identity {
            Some(identity) => content_digest(self.text.as_bytes()) != identity.digest,
            None => true,
        };
    }

    pub fn front_matter(&self) -> Result<Option<YamlFrontMatter>, FrontMatterError> {
        let Some((raw, _body_start)) = split_front_matter(&self.text) else {
            return Ok(None);
        };
        parse_front_matter(raw).map(Some)
    }

    pub fn body_text(&self) -> &str {
        self.body_text_and_offset().0
    }

    fn body_text_and_offset(&self) -> (&str, usize) {
        markdown_body_and_offset(&self.text)
    }

    /// Prepare an exact range edit against the current canonical source.
    /// Invalid ranges are deliberately retained in the envelope so applying
    /// it records a typed rejection instead of silently clamping.
    pub fn prepare_range_mutation(
        &self,
        origin: MutationOrigin,
        range: Range<usize>,
        replacement: impl Into<String>,
    ) -> CheckedMutation {
        let expected_source = self.text.get(range.clone()).unwrap_or_default().to_string();
        CheckedMutation::range(
            self.instance_id,
            self.text_version,
            origin,
            range,
            expected_source,
            replacement,
        )
    }

    pub fn prepare_whole_mutation(
        &self,
        origin: MutationOrigin,
        replacement: impl Into<String>,
    ) -> CheckedMutation {
        CheckedMutation::whole(self.instance_id, self.text_version, origin, replacement)
    }

    pub fn mutation_journal(&self) -> Vec<MutationJournalEntry> {
        self.mutation_journal.iter().cloned().collect()
    }

    /// Lightweight mutation events after `sequence`, retained only within the
    /// bounded journal. Consumers detect a leading sequence gap and
    /// invalidate tracked state rather than attempting fuzzy recovery.
    pub fn mutation_journal_since(&self, sequence: u64) -> Vec<MutationJournalEntry> {
        self.mutation_journal
            .iter()
            .filter(|entry| entry.sequence > sequence)
            .cloned()
            .collect()
    }

    pub fn mutation_sequence(&self) -> u64 {
        self.mutation_sequence
    }

    pub fn mutation_journal_len(&self) -> usize {
        self.mutation_journal.len()
    }

    fn push_mutation_journal(&mut self, entry: MutationJournalEntry) {
        if self.mutation_journal.len() == MUTATION_JOURNAL_CAPACITY {
            self.mutation_journal.pop_front();
        }
        let rejected = entry.rejection;
        self.mutation_journal.push_back(entry.clone());
        if let Some(reason) = rejected {
            tracing::error!(
                target: "markion::mutation",
                sequence = entry.sequence,
                document = entry.document.get(),
                origin = ?entry.origin,
                expected_version = entry.expected_version,
                current_version = entry.before_version,
                range = ?entry.range,
                replaced_len = entry.replaced_len,
                replacement_len = entry.replacement_len,
                reason = ?reason,
                journal = ?self.mutation_journal,
                "canonical mutation rejected; bounded content-free journal follows"
            );
        } else {
            tracing::debug!(
                target: "markion::mutation",
                sequence = entry.sequence,
                document = entry.document.get(),
                origin = ?entry.origin,
                before_version = entry.before_version,
                after_version = entry.after_version,
                range = ?entry.range,
                replaced_len = entry.replaced_len,
                replacement_len = entry.replacement_len,
                "canonical mutation accepted"
            );
        }
    }

    fn reject_checked_mutation(
        &mut self,
        mut entry: MutationJournalEntry,
        reason: MutationRejectionReason,
    ) -> Result<MutationReceipt, MutationRejection> {
        entry.rejection = Some(reason);
        self.push_mutation_journal(entry.clone());
        Err(MutationRejection {
            sequence: entry.sequence,
            reason,
            expected_version: entry.expected_version,
            current_version: entry.before_version,
        })
    }

    /// Validate and apply one attributable canonical text mutation.
    pub fn apply_checked_mutation(
        &mut self,
        mutation: CheckedMutation,
    ) -> Result<MutationReceipt, MutationRejection> {
        self.mutation_sequence = self.mutation_sequence.wrapping_add(1).max(1);
        let sequence = self.mutation_sequence;
        let before_version = self.text_version;
        let (range, replaced_len, replacement_len, expected_fingerprint, replacement_fingerprint) =
            match &mutation.edit {
                CheckedMutationEdit::Range {
                    range,
                    expected_source,
                    replacement,
                } => (
                    Some(range.clone()),
                    expected_source.len(),
                    replacement.len(),
                    mutation_fingerprint(expected_source),
                    mutation_fingerprint(replacement),
                ),
                CheckedMutationEdit::Whole { replacement } => (
                    None,
                    self.text.len(),
                    replacement.len(),
                    mutation_fingerprint(&self.text),
                    mutation_fingerprint(replacement),
                ),
            };
        let mut entry = MutationJournalEntry {
            sequence,
            document: self.instance_id,
            origin: mutation.origin,
            expected_version: mutation.expected_version,
            before_version,
            after_version: before_version,
            range,
            replaced_len,
            replacement_len,
            expected_fingerprint,
            observed_fingerprint: None,
            replacement_fingerprint,
            rejection: None,
        };

        if mutation.target != self.instance_id {
            return self.reject_checked_mutation(entry, MutationRejectionReason::WrongDocument);
        }
        if mutation.expected_version != before_version {
            return self.reject_checked_mutation(entry, MutationRejectionReason::StaleVersion);
        }

        let mut changes = None;
        let changed = match mutation.edit {
            CheckedMutationEdit::Range {
                range,
                expected_source,
                replacement,
            } => {
                if range.start > range.end {
                    return self
                        .reject_checked_mutation(entry, MutationRejectionReason::ReversedRange);
                }
                if range.end > self.text.len() {
                    return self
                        .reject_checked_mutation(entry, MutationRejectionReason::OutOfBounds);
                }
                if !self.text.is_char_boundary(range.start)
                    || !self.text.is_char_boundary(range.end)
                {
                    return self.reject_checked_mutation(
                        entry,
                        MutationRejectionReason::InvalidUtf8Boundary,
                    );
                }
                let observed = &self.text[range.clone()];
                entry.observed_fingerprint = Some(mutation_fingerprint(observed));
                if observed != expected_source {
                    return self
                        .reject_checked_mutation(entry, MutationRejectionReason::SourceMismatch);
                }
                if observed == replacement {
                    false
                } else {
                    changes = Some(change_set::ChangeSet::range(
                        &self.text,
                        range.clone(),
                        &replacement,
                        before_version,
                    ));
                    self.replace_source_range_unchecked(range, &replacement);
                    true
                }
            }
            CheckedMutationEdit::Whole { replacement } => {
                if !mutation.origin.allows_whole_document() {
                    return self.reject_checked_mutation(
                        entry,
                        MutationRejectionReason::UnauthorizedWholeDocument,
                    );
                }
                entry.observed_fingerprint = Some(mutation_fingerprint(&self.text));
                if self.text == replacement {
                    false
                } else {
                    changes = Some(change_set::ChangeSet::whole(
                        self.text.len(),
                        replacement.len(),
                        before_version,
                    ));
                    self.text = replacement;
                    self.invalidate_derived();
                    true
                }
            }
        };

        if let Some(change) = changes.as_mut() {
            change.after_version = self.text_version;
        }
        if changed {
            self.last_change = changes.clone();
        }
        entry.after_version = self.text_version;
        self.push_mutation_journal(entry);
        Ok(MutationReceipt {
            sequence,
            document: self.instance_id,
            origin: mutation.origin,
            before_version,
            after_version: self.text_version,
            changed,
            changes,
        })
    }

    pub fn last_change_set(&self) -> Option<&change_set::ChangeSet> {
        self.last_change
            .as_ref()
            .filter(|change| change.after_version == self.text_version)
    }

    /// Whole-document replacement attributed to the trusted origin. Test and
    /// benchmark convenience only: production code must go through an
    /// authorized lifecycle origin (`Undo`, `Redo`, `ExternalReload`,
    /// `Recovery`, …) so every canonical write is attributable to a real
    /// operation. `production_code_cannot_bypass_checked_mutations` audits
    /// this repository for production call sites.
    #[doc(hidden)]
    pub fn set_text(&mut self, text: impl Into<String>) {
        let mutation = self.prepare_whole_mutation(MutationOrigin::Trusted, text);
        let _ = self.apply_checked_mutation(mutation);
    }

    /// Clamping insert attributed to the trusted origin. Test and benchmark
    /// convenience only; production edits supply an explicit origin through
    /// [`MarkdownDocument::prepare_range_mutation`].
    #[doc(hidden)]
    pub fn insert(&mut self, byte_index: usize, text: &str) {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        let mutation =
            self.prepare_range_mutation(MutationOrigin::Trusted, index..index, text.to_string());
        let _ = self.apply_checked_mutation(mutation);
    }

    /// Clamping range replacement attributed to the trusted origin. Test and
    /// benchmark convenience only: production call sites validate their own
    /// ranges and submit checked mutations so an invalid range is rejected,
    /// not silently clamped into the wrong edit.
    /// `production_code_cannot_bypass_checked_mutations` audits this
    /// repository for production call sites.
    #[doc(hidden)]
    pub fn replace_range(&mut self, range: std::ops::Range<usize>, text: &str) {
        let start = clamp_to_char_boundary(&self.text, range.start);
        let end = clamp_to_char_boundary(&self.text, range.end).max(start);
        let mutation =
            self.prepare_range_mutation(MutationOrigin::Trusted, start..end, text.to_string());
        let _ = self.apply_checked_mutation(mutation);
    }

    fn replace_source_range_unchecked(&mut self, range: Range<usize>, replacement: &str) {
        let old_version = self.text_version;
        let new_version = old_version.wrapping_add(1);
        let next_line_count = self
            .cached_line_count
            .get()
            .filter(|(version, _)| *version == old_version)
            .map(|(_, count)| {
                (
                    new_version,
                    count
                        - self.text[range.clone()]
                            .bytes()
                            .filter(|&b| b == b'\n')
                            .count()
                        + replacement.bytes().filter(|&b| b == b'\n').count(),
                )
            });
        let next_stats = self
            .cached_basic_stats
            .borrow()
            .as_ref()
            .filter(|cached| cached.version == old_version)
            .map(|cached| Cached {
                version: new_version,
                value: incremental_stats::after_edit(
                    &self.text,
                    range.clone(),
                    replacement,
                    cached.value,
                ),
            });
        let edit = source_mapped::SourceEdit::new(
            &self.text,
            range.clone(),
            replacement.len(),
            old_version,
            new_version,
        );
        self.text.replace_range(range, replacement);
        self.dirty = true;
        self.text_version = new_version;
        *self.cached_preview_blocks.borrow_mut() = None;
        *self.cached_outline.borrow_mut() = None;
        *self.cached_stats.borrow_mut() = None;
        *self.cached_basic_stats.borrow_mut() = next_stats;
        self.cached_line_count.set(next_line_count);
        if let Some(edit) = edit {
            self.pending_source_edits.borrow_mut().record(edit);
        } else {
            *self.pending_source_edits.borrow_mut() = source_mapped::PendingSourceEdits::Full;
        }
    }

    fn apply_current_range(
        &mut self,
        origin: MutationOrigin,
        range: Range<usize>,
        replacement: impl Into<String>,
    ) -> MutationReceipt {
        let mutation = self.prepare_range_mutation(origin, range, replacement);
        self.apply_checked_mutation(mutation)
            .expect("internally derived mutation must remain current and exact")
    }

    /// Collapse a trusted in-memory transformation into one exact canonical
    /// splice so multi-line formatting still advances the version once and is
    /// covered by the same mutation contract.
    fn apply_transformed_text(
        &mut self,
        origin: MutationOrigin,
        transformed: String,
    ) -> Option<MutationReceipt> {
        if transformed == self.text {
            return None;
        }
        let old = self.text.as_bytes();
        let new = transformed.as_bytes();
        let mut prefix = 0;
        while prefix < old.len().min(new.len()) && old[prefix] == new[prefix] {
            prefix += 1;
        }
        while prefix > 0
            && (!self.text.is_char_boundary(prefix) || !transformed.is_char_boundary(prefix))
        {
            prefix -= 1;
        }
        let mut suffix = 0;
        let suffix_limit = old.len().min(new.len()).saturating_sub(prefix);
        while suffix < suffix_limit && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix] {
            suffix += 1;
        }
        while suffix > 0
            && (!self.text.is_char_boundary(self.text.len() - suffix)
                || !transformed.is_char_boundary(transformed.len() - suffix))
        {
            suffix -= 1;
        }
        let replacement = transformed[prefix..transformed.len() - suffix].to_string();
        Some(self.apply_current_range(origin, prefix..self.text.len() - suffix, replacement))
    }

    /// Marks the document as modified and discards any cached derived state.
    /// Called from every text mutation so the version-gated caches always
    /// reflect the current text.
    fn invalidate_derived(&mut self) {
        self.dirty = true;
        self.text_version = self.text_version.wrapping_add(1);
        self.clear_derived_caches();
    }

    /// Drop derived Markdown caches without treating this as an edit.
    ///
    /// Used when an inactive tab goes dormant: text, path, dirty, and
    /// `text_version` are unchanged so selection/undo stay valid and
    /// reactivation rebuilds through the existing lazy accessors.
    pub fn evict_derived_caches(&mut self) {
        self.clear_derived_caches();
    }

    pub fn punctuation_adjacent_bold(&self) -> bool {
        self.punctuation_adjacent_bold
    }

    /// Invalidate parsed state without recording a Markdown edit.
    pub fn set_punctuation_adjacent_bold(&mut self, enabled: bool) {
        if self.punctuation_adjacent_bold != enabled {
            self.punctuation_adjacent_bold = enabled;
            self.clear_derived_caches();
        }
    }

    fn clear_derived_caches(&mut self) {
        *self.cached_preview_blocks.borrow_mut() = None;
        *self.cached_visual_blocks.borrow_mut() = None;
        *self.cached_outline.borrow_mut() = None;
        *self.cached_stats.borrow_mut() = None;
        *self.cached_basic_stats.borrow_mut() = None;
        self.cached_line_count.set(None);
        *self.source_mapped_cache.borrow_mut() = None;
        *self.pending_source_edits.borrow_mut() = source_mapped::PendingSourceEdits::Full;
    }

    /// Monotonically increasing counter bumped by every text mutation. Callers
    /// can key their own derived caches on this value.
    pub fn version(&self) -> u64 {
        self.text_version
    }

    /// Observational retained-size breakdown. Reads existing derived caches
    /// without calling the deriving accessors, so an unpopulated cache reports
    /// zero and stays unpopulated.
    pub fn memory_breakdown(&self) -> DocumentMemoryBreakdown {
        use document_memory::{
            DocumentMemorySite, headings_bytes, preview_blocks_bytes, visual_blocks_bytes,
        };

        let mut sites = Vec::new();

        sites.push(DocumentMemorySite {
            name: "mutation_journal",
            estimated_bytes: self
                .mutation_journal
                .capacity()
                .saturating_mul(std::mem::size_of::<MutationJournalEntry>()),
            item_count: self.mutation_journal.len(),
            populated: !self.mutation_journal.is_empty(),
        });

        let preview = self.cached_preview_blocks.borrow();
        let preview_populated = preview
            .as_ref()
            .is_some_and(|cached| cached.version == self.text_version);
        let (preview_bytes, preview_count) = if preview_populated {
            let blocks = &preview.as_ref().unwrap().value;
            (preview_blocks_bytes(blocks), blocks.len())
        } else {
            (0, 0)
        };
        sites.push(DocumentMemorySite {
            name: "preview_blocks",
            estimated_bytes: preview_bytes,
            item_count: preview_count,
            populated: preview_populated,
        });
        drop(preview);

        let visual = self.cached_visual_blocks.borrow();
        let visual_populated = visual
            .as_ref()
            .is_some_and(|cached| cached.version == self.text_version);
        let (visual_bytes, visual_count) = if visual_populated {
            let blocks = &visual.as_ref().unwrap().value;
            (visual_blocks_bytes(blocks), blocks.len())
        } else {
            (0, 0)
        };
        sites.push(DocumentMemorySite {
            name: "visual_blocks",
            estimated_bytes: visual_bytes,
            item_count: visual_count,
            populated: visual_populated,
        });
        drop(visual);

        let outline = self.cached_outline.borrow();
        let outline_populated = outline
            .as_ref()
            .is_some_and(|cached| cached.version == self.text_version);
        let (outline_bytes, outline_count) = if outline_populated {
            let headings = &outline.as_ref().unwrap().value;
            (headings_bytes(headings), headings.len())
        } else {
            (0, 0)
        };
        sites.push(DocumentMemorySite {
            name: "outline",
            estimated_bytes: outline_bytes,
            item_count: outline_count,
            populated: outline_populated,
        });
        drop(outline);

        let stats = self.cached_stats.borrow();
        let stats_populated = stats
            .as_ref()
            .is_some_and(|cached| cached.version == self.text_version);
        sites.push(DocumentMemorySite {
            name: "stats",
            estimated_bytes: if stats_populated {
                std::mem::size_of::<DocumentStats>()
            } else {
                0
            },
            item_count: usize::from(stats_populated),
            populated: stats_populated,
        });
        drop(stats);

        let basic_stats = self.cached_basic_stats.borrow();
        let basic_stats_populated = basic_stats
            .as_ref()
            .is_some_and(|cached| cached.version == self.text_version);
        sites.push(DocumentMemorySite {
            name: "basic_stats",
            estimated_bytes: if basic_stats_populated {
                std::mem::size_of::<DocumentBasicStats>()
            } else {
                0
            },
            item_count: usize::from(basic_stats_populated),
            populated: basic_stats_populated,
        });
        drop(basic_stats);

        let line_count_populated = self
            .cached_line_count
            .get()
            .is_some_and(|(version, _)| version == self.text_version);
        sites.push(DocumentMemorySite {
            name: "line_count",
            estimated_bytes: if line_count_populated {
                std::mem::size_of::<usize>()
            } else {
                0
            },
            item_count: usize::from(line_count_populated),
            populated: line_count_populated,
        });

        let source_mapped = self.source_mapped_cache.borrow();
        let source_mapped_populated = source_mapped
            .as_ref()
            .is_some_and(|cache| cache.version == self.text_version);
        let (source_mapped_bytes, region_count) = if source_mapped_populated {
            source_mapped.as_ref().unwrap().estimated_bytes()
        } else {
            (0, 0)
        };
        sites.push(DocumentMemorySite {
            name: "source_mapped_cache",
            estimated_bytes: source_mapped_bytes,
            item_count: region_count,
            populated: source_mapped_populated,
        });

        DocumentMemoryBreakdown {
            text_bytes: self.text.len(),
            sites,
        }
    }

    /// Image URLs reachable from already-populated derived caches only.
    pub fn retained_image_refs(&self) -> Vec<String> {
        use document_memory::{image_refs_from_preview, image_refs_from_visual};
        let mut urls = Vec::new();
        if let Some(cached) = self.cached_preview_blocks.borrow().as_ref()
            && cached.version == self.text_version
        {
            image_refs_from_preview(&cached.value, &mut urls);
        }
        if let Some(cached) = self.cached_visual_blocks.borrow().as_ref()
            && cached.version == self.text_version
        {
            image_refs_from_visual(&cached.value, &mut urls);
        }
        urls.sort();
        urls.dedup();
        urls
    }

    /// Authored image destinations in the current document, collected through
    /// the same pulldown-cmark options and raw-HTML image semantics used by
    /// Markion's preview. This explicit export-time scan is intentionally not
    /// stored in or wired to the per-keystroke derived caches.
    pub fn publishing_image_references(&self) -> Vec<String> {
        let mut urls = Vec::new();
        for event in Parser::new_ext(self.body_text(), markdown_options()) {
            match event {
                Event::Start(Tag::Image { dest_url, .. }) => urls.push(dest_url.to_string()),
                Event::Html(html) | Event::InlineHtml(html) => {
                    urls.extend(html_preview_parts(&html).into_iter().filter_map(|part| {
                        if let HtmlPreviewPart::Image { url, .. } = part {
                            Some(url)
                        } else {
                            None
                        }
                    }));
                }
                _ => {}
            }
        }
        urls.sort();
        urls.dedup();
        urls
    }

    /// Structured source occurrences for explicit image operations. This is a
    /// command-time scan and is deliberately separate from per-version render
    /// caches.
    pub fn image_occurrence_scan(&self) -> ImageOccurrenceScan {
        let (body, base) = self.body_text_and_offset();
        image_operations::scan_image_occurrences(body, base)
    }

    /// Byte ranges of every image destination — Markdown inline-image spans
    /// and raw-HTML `<img src>` values — whose parsed destination equals one
    /// of `urls`, paired with the matched URL. Like the publishing export
    /// scan this is a command-time pass, deliberately outside the
    /// per-version derived caches.
    pub fn image_destination_matches<'a>(
        &self,
        urls: &'a std::collections::HashSet<&str>,
    ) -> Vec<(Range<usize>, &'a str)> {
        let mut matches = Vec::new();
        for occurrence in self.image_occurrence_scan().occurrences {
            let Some(matched) = urls.get(occurrence.semantic_url.as_str()) else {
                continue;
            };
            if let Some(range) = occurrence.destination_range {
                matches.push((range, *matched));
            }
        }
        matches.sort_by_key(|(range, _)| range.start);
        matches
    }

    /// Rewrites the destinations of Markdown inline images and raw-HTML
    /// `<img>` sources whose parsed destination matches a key in
    /// `replacements`, collapsing every rewrite into one exact splice so the
    /// version advances exactly once. Plain links are never touched. Returns
    /// the number of destination occurrences rewritten.
    pub fn rewrite_image_destinations(&mut self, replacements: &[(String, String)]) -> usize {
        let urls: std::collections::HashSet<&str> =
            replacements.iter().map(|(url, _)| url.as_str()).collect();
        let matches = self.image_destination_matches(&urls);
        if matches.is_empty() {
            return 0;
        }
        let mut transformed = self.text.clone();
        let mut rewritten = 0usize;
        for (range, matched) in matches.iter().rev() {
            if let Some((_, replacement)) = replacements.iter().find(|(url, _)| url == matched) {
                transformed.replace_range(range.clone(), replacement);
                rewritten += 1;
            }
        }
        if rewritten > 0 {
            self.apply_transformed_text(MutationOrigin::SearchReplaceAll, transformed);
        }
        rewritten
    }

    /// Number of logical lines (newline count + 1), cached per text version.
    /// The editor layout asks for this every frame.
    pub fn line_count(&self) -> usize {
        if let Some((version, count)) = self.cached_line_count.get()
            && version == self.text_version
        {
            return count;
        }
        let count = self.text.bytes().filter(|byte| *byte == b'\n').count() + 1;
        self.cached_line_count.set(Some((self.text_version, count)));
        count
    }

    /// Return the one-based logical line and Unicode-scalar column for a byte
    /// offset, clamping invalid UTF-8 positions to the preceding boundary.
    pub fn line_column_at(&self, offset: usize) -> (usize, usize) {
        // The status bar asks for this every frame. Edits already maintain a
        // versioned logical line count, so scan the shorter side near EOF.
        let offset = clamp_to_char_boundary(&self.text, offset);
        if offset <= self.text.len() / 2 {
            return crate::text_util::line_column_at(&self.text, offset);
        }
        let remaining = self.text[offset..].bytes().filter(|&b| b == b'\n').count();
        let column = self.text[self.line_start_at(offset)..offset]
            .chars()
            .count()
            + 1;
        (self.line_count() - remaining, column)
    }

    pub fn line_start_at(&self, byte_index: usize) -> usize {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        self.text[..index].rfind('\n').map_or(0, |index| index + 1)
    }

    pub fn line_end_at(&self, byte_index: usize) -> usize {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        self.text[index..]
            .find('\n')
            .map_or(self.text.len(), |line_end| index + line_end)
    }

    pub fn paragraph_range_at(&self, byte_index: usize) -> Range<usize> {
        paragraph_range_at(&self.text, byte_index)
    }

    pub fn previous_line_offset(&self, byte_index: usize) -> usize {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        let current_line_start = self.line_start_at(index);
        if current_line_start == 0 {
            return self.line_start_at(index);
        }

        let column = self.text[current_line_start..index].chars().count();
        let previous_line_end = current_line_start - 1;
        let previous_line_start = self.line_start_at(previous_line_end);
        self.offset_at_line_column(previous_line_start, column)
    }

    pub fn next_line_offset(&self, byte_index: usize) -> usize {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        let current_line_start = self.line_start_at(index);
        let current_line_end = self.line_end_at(index);
        if current_line_end == self.text.len() {
            return self.line_end_at(index);
        }

        let column = self.text[current_line_start..index].chars().count();
        self.offset_at_line_column(current_line_end + 1, column)
    }

    pub fn indent_lines(&mut self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        if line_starts.is_empty() {
            return range;
        }

        let mut transformed = self.text.clone();
        let mut inserted = 0usize;
        for line_start in line_starts.iter().copied() {
            transformed.insert_str(line_start + inserted, "    ");
            inserted += 4;
        }
        self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);

        let first_line_start = *line_starts.first().unwrap();
        let new_start = if range.start <= first_line_start {
            range.start
        } else {
            range.start + 4
        };
        new_start..range.end + inserted
    }

    pub fn outdent_lines(&mut self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        if line_starts.is_empty() {
            return range;
        }

        let mut transformed = self.text.clone();
        let mut start_delta = 0isize;
        let mut end_delta = 0isize;
        let mut removed_total = 0usize;
        for line_start in line_starts.iter().copied() {
            let adjusted_line_start = line_start - removed_total;
            let remove_len = line_outdent_len(&transformed, adjusted_line_start);
            if remove_len == 0 {
                continue;
            }

            transformed.replace_range(adjusted_line_start..adjusted_line_start + remove_len, "");
            adjust_offset_for_line_marker_removal(
                range.start,
                line_start,
                remove_len,
                &mut start_delta,
            );
            adjust_offset_for_line_marker_removal(
                range.end,
                line_start,
                remove_len,
                &mut end_delta,
            );
            removed_total += remove_len;
        }

        if removed_total > 0 {
            self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);
        }

        offset_with_delta(range.start, start_delta)..offset_with_delta(range.end, end_delta)
    }

    pub fn apply_markdown_format(
        &mut self,
        range: std::ops::Range<usize>,
        format: MarkdownFormat,
    ) -> std::ops::Range<usize> {
        let range = clamp_range_to_char_boundaries(&self.text, range);
        let inline_ok = matches!(
            format,
            MarkdownFormat::Bold
                | MarkdownFormat::Italic
                | MarkdownFormat::InlineCode
                | MarkdownFormat::Strikethrough
                | MarkdownFormat::Underline
                | MarkdownFormat::InlineMath
                | MarkdownFormat::Superscript
                | MarkdownFormat::Subscript
                | MarkdownFormat::ClearFormatting
                | MarkdownFormat::Link
        );
        if let Some(table_range) = self.table_range_at(range.start) {
            let start = table_range.start;
            if !inline_ok
                || !selection_is_within_one_table_cell(
                    &self.text[table_range],
                    range.start - start..range.end - start,
                )
            {
                return range;
            }
        } else if self.text.contains('|')
            && self.preview_blocks_shared().iter().any(|block| {
                matches!(block, PreviewBlock::BlockQuote { children, .. }
                    if children.iter().any(|child| matches!(child, PreviewBlock::Table { source_range, .. }
                        if source_range.start <= range.start && range.start <= source_range.end)))
            })
            && (!inline_ok
                || !self.visual_editor_field_at(&range).is_some_and(|field| {
                    matches!(field.kind, VisualEditorFieldKind::TableCell { .. })
                }))
        {
            return range;
        }
        match format {
            MarkdownFormat::Bold => self.wrap_inline(range, "**", "**", "bold"),
            MarkdownFormat::Italic => self.wrap_inline(range, "*", "*", "italic"),
            MarkdownFormat::Underline => self.wrap_single_line_style(range, "<u>", "</u>", "text"),
            MarkdownFormat::InlineCode => self.wrap_inline_code(range),
            MarkdownFormat::InlineMath => self.wrap_single_line_style(range, "$", "$", "x"),
            MarkdownFormat::Superscript => {
                self.wrap_single_line_style(range, "<sup>", "</sup>", "2")
            }
            MarkdownFormat::Subscript => self.wrap_single_line_style(range, "<sub>", "</sub>", "2"),
            MarkdownFormat::ClearFormatting => {
                let Some((source_range, replacement, selection)) = visual::clear_inline_formatting(
                    &self.text,
                    &self.visual_blocks_shared(),
                    range.clone(),
                    self.punctuation_adjacent_bold,
                ) else {
                    return range;
                };
                self.apply_current_range(MutationOrigin::MarkdownFormat, source_range, replacement);
                selection
            }
            MarkdownFormat::Strikethrough => self.wrap_inline(range, "~~", "~~", "text"),
            MarkdownFormat::Link => self.wrap_link(range, false),
            MarkdownFormat::Image => self.wrap_link(range, true),
            MarkdownFormat::Paragraph => self.apply_paragraph(range),
            MarkdownFormat::Heading(level) => self.apply_heading(range, level.clamp(1, 6)),
            MarkdownFormat::UnorderedList => self.apply_list(range, ListFormat::Unordered),
            MarkdownFormat::OrderedList => self.apply_list(range, ListFormat::Ordered),
            MarkdownFormat::TaskList => self.apply_list(range, ListFormat::Task),
            MarkdownFormat::BlockQuote => self.prefix_lines(range, |_, _| "> ".to_string()),
            MarkdownFormat::CodeFence => self.wrap_code_fence(range),
        }
    }

    pub fn table_range_at(&self, byte_index: usize) -> Option<Range<usize>> {
        let index = clamp_to_char_boundary(&self.text, byte_index);
        self.table_ranges()
            .into_iter()
            .find(|range| range.start <= index && index <= range.end)
    }

    pub fn table_ranges(&self) -> Vec<Range<usize>> {
        if !self.text.contains('|') {
            return Vec::new();
        }
        self.preview_blocks_shared()
            .iter()
            .filter_map(|block| table_source_range(&self.text, block))
            .collect()
    }

    pub fn edit_table_at(&mut self, byte_index: usize, edit: TableEdit) -> Option<TableEditResult> {
        let byte_index = clamp_to_char_boundary(&self.text, byte_index);
        let table_range = self.table_range_at(byte_index)?;
        let table_source = self.text[table_range.clone()].to_string();
        let table_position = table_position_at(&table_source, byte_index - table_range.start)?;
        let mut table = parse_markdown_table(&table_source)?;
        let mut selected_row = table_position.row.min(table.rows.len().saturating_sub(1));
        let mut selected_column = table_position
            .column
            .min(table.column_count().saturating_sub(1));
        let old_column_count = table.column_count();
        let mut column_edit: Option<(bool, usize)> = None;

        match edit {
            TableEdit::Format => {}
            TableEdit::AddRow => {
                let insert_at = (selected_row + 1).min(table.rows.len());
                table
                    .rows
                    .insert(insert_at, vec![String::new(); table.column_count()]);
                selected_row = insert_at;
            }
            TableEdit::DeleteRow => {
                if selected_row == 0 || table.rows.len() <= 1 {
                    return None;
                }
                table.rows.remove(selected_row);
                selected_row = selected_row.min(table.rows.len().saturating_sub(1)).max(1);
                selected_column = selected_column.min(table.column_count().saturating_sub(1));
            }
            TableEdit::MoveRowUp => {
                if selected_row <= 1 {
                    return None;
                }
                table.rows.swap(selected_row, selected_row - 1);
                selected_row -= 1;
            }
            TableEdit::MoveRowDown => {
                if selected_row == 0 || selected_row + 1 >= table.rows.len() {
                    return None;
                }
                table.rows.swap(selected_row, selected_row + 1);
                selected_row += 1;
            }
            TableEdit::AddColumn => {
                let insert_at = (selected_column + 1).min(table.column_count());
                for row in &mut table.rows {
                    row.insert(insert_at, String::new());
                }
                table.alignments.insert(insert_at, TableAlignment::Default);
                selected_column = insert_at;
                column_edit = Some((true, insert_at));
            }
            TableEdit::DeleteColumn => {
                if table.column_count() <= 1 {
                    return None;
                }
                let deleted = selected_column;
                for row in &mut table.rows {
                    row.remove(selected_column);
                }
                table.alignments.remove(selected_column);
                selected_column = selected_column.min(table.column_count().saturating_sub(1));
                column_edit = Some((false, deleted));
            }
        }

        let column_edit = column_edit.map(|(inserted, index)| {
            if inserted {
                ColumnPercentEdit::Insert(index)
            } else {
                ColumnPercentEdit::Delete(index)
            }
        });
        self.replace_markdown_table(
            table_range,
            table,
            old_column_count,
            (selected_row, selected_column),
            column_edit,
        )
    }

    /// Applies one index-addressed structural edit to the table containing
    /// `byte_index`. Unlike [`Self::edit_table_at`], the target row/column is
    /// explicit rather than derived from the byte position, so callers such
    /// as Visual Edit row/column handles never have to move the caret first.
    /// Returns `None` (without mutating) for out-of-range indices and for
    /// edits that would break the GFM header row.
    pub fn edit_table_structure_at(
        &mut self,
        byte_index: usize,
        edit: TableStructureEdit,
    ) -> Option<TableEditResult> {
        let byte_index = clamp_to_char_boundary(&self.text, byte_index);
        let table_range = self.table_range_at(byte_index)?;
        let mut table = parse_markdown_table(&self.text[table_range.clone()])?;
        table.normalize();
        let rows = table.rows.len();
        let columns = table.column_count();
        let body_row = |row: usize| row >= 1 && row < rows;
        let (selection, column_edit) = match edit {
            TableStructureEdit::InsertRow { at } => {
                if at == 0 || at > rows {
                    return None;
                }
                table.rows.insert(at, vec![String::new(); columns]);
                ((at, 0), None)
            }
            TableStructureEdit::DuplicateRow(row) => {
                if !body_row(row) {
                    return None;
                }
                let copy = table.rows[row].clone();
                table.rows.insert(row + 1, copy);
                ((row + 1, 0), None)
            }
            TableStructureEdit::ClearRow(row) => {
                if row >= rows {
                    return None;
                }
                table.rows[row].iter_mut().for_each(String::clear);
                ((row, 0), None)
            }
            TableStructureEdit::DeleteRow(row) => {
                if !body_row(row) {
                    return None;
                }
                table.rows.remove(row);
                ((row.min(table.rows.len() - 1), 0), None)
            }
            TableStructureEdit::MoveRow { from, to } => {
                if !body_row(from) || !body_row(to) || from == to {
                    return None;
                }
                let moved = table.rows.remove(from);
                table.rows.insert(to, moved);
                ((to, 0), None)
            }
            TableStructureEdit::InsertColumn { at } => {
                if at > columns {
                    return None;
                }
                for row in &mut table.rows {
                    row.insert(at, String::new());
                }
                table.alignments.insert(at, TableAlignment::Default);
                ((0, at), Some(ColumnPercentEdit::Insert(at)))
            }
            TableStructureEdit::DuplicateColumn(column) => {
                if column >= columns {
                    return None;
                }
                for row in &mut table.rows {
                    let copy = row[column].clone();
                    row.insert(column + 1, copy);
                }
                let alignment = table.alignments[column];
                table.alignments.insert(column + 1, alignment);
                ((0, column + 1), Some(ColumnPercentEdit::Insert(column + 1)))
            }
            TableStructureEdit::ClearColumn(column) => {
                if column >= columns {
                    return None;
                }
                for row in &mut table.rows {
                    row[column].clear();
                }
                ((0, column), None)
            }
            TableStructureEdit::DeleteColumn(column) => {
                if column >= columns || columns <= 1 {
                    return None;
                }
                for row in &mut table.rows {
                    row.remove(column);
                }
                table.alignments.remove(column);
                (
                    (0, column.min(columns - 2)),
                    Some(ColumnPercentEdit::Delete(column)),
                )
            }
            TableStructureEdit::MoveColumn { from, to } => {
                if from >= columns || to >= columns || from == to {
                    return None;
                }
                for row in &mut table.rows {
                    let moved = row.remove(from);
                    row.insert(to, moved);
                }
                let alignment = table.alignments.remove(from);
                table.alignments.insert(to, alignment);
                ((0, to), Some(ColumnPercentEdit::Move { from, to }))
            }
            TableStructureEdit::AlignColumn { column, alignment } => {
                if column >= columns {
                    return None;
                }
                table.alignments[column] = alignment;
                ((0, column), None)
            }
        };
        self.replace_markdown_table(table_range, table, columns, selection, column_edit)
    }

    /// Formats `table` back into the source at `table_range`, keeping a
    /// matching leading column-width comment in sync with `column_edit` in the
    /// same mutation, and returns the exact selection of the requested cell.
    fn replace_markdown_table(
        &mut self,
        table_range: Range<usize>,
        mut table: table::MarkdownTable,
        old_column_count: usize,
        (selected_row, selected_column): (usize, usize),
        column_edit: Option<ColumnPercentEdit>,
    ) -> Option<TableEditResult> {
        let leading_comment =
            leading_table_column_width_comment_range(&self.text, table_range.start);
        let old_percents = leading_comment.as_ref().and_then(|range| {
            parse_table_column_width_comment(&self.text[range.clone()])
                .filter(|percents| percents.len() == old_column_count)
        });
        let table_source = &self.text[table_range.clone()];
        let line_ending = if table_source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let separator = table_source.lines().nth(1)?;
        let indent =
            &separator[..separator.len() - separator.trim_start_matches([' ', '\t']).len()];
        table.normalize();
        let mut table_replacement = format_markdown_table(&table);
        if line_ending != "\n" || !indent.is_empty() {
            table_replacement = table_replacement.replace('\n', &format!("{line_ending}{indent}"));
        }
        let selection_in_table =
            formatted_table_cell_range(&table_replacement, selected_row, selected_column)?;

        let remove_obsolete_comment = matches!(column_edit, Some(ColumnPercentEdit::Delete(_)))
            && old_percents.is_some()
            && table.column_count() == 1;
        let rewritten_percents = match (column_edit, old_percents) {
            (Some(ColumnPercentEdit::Insert(insert_at)), Some(percents)) => {
                adjust_column_percents_for_insert(&percents, insert_at)
            }
            (Some(ColumnPercentEdit::Delete(deleted)), Some(percents)) => {
                adjust_column_percents_for_delete(&percents, deleted)
            }
            (Some(ColumnPercentEdit::Move { from, to }), Some(percents)) => {
                permute_column_percents(&percents, from, to)
            }
            _ => None,
        };

        let (replace_range, replacement, table_start) = if remove_obsolete_comment {
            let comment_range = leading_comment
                .clone()
                .expect("obsolete width comment must exist");
            (
                comment_range.start..table_range.end,
                table_replacement.clone(),
                comment_range.start,
            )
        } else if let (Some(comment_range), Some(percents)) =
            (leading_comment.clone(), rewritten_percents)
        {
            let comment = format_table_column_width_comment(&percents);
            let header_indent =
                &self.text[self.line_start_at(table_range.start)..table_range.start];
            let prefix = format!("{comment}{line_ending}{header_indent}");
            let table_start = comment_range.start + prefix.len();
            (
                comment_range.start..table_range.end,
                format!("{prefix}{table_replacement}"),
                table_start,
            )
        } else {
            (
                table_range.clone(),
                table_replacement.clone(),
                table_range.start,
            )
        };

        let selected_range =
            table_start + selection_in_table.start..table_start + selection_in_table.end;

        if replacement != self.text[replace_range.clone()] {
            self.apply_current_range(MutationOrigin::TableEdit, replace_range, &replacement);
        }

        Some(TableEditResult {
            table_range: table_start..table_start + table_replacement.len(),
            selected_range,
            row: selected_row,
            column: selected_column,
        })
    }

    pub fn can_set_table_column_widths_at(&self, byte_index: usize, columns: usize) -> bool {
        if !(2..=100).contains(&columns) {
            return false;
        }
        let byte_index = clamp_to_char_boundary(&self.text, byte_index);
        let Some(table_range) = self.table_range_at(byte_index) else {
            return false;
        };
        let header_indent = &self.text[self.line_start_at(table_range.start)..table_range.start];
        if !header_indent
            .bytes()
            .all(|byte| matches!(byte, b' ' | b'\t'))
        {
            return false;
        }
        parse_markdown_table(&self.text[table_range])
            .is_some_and(|table| table.column_count() == columns)
    }

    pub fn set_table_column_widths_at(
        &mut self,
        byte_index: usize,
        percents: &[u8],
    ) -> Option<Range<usize>> {
        let byte_index = clamp_to_char_boundary(&self.text, byte_index);
        let table_range = self.table_range_at(byte_index)?;
        let table_source = &self.text[table_range.clone()];
        let table = parse_markdown_table(table_source)?;
        let columns = table.column_count();
        if percents.len() != columns {
            return None;
        }
        let percents = normalize_column_percents(percents)?;
        let comment = format_table_column_width_comment(&percents);
        let header_indent = &self.text[self.line_start_at(table_range.start)..table_range.start];
        if !header_indent
            .bytes()
            .all(|byte| matches!(byte, b' ' | b'\t'))
        {
            return None;
        }
        let line_ending = if table_source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let line = format!("{comment}{line_ending}{header_indent}");
        let replace_range = leading_table_column_width_comment_range(&self.text, table_range.start)
            .unwrap_or(table_range.start..table_range.start);
        if self.text.get(replace_range.clone()) == Some(line.as_str()) {
            return Some(replace_range.start..replace_range.start + line.len());
        }
        self.apply_current_range(MutationOrigin::TableEdit, replace_range.clone(), &line);
        Some(replace_range.start..replace_range.start + line.len())
    }

    fn wrap_inline_code(&mut self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        for padding in [0, 1] {
            if range.start < padding || range.end + padding > self.text.len() {
                continue;
            }
            if padding == 1
                && (self.text.as_bytes().get(range.start - 1) != Some(&b' ')
                    || self.text.as_bytes().get(range.end) != Some(&b' '))
            {
                continue;
            }
            let opening_end = range.start - padding;
            let closing_start = range.end + padding;
            let opening = self.text.as_bytes()[..opening_end]
                .iter()
                .rev()
                .take_while(|byte| **byte == b'`')
                .count();
            let closing = self.text.as_bytes()[closing_start..]
                .iter()
                .take_while(|byte| **byte == b'`')
                .count();
            if opening > 0 && opening == closing {
                let outer = opening_end - opening..closing_start + closing;
                let replacement = self.text[range.clone()].to_string();
                let content_len = replacement.len();
                self.apply_current_range(
                    MutationOrigin::MarkdownFormat,
                    outer.clone(),
                    &replacement,
                );
                return outer.start..outer.start + content_len;
            }
        }

        let selected = &self.text[range.clone()];
        let opening = selected
            .as_bytes()
            .iter()
            .take_while(|byte| **byte == b'`')
            .count();
        let closing = selected
            .as_bytes()
            .iter()
            .rev()
            .take_while(|byte| **byte == b'`')
            .count();
        if opening > 0 && opening == closing && selected.len() > opening + closing {
            let mut content = &selected[opening..selected.len() - closing];
            if content.starts_with(' ')
                && content.ends_with(' ')
                && content.chars().any(|ch| ch != ' ')
            {
                content = &content[1..content.len() - 1];
            }
            let replacement = content.to_string();
            let content_len = replacement.len();
            self.apply_current_range(MutationOrigin::MarkdownFormat, range.clone(), &replacement);
            return range.start..range.start + content_len;
        }

        let inner = if selected.is_empty() {
            "code"
        } else {
            selected
        };
        let mut longest = 0usize;
        let mut current = 0usize;
        for byte in inner.bytes() {
            if byte == b'`' {
                current += 1;
                longest = longest.max(current);
            } else {
                current = 0;
            }
        }
        let delimiter = "`".repeat(longest + 1);
        let padding = inner.starts_with('`')
            || inner.ends_with('`')
            || (inner.starts_with(' ')
                && inner.ends_with(' ')
                && inner.chars().any(|ch| ch != ' '));
        let content = if padding {
            format!(" {inner} ")
        } else {
            inner.to_string()
        };
        let replacement = format!("{delimiter}{content}{delimiter}");
        let inner_start = range.start + delimiter.len() + usize::from(padding);
        let inner_end = inner_start + inner.len();
        self.apply_current_range(MutationOrigin::MarkdownFormat, range, &replacement);
        inner_start..inner_end
    }

    fn wrap_single_line_style(
        &mut self,
        range: Range<usize>,
        open: &str,
        close: &str,
        placeholder: &str,
    ) -> Range<usize> {
        let selected = &self.text[range.clone()];
        if selected.contains(['\r', '\n']) {
            return range;
        }
        if selected.is_empty() {
            return self.wrap_inline(range, open, close, placeholder);
        }
        let content = selected.trim();
        if content.is_empty() {
            return range;
        }
        let start = range.start + selected.len() - selected.trim_start().len();
        self.wrap_inline(start..start + content.len(), open, close, placeholder)
    }

    fn wrap_inline(
        &mut self,
        range: std::ops::Range<usize>,
        prefix: &str,
        suffix: &str,
        placeholder: &str,
    ) -> std::ops::Range<usize> {
        let combine_italic_with_bold = if prefix == "*" && suffix == "*" {
            let before = self.text.as_bytes()[..range.start]
                .iter()
                .rev()
                .take_while(|byte| **byte == b'*')
                .count();
            let after = self.text.as_bytes()[range.end..]
                .iter()
                .take_while(|byte| **byte == b'*')
                .count();
            let selected = self.text[range.clone()].as_bytes();
            let selected_before = selected.iter().take_while(|byte| **byte == b'*').count();
            let selected_after = selected
                .iter()
                .rev()
                .take_while(|byte| **byte == b'*')
                .count();
            (before == 2 && after == 2) || (selected_before == 2 && selected_after == 2)
        } else {
            false
        };
        if !combine_italic_with_bold
            && range.start >= prefix.len()
            && range.end + suffix.len() <= self.text.len()
            && self.text.is_char_boundary(range.start - prefix.len())
            && self.text.is_char_boundary(range.end + suffix.len())
            && &self.text[range.start - prefix.len()..range.start] == prefix
            && &self.text[range.end..range.end + suffix.len()] == suffix
        {
            let replacement = self.text[range.clone()].to_string();
            self.apply_current_range(
                MutationOrigin::MarkdownFormat,
                range.start - prefix.len()..range.end + suffix.len(),
                &replacement,
            );
            return range.start - prefix.len()..range.end - prefix.len();
        }

        if !combine_italic_with_bold
            && range.end - range.start >= prefix.len() + suffix.len()
            && self.text[range.clone()].starts_with(prefix)
            && self.text[range.clone()].ends_with(suffix)
        {
            let replacement =
                self.text[range.start + prefix.len()..range.end - suffix.len()].to_string();
            self.apply_current_range(MutationOrigin::MarkdownFormat, range.clone(), &replacement);
            return range.start..range.end - prefix.len() - suffix.len();
        }

        let selected = &self.text[range.clone()];
        let inner = if selected.is_empty() {
            placeholder
        } else {
            selected
        };
        let replacement = format!("{prefix}{inner}{suffix}");
        let inner_start = range.start + prefix.len();
        let inner_end = inner_start + inner.len();
        self.apply_current_range(MutationOrigin::MarkdownFormat, range, &replacement);
        inner_start..inner_end
    }

    fn wrap_link(&mut self, range: std::ops::Range<usize>, image: bool) -> std::ops::Range<usize> {
        let selected = self.text[range.clone()].to_string();
        let selected_is_empty = selected.is_empty();
        let prefix = if image { "![" } else { "[" };
        let label_placeholder = if image { "alt" } else { "text" };
        let url_placeholder = if image { "image.png" } else { "url" };
        let label = if selected_is_empty {
            label_placeholder
        } else {
            &selected
        };
        let replacement = format!("{prefix}{label}]({url_placeholder})");
        let label_start = range.start + prefix.len();
        let label_end = label_start + label.len();
        let url_start = label_end + "](".len();
        let url_end = url_start + url_placeholder.len();

        self.apply_current_range(MutationOrigin::MarkdownFormat, range, &replacement);

        if selected_is_empty {
            label_start..label_end
        } else {
            url_start..url_end
        }
    }

    fn wrap_code_fence(&mut self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        let selected = &self.text[range.clone()];
        let separate_suffix = self
            .text
            .as_bytes()
            .get(range.end)
            .is_some_and(|byte| !matches!(byte, b'\r' | b'\n'));
        let inner = if selected.is_empty() {
            "code"
        } else {
            selected.trim_matches('\n')
        };
        let suffix = if separate_suffix { "\n" } else { "" };
        let longest = inner
            .lines()
            .map(|line| {
                line.trim_start_matches([' ', '\t'])
                    .bytes()
                    .take_while(|byte| *byte == b'`')
                    .count()
            })
            .max()
            .unwrap_or(0);
        let fence = "`".repeat(3.max(longest + 1));
        let replacement = format!("{fence}\n{inner}\n{fence}{suffix}");
        let inner_start = range.start + fence.len() + 1;
        let inner_end = inner_start + inner.len();
        self.apply_current_range(MutationOrigin::MarkdownFormat, range, &replacement);
        inner_start..inner_end
    }

    fn prefix_lines(
        &mut self,
        range: std::ops::Range<usize>,
        mut prefix_for_line: impl FnMut(usize, &str) -> String,
    ) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        if line_starts.is_empty() {
            let prefix = prefix_for_line(0, "");
            self.apply_current_range(
                MutationOrigin::MarkdownFormat,
                range.start..range.start,
                &prefix,
            );
            return range.start + prefix.len()..range.start + prefix.len();
        }

        let mut transformed = self.text.clone();
        let mut inserted = 0usize;
        let mut inserted_before_start = 0usize;
        let mut inserted_before_end = 0usize;
        for (line_index, line_start) in line_starts.iter().copied().enumerate() {
            let adjusted_line_start = line_start + inserted;
            let line_end = transformed[adjusted_line_start..]
                .find('\n')
                .map_or(transformed.len(), |offset| adjusted_line_start + offset);
            let prefix = prefix_for_line(line_index, &transformed[adjusted_line_start..line_end]);
            transformed.insert_str(adjusted_line_start, &prefix);
            if line_start < range.start || (range.is_empty() && line_start == range.start) {
                inserted_before_start += prefix.len();
            }
            if line_start < range.end || (range.is_empty() && line_start == range.end) {
                inserted_before_end += prefix.len();
            }
            inserted += prefix.len();
        }
        self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);
        range.start + inserted_before_start..range.end + inserted_before_end
    }

    fn apply_heading(
        &mut self,
        range: std::ops::Range<usize>,
        level: u8,
    ) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        if line_starts.is_empty() {
            let prefix = format!("{} ", "#".repeat(level as usize));
            self.apply_current_range(
                MutationOrigin::MarkdownFormat,
                range.start..range.start,
                &prefix,
            );
            return range.start + prefix.len()..range.start + prefix.len();
        }

        let all_same_level = line_starts
            .iter()
            .copied()
            .all(|line_start| heading_level_at(&self.text, line_start) == Some(level));

        let prefix = (!all_same_level).then(|| format!("{} ", "#".repeat(level as usize)));
        let mut transformed = self.text.clone();
        let mut delta: isize = 0;
        let mut start_delta: isize = 0;
        let mut end_delta: isize = 0;

        for line_start in line_starts.iter().copied() {
            let adjusted_line_start = (line_start as isize + delta) as usize;
            let existing_len = heading_marker_len_at(&transformed, adjusted_line_start);
            if existing_len > 0 {
                transformed
                    .replace_range(adjusted_line_start..adjusted_line_start + existing_len, "");
                adjust_offset_for_line_marker_removal(
                    range.start,
                    line_start,
                    existing_len,
                    &mut start_delta,
                );
                adjust_offset_for_line_marker_removal(
                    range.end,
                    line_start,
                    existing_len,
                    &mut end_delta,
                );
                delta -= existing_len as isize;
            }
            if let Some(prefix) = prefix.as_ref() {
                // Insert the new prefix at the line's *current* start, which
                // (after any marker removal above) is `adjusted_line_start`.
                // Using `line_start + delta` here underflows when delta went
                // negative from removing an existing marker, and the resulting
                // huge index panics inside `insert_str` on a char-boundary check.
                transformed.insert_str(adjusted_line_start, prefix);
                adjust_offset_for_line_insert(
                    range.start,
                    line_start,
                    prefix.len(),
                    range.is_empty(),
                    &mut start_delta,
                );
                adjust_offset_for_line_insert(
                    range.end,
                    line_start,
                    prefix.len(),
                    range.is_empty(),
                    &mut end_delta,
                );
                delta += prefix.len() as isize;
            }
        }

        self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);
        let start = offset_with_delta(range.start, start_delta);
        let end = offset_with_delta(range.end, end_delta).max(start);
        start..end
    }

    fn apply_paragraph(&mut self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        let mut transformed = self.text.clone();
        let mut delta: isize = 0;
        let mut start_delta: isize = 0;
        let mut end_delta: isize = 0;

        for line_start in line_starts {
            let adjusted_line_start = (line_start as isize + delta) as usize;
            let marker_len = heading_marker_len_at(&transformed, adjusted_line_start);
            if marker_len == 0 {
                continue;
            }
            transformed.replace_range(adjusted_line_start..adjusted_line_start + marker_len, "");
            adjust_offset_for_line_marker_removal(
                range.start,
                line_start,
                marker_len,
                &mut start_delta,
            );
            adjust_offset_for_line_marker_removal(
                range.end,
                line_start,
                marker_len,
                &mut end_delta,
            );
            delta -= marker_len as isize;
        }

        self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);
        let start = offset_with_delta(range.start, start_delta);
        let end = offset_with_delta(range.end, end_delta).max(start);
        start..end
    }

    /// Apply a list format to the selected lines with toggle semantics: when
    /// every selected non-empty line already carries the requested list kind,
    /// the markers are removed instead of added, and applying one list kind to
    /// lines carrying another replaces the marker instead of nesting a new
    /// list inside the old one.
    fn apply_list(
        &mut self,
        range: std::ops::Range<usize>,
        format: ListFormat,
    ) -> std::ops::Range<usize> {
        let line_starts = selected_line_starts(&self.text, range.clone());
        if line_starts.is_empty() {
            let prefix = format.prefix(1);
            self.apply_current_range(
                MutationOrigin::MarkdownFormat,
                range.start..range.start,
                &prefix,
            );
            return range.start + prefix.len()..range.start + prefix.len();
        }

        let lines: Vec<(bool, Option<ListMarker>)> = line_starts
            .iter()
            .copied()
            .map(|line_start| {
                let line_end = self.line_end_at(line_start);
                let line = &self.text[line_start..line_end];
                (line.trim().is_empty(), list_marker_at(line))
            })
            .collect();

        // A lone caret on an empty line still starts a list, like the other
        // structural formats.
        if line_starts.len() == 1 && lines[0].0 {
            let line_start = line_starts[0];
            let prefix = format.prefix(1);
            self.apply_current_range(
                MutationOrigin::MarkdownFormat,
                line_start..line_start,
                &prefix,
            );
            return line_start + prefix.len()..line_start + prefix.len();
        }

        let toggle_off = lines.iter().all(|(empty, marker)| {
            *empty
                || marker.is_some_and(|marker| match format {
                    ListFormat::Unordered => marker.kind == ListMarkerKind::Unordered,
                    ListFormat::Ordered => marker.kind == ListMarkerKind::Ordered,
                    ListFormat::Task => {
                        marker.kind == ListMarkerKind::Unordered && marker.task_box_len > 0
                    }
                })
        }) && lines.iter().any(|(empty, _)| !*empty);

        let mut transformed = self.text.clone();
        let mut delta: isize = 0;
        let mut start_delta: isize = 0;
        let mut end_delta: isize = 0;
        let mut touched = 0usize;
        let mut number = 0usize;

        for (line_start, (empty, marker)) in line_starts.iter().copied().zip(&lines) {
            if *empty {
                continue;
            }
            number += 1;
            let adjusted_line_start = (line_start as isize + delta) as usize;

            // Toggle-off strips the requested marker (the task toggle removes
            // only the `[ ]` box, leaving the bullet); conversion strips
            // whatever marker the line carries so kinds never nest.
            let removal = if toggle_off {
                let marker = marker.expect("toggle-off line must carry a marker");
                Some(match format {
                    ListFormat::Task => (
                        marker.indent + marker.len - marker.task_box_len,
                        marker.task_box_len,
                    ),
                    ListFormat::Unordered | ListFormat::Ordered => (marker.indent, marker.len),
                })
            } else {
                marker.map(|marker| (marker.indent, marker.len))
            };
            if let Some((at, len)) = removal
                && len > 0
            {
                transformed
                    .replace_range(adjusted_line_start + at..adjusted_line_start + at + len, "");
                adjust_offset_for_line_marker_removal(
                    range.start,
                    line_start + at,
                    len,
                    &mut start_delta,
                );
                adjust_offset_for_line_marker_removal(
                    range.end,
                    line_start + at,
                    len,
                    &mut end_delta,
                );
                delta -= len as isize;
            }

            if !toggle_off {
                let prefix = format.prefix(number);
                // Replace an existing marker in place after its indentation;
                // prefix a plain line at the line start like `prefix_lines`.
                let insert_indent = marker.map_or(0, |marker| marker.indent);
                transformed.insert_str(adjusted_line_start + insert_indent, &prefix);
                adjust_offset_for_line_insert(
                    range.start,
                    line_start + insert_indent,
                    prefix.len(),
                    range.is_empty(),
                    &mut start_delta,
                );
                adjust_offset_for_line_insert(
                    range.end,
                    line_start + insert_indent,
                    prefix.len(),
                    range.is_empty(),
                    &mut end_delta,
                );
                delta += prefix.len() as isize;
            }
            touched += 1;
        }

        if touched == 0 {
            return range;
        }

        self.apply_transformed_text(MutationOrigin::MarkdownFormat, transformed);
        let start = offset_with_delta(range.start, start_delta);
        let end = offset_with_delta(range.end, end_delta).max(start);
        start..end
    }

    fn offset_at_line_column(&self, line_start: usize, column: usize) -> usize {
        let line_start = clamp_to_char_boundary(&self.text, line_start);
        let line_end = self.line_end_at(line_start);
        let mut chars = self.text[line_start..line_end].char_indices();
        let mut offset = line_start;

        for _ in 0..column {
            match chars.next() {
                Some((index, ch)) => offset = line_start + index + ch.len_utf8(),
                None => return line_end,
            }
        }

        offset.min(line_end)
    }

    fn plain_block_prefix_removal_edit(&self, prefix: Range<usize>) -> VisualStructuralEdit {
        let line_start = self.line_start_at(prefix.start);
        let needs_separator = if prefix.start == line_start && line_start > 0 {
            let mut previous_end = line_start - 1;
            if previous_end > 0 && self.text.as_bytes()[previous_end - 1] == b'\r' {
                previous_end -= 1;
            }
            let previous_start = self.text[..previous_end]
                .rfind('\n')
                .map_or(0, |index| index + 1);
            let previous = &self.text[previous_start..previous_end];
            previous.trim_start().starts_with('>') || list_marker_at(previous).is_some()
        } else {
            false
        };
        let replacement = if needs_separator {
            if self.text.contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            }
        } else {
            ""
        };
        let next = prefix.start + replacement.len();
        VisualStructuralEdit {
            range: prefix,
            replacement: replacement.to_string(),
            selection_after: next..next,
        }
    }

    pub fn insert_markdown_newline(&mut self, byte_index: usize) -> usize {
        let cursor = clamp_to_char_boundary(&self.text, byte_index);
        let line_start = self.text[..cursor].rfind('\n').map_or(0, |index| index + 1);
        let line_end = self.text[cursor..]
            .find('\n')
            .map_or(self.text.len(), |index| cursor + index);
        let before_cursor = &self.text[line_start..cursor];
        let after_cursor = &self.text[cursor..line_end];

        if after_cursor.trim().is_empty() && is_empty_list_marker(before_cursor) {
            let edit = self.plain_block_prefix_removal_edit(line_start..cursor);
            let next = edit.selection_after.start;
            self.apply_current_range(
                MutationOrigin::StructuralEdit,
                edit.range,
                &edit.replacement,
            );
            return next;
        }

        let continuation = markdown_continuation(before_cursor);
        let newline = if self.text.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let insertion = format!("{newline}{continuation}");
        self.apply_current_range(MutationOrigin::StructuralEdit, cursor..cursor, &insertion);
        cursor + insertion.len()
    }

    /// Compute a single source edit for a Visual Edit structural Enter.
    /// Returning an edit rather than mutating here lets the application take
    /// exactly one undo snapshot and perform exactly one document replacement.
    pub fn visual_enter_edit(&self, byte_index: usize) -> Option<VisualStructuralEdit> {
        let cursor = clamp_to_char_boundary(&self.text, byte_index);
        let prefix = visual::structural_prefix_at(&self.text, cursor);
        let line_start = self.line_start_at(cursor);
        let line_end = self.line_end_at(cursor);
        if prefix
            .as_ref()
            .is_some_and(|prefix| cursor < prefix.source_range.end)
        {
            return None;
        }
        let empty_structure_exit = prefix.as_ref().is_some_and(|prefix| {
            self.text[prefix.source_range.end..line_end]
                .trim()
                .is_empty()
                && matches!(
                    prefix.kind,
                    VisualBlockPrefixKind::BlockQuote { .. }
                        | VisualBlockPrefixKind::UnorderedList { .. }
                        | VisualBlockPrefixKind::OrderedList { .. }
                        | VisualBlockPrefixKind::TaskList { .. }
                )
        });

        let blocks = self.visual_blocks_shared();
        let active_block = blocks.iter().find(|block| {
            let span = block.source_span();
            span.contains(&cursor) || (cursor == self.text.len() && cursor == span.end)
        })?;
        let supported_block = matches!(
            active_block.kind,
            VisualBlockKind::Heading { .. }
                | VisualBlockKind::BlockQuote
                | VisualBlockKind::ListItem { .. }
        ) || active_block.quote_context.is_some();
        // pulldown-cmark does not emit preview content for an ordinary empty
        // list item, so that line remains an unsupported gap. (An empty quote
        // now has a quote-context whitespace row.) Permit only the exact
        // empty-structure exit in the gap; explicit code, HTML, math,
        // front-matter, image, and table source islands remain excluded.
        let orphaned_empty_structure = empty_structure_exit
            && matches!(active_block.kind, VisualBlockKind::Unsupported)
            && active_block.source_island == Some(VisualSourceIslandKind::Unsupported)
            && active_block.source_range.start <= line_start
            && active_block.source_range.end >= line_end;
        if !supported_block && !orphaned_empty_structure {
            return None;
        }
        let newline = if self.text.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let Some(prefix) = prefix else {
            let quote = active_block.quote_context.as_ref()?;
            let continuation = format!(
                "{}{}",
                "> ".repeat(quote.depth),
                markdown_continuation(&self.text[line_start..cursor])
            );
            let replacement = format!("{newline}{continuation}");
            let next = cursor + replacement.len();
            return Some(VisualStructuralEdit {
                range: cursor..cursor,
                replacement,
                selection_after: next..next,
            });
        };
        if empty_structure_exit {
            return Some(self.plain_block_prefix_removal_edit(prefix.source_range));
        }

        let continuation = markdown_continuation(&self.text[line_start..cursor]);
        let replacement = format!("{newline}{continuation}");
        let next = cursor + replacement.len();
        Some(VisualStructuralEdit {
            range: cursor..cursor,
            replacement,
            selection_after: next..next,
        })
    }

    /// Compute a single source edit for Backspace at the first visible content
    /// position of a supported Visual Edit block.
    pub fn visual_backspace_edit(&self, byte_index: usize) -> Option<VisualStructuralEdit> {
        let cursor = clamp_to_char_boundary(&self.text, byte_index);
        let blocks = self.visual_blocks_shared();
        let active_block = blocks.iter().find(|block| {
            let span = block.source_span();
            span.contains(&cursor) || (cursor == self.text.len() && cursor == span.end)
        })?;
        if !matches!(
            active_block.kind,
            VisualBlockKind::Heading { .. }
                | VisualBlockKind::BlockQuote
                | VisualBlockKind::ListItem { .. }
        ) && active_block.quote_context.is_none()
        {
            return None;
        }
        let prefix = visual::structural_prefix_at(&self.text, cursor)?;
        if cursor != prefix.source_range.end {
            return None;
        }
        let nested_list = matches!(
            prefix.kind,
            VisualBlockPrefixKind::UnorderedList { .. }
                | VisualBlockPrefixKind::OrderedList { .. }
                | VisualBlockPrefixKind::TaskList { .. }
        ) && !prefix.indentation_range.is_empty();
        if nested_list {
            let remove_len = line_outdent_len(&self.text, prefix.indentation_range.start)
                .min(prefix.indentation_range.len());
            if remove_len == 0 {
                return None;
            }
            let next = cursor - remove_len;
            return Some(VisualStructuralEdit {
                range: prefix.indentation_range.start..prefix.indentation_range.start + remove_len,
                replacement: String::new(),
                selection_after: next..next,
            });
        }
        Some(self.plain_block_prefix_removal_edit(prefix.source_range))
    }

    pub fn render_html_fragment(&self) -> String {
        let body = self.body_text();
        let events = parse::protect_html_extension_escapes(
            coalesced_offset_events(body, markdown_options(), self.punctuation_adjacent_bold),
            body,
        );
        let parser_events = render::rewrite_html_alerts(events, body);
        let (events, formulas) = collect_html_math(parser_events, body);
        let (events, diagrams) = collect_html_diagrams(events);
        let mut output = String::new();
        html::push_html(&mut output, events.into_iter());
        output = annotate_math_html(&render_extended_html_text_nodes(&output));
        for formula in formulas {
            formula.apply(&mut output);
        }
        for diagram in diagrams {
            diagram.apply(&mut output);
        }
        output
    }

    pub fn render_html_fragment_from_selection(&self, selection: &str) -> String {
        let parser = Parser::new_ext(self.body_text(), markdown_options());
        let mut spans = parser
            .reference_definitions()
            .iter()
            .map(|(_, definition)| definition.span.clone())
            .collect::<Vec<_>>();
        spans.sort_by_key(|span| span.start);
        spans.dedup();
        let mut fragment = selection.to_string();
        for span in spans {
            let Some(definition) = self.body_text().get(span) else {
                continue;
            };
            if !fragment.ends_with('\n') {
                fragment.push('\n');
            }
            fragment.push('\n');
            fragment.push_str(definition);
            fragment.push('\n');
        }
        let mut document = MarkdownDocument::from_text(fragment);
        document.set_punctuation_adjacent_bold(self.punctuation_adjacent_bold);
        document.render_html_fragment()
    }

    pub fn render_html_document(&self) -> String {
        self.render_html_document_with_style(true)
    }

    pub fn render_plain_html_document(&self) -> String {
        self.render_html_document_with_style(false)
    }

    pub fn render_latex_document(&self) -> String {
        let metadata = self.front_matter().ok().flatten();
        let title = metadata
            .as_ref()
            .and_then(|metadata| metadata.title.as_deref())
            .unwrap_or("Untitled");
        let author = metadata
            .as_ref()
            .and_then(|metadata| metadata.author.as_deref())
            .unwrap_or("");
        let date = metadata
            .as_ref()
            .and_then(|metadata| metadata.date.as_deref())
            .unwrap_or("\\today");

        format!(
            "\\documentclass{{article}}\n\\usepackage[utf8]{{inputenc}}\n\\usepackage{{hyperref}}\n\\usepackage{{graphicx}}\n\\usepackage{{longtable}}\n\\usepackage[normalem]{{ulem}}\n\\usepackage{{soul}}\n\\usepackage{{listings}}\n\\usepackage{{amssymb}}\n\\title{{{}}}\n\\author{{{}}}\n\\date{{{}}}\n\\begin{{document}}\n\\maketitle\n\n{}\\end{{document}}\n",
            escape_latex(title),
            escape_latex(author),
            if date == "\\today" {
                date.to_string()
            } else {
                escape_latex(date)
            },
            self.render_latex_body()
        )
    }

    fn render_latex_body(&self) -> String {
        let mut output = String::new();
        let mut blocks = self.preview_blocks().into_iter().peekable();
        while let Some(block) = blocks.next() {
            match block {
                PreviewBlock::Heading { level, text, .. } => {
                    let command = match level {
                        1 => "section",
                        2 => "subsection",
                        3 => "subsubsection",
                        _ => "paragraph",
                    };
                    output.push_str(&format!(
                        "\\{command}{{{}}}\n\n",
                        render_latex_rich_text(&text)
                    ));
                }
                PreviewBlock::Paragraph { text, .. } => {
                    output.push_str(&render_latex_rich_text(&text));
                    output.push_str("\n\n");
                }
                PreviewBlock::DefinitionTerm { text, .. } => {
                    output.push_str("\\noindent\\textbf{");
                    output.push_str(&render_latex_rich_text(&text));
                    output.push_str("}\n\n");
                }
                PreviewBlock::DefinitionDetail { text, .. } => {
                    output.push_str("\\begin{quote}\n");
                    output.push_str(&render_latex_rich_text(&text));
                    output.push_str("\n\\end{quote}\n\n");
                }
                block @ PreviewBlock::ListItem { .. } => {
                    let mut items = vec![block];
                    while matches!(blocks.peek(), Some(PreviewBlock::ListItem { .. })) {
                        items.push(blocks.next().expect("peeked list item"));
                    }
                    render_latex_list(&mut output, &items);
                    output.push('\n');
                }
                PreviewBlock::BlockQuote {
                    children,
                    alert,
                    alert_title,
                    ..
                } => {
                    output.push_str("\\begin{quote}\n");
                    if let Some(kind) = alert {
                        let label = alert_title.as_deref().unwrap_or(kind.label());
                        output.push_str(&format!("\\textbf{{{}}}\\par\n", escape_latex(label)));
                    }
                    let mut children = children.into_iter().peekable();
                    while let Some(child) = children.next() {
                        match child {
                            child @ PreviewBlock::ListItem { .. } => {
                                let mut items = vec![child];
                                while matches!(children.peek(), Some(PreviewBlock::ListItem { .. }))
                                {
                                    items.push(children.next().expect("peeked list item"));
                                }
                                render_latex_list(&mut output, &items);
                            }
                            PreviewBlock::Paragraph { text, .. } => {
                                output.push_str(&render_latex_rich_text(&text));
                                output.push('\n');
                            }
                            PreviewBlock::Table {
                                rows, alignments, ..
                            } => {
                                output.push_str(&render_latex_table(&rows, &alignments));
                                output.push('\n');
                            }
                            PreviewBlock::Rule { .. } => output.push_str("\\hrule\n\n"),
                            other => {
                                let child_text = other.plain_text();
                                if !child_text.is_empty() {
                                    output.push_str(&escape_latex(&child_text));
                                    output.push('\n');
                                }
                            }
                        }
                    }
                    output.push_str("\n\\end{quote}\n\n");
                }
                PreviewBlock::CodeBlock { language, code, .. } => {
                    let options = latex_listing_language(language.as_deref())
                        .map(|name| format!("[language={name}]"))
                        .unwrap_or_default();
                    output.push_str(&format!("\\begin{{lstlisting}}{options}\n"));
                    output.push_str(&code);
                    if !code.ends_with('\n') {
                        output.push('\n');
                    }
                    output.push_str("\\end{lstlisting}\n\n");
                }
                PreviewBlock::MathBlock { latex, .. } => {
                    output.push_str("\\[\n");
                    output.push_str(latex.trim());
                    output.push_str("\n\\]\n\n");
                }
                PreviewBlock::Html { html, .. } => {
                    for part in html_preview_parts(&html) {
                        match part {
                            parse::HtmlPreviewPart::Text { text, .. } => {
                                output.push_str(&render_latex_rich_text(&text));
                                output.push_str("\n\n");
                            }
                            parse::HtmlPreviewPart::Image { alt, url, .. } => {
                                output.push_str("\\begin{figure}[h]\n\\centering\n");
                                output.push_str(&format!(
                                    "\\includegraphics[width=\\linewidth]{{{}}}\n",
                                    escape_latex_path(&url)
                                ));
                                if !alt.is_empty() {
                                    output.push_str(&format!(
                                        "\\caption{{{}}}\n",
                                        escape_latex(&alt)
                                    ));
                                }
                                output.push_str("\\end{figure}\n\n");
                            }
                            parse::HtmlPreviewPart::Table { grid } => {
                                // Reconstruct the table as a LaTeX tabular. Spans
                                // are dropped (LaTeX tabular has no rowspan); each
                                // non-spacer cell becomes a column entry.
                                let columns = grid.columns.max(1);
                                output.push_str(&format!(
                                    "\\begin{{tabular}}{{|{}|}}\n\\hline\n",
                                    "l|".repeat(columns)
                                ));
                                for row in &grid.rows {
                                    let cells = row
                                        .iter()
                                        .filter(|cell| !cell.is_spacer)
                                        .map(|cell| escape_latex(&cell.content.text))
                                        .collect::<Vec<_>>()
                                        .join(" & ");
                                    output.push_str(&cells);
                                    output.push_str(" \\\\\n\\hline\n");
                                }
                                output.push_str("\\end{tabular}\n\n");
                            }
                        }
                    }
                }
                PreviewBlock::Image { alt, url, .. } => {
                    output.push_str("\\begin{figure}[h]\n\\centering\n");
                    output.push_str(&format!(
                        "\\includegraphics[width=\\linewidth]{{{}}}\n",
                        escape_latex_path(&url)
                    ));
                    if !alt.is_empty() {
                        output.push_str(&format!("\\caption{{{}}}\n", escape_latex(&alt)));
                    }
                    output.push_str("\\end{figure}\n\n");
                }
                PreviewBlock::Rule { .. } => output.push_str("\\hrule\n\n"),
                PreviewBlock::TableOfContents { .. } => {}
                PreviewBlock::FootnoteDefinition { label, text, .. } => {
                    output.push_str(&format!(
                        "[{}] {}\n\n",
                        escape_latex(&label),
                        render_latex_rich_text(&text).trim()
                    ));
                }
                PreviewBlock::Table {
                    rows, alignments, ..
                } => {
                    output.push_str(&render_latex_table(&rows, &alignments));
                    output.push_str("\n\n");
                }
            }
        }

        output
    }

    fn render_html_document_with_style(&self, styled: bool) -> String {
        let metadata = self.front_matter().ok().flatten();
        let title = metadata
            .as_ref()
            .and_then(|metadata| metadata.title.as_deref())
            .or_else(|| {
                self.path
                    .as_ref()
                    .and_then(|path| path.file_stem())
                    .and_then(|stem| stem.to_str())
            })
            .unwrap_or("Untitled");
        let author = metadata
            .as_ref()
            .and_then(|metadata| metadata.author.as_deref())
            .map(|author| {
                format!(
                    "\n<meta name=\"author\" content=\"{}\">",
                    escape_html_attribute(author)
                )
            })
            .unwrap_or_default();
        let date = metadata
            .as_ref()
            .and_then(|metadata| metadata.date.as_deref())
            .map(|date| {
                format!(
                    "\n<meta name=\"date\" content=\"{}\">",
                    escape_html_attribute(date)
                )
            })
            .unwrap_or_default();
        let style = if styled {
            format!("\n<style>{DEFAULT_CSS}</style>")
        } else {
            String::new()
        };

        format!(
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>{author}{date}{style}\n</head>\n<body>\n{}\n</body>\n</html>\n",
            escape_html_text(title),
            self.render_html_fragment()
        )
    }

    pub fn plain_text_preview(&self) -> String {
        let mut output = String::new();
        // pulldown-cmark may split one HTML block across multiple events.
        // Buffer only from a possible raw-text opener. Ordinary HTML keeps
        // its per-event clipboard behavior, including multi-line table rows.
        let mut html_block = String::new();
        for event in Parser::new_ext(self.body_text(), markdown_options()) {
            match event {
                Event::Text(text) if !html_block.is_empty() => html_block.push_str(&text),
                Event::Text(text) | Event::Code(text) => output.push_str(&text),
                Event::Html(text)
                    if !html_block.is_empty() || parse::may_open_html_raw_text(&text) =>
                {
                    html_block.push_str(&text);
                }
                Event::End(TagEnd::HtmlBlock) if !html_block.is_empty() => {
                    output.push_str(&html_preview_plain_text(&html_block));
                    html_block.clear();
                }
                Event::Html(text) | Event::InlineHtml(text) => {
                    output.push_str(&html_preview_plain_text(&text));
                }
                Event::SoftBreak | Event::HardBreak => output.push('\n'),
                Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => output.push_str("\n\n"),
                Event::End(TagEnd::Item) => output.push('\n'),
                _ => {}
            }
        }
        output.trim().to_string()
    }

    pub fn preview_blocks(&self) -> Vec<PreviewBlock> {
        (*self.preview_blocks_shared()).clone()
    }

    /// Cached preview blocks behind an `Arc`, so the per-frame render path can
    /// take a reference-counted handle instead of deep-copying every block.
    pub fn preview_blocks_shared(&self) -> std::sync::Arc<Vec<PreviewBlock>> {
        if let Some(cached) = self.cached_preview_blocks.borrow().as_ref()
            && cached.version == self.text_version
        {
            return cached.value.clone();
        }

        // One pulldown pass yields both the preview blocks and the outline
        // headings; cache both so an open outline panel this frame is a cache
        // hit rather than a second full parse.
        let regional = self.source_mapped_cache.borrow();
        let (blocks, headings) = if let Some(cache) = regional
            .as_ref()
            .filter(|cache| cache.version == self.text_version)
        {
            (cache.blocks(), cache.headings.clone())
        } else {
            let (blocks, headings) = Self::derive_preview_and_outline_with_bold(
                &self.text,
                self.punctuation_adjacent_bold,
            );
            (std::sync::Arc::new(blocks), headings)
        };
        let version = self.text_version;
        *self.cached_preview_blocks.borrow_mut() = Some(Cached {
            version,
            value: blocks.clone(),
        });
        *self.cached_outline.borrow_mut() = Some(Cached {
            version,
            value: headings,
        });
        blocks
    }

    pub fn visual_blocks(&self) -> Vec<VisualBlock> {
        (*self.visual_blocks_shared()).clone()
    }

    /// Remote (`http(s)`) image URLs referenced by the document body, in
    /// first-seen order and deduplicated: Markdown image syntax, raw-HTML
    /// `<img>` parts, and images nested in blockquotes. Drives the export
    /// flow's remote-image prefetch for the built-in DOCX writer.
    pub fn remote_image_urls(&self) -> Vec<String> {
        let mut urls: Vec<String> = Vec::new();
        let blocks = self.preview_blocks_shared();
        for block in blocks.iter() {
            Self::collect_remote_image_urls_from(block, &mut urls);
        }
        urls
    }

    /// One-block walker behind [`Self::remote_image_urls`].
    fn collect_remote_image_urls_from(block: &PreviewBlock, urls: &mut Vec<String>) {
        let push = |url: &str, urls: &mut Vec<String>| {
            if (url.starts_with("http://") || url.starts_with("https://"))
                && !urls.iter().any(|known| known == url)
            {
                urls.push(url.to_string());
            }
        };
        match block {
            PreviewBlock::Image { url, .. } => push(url, urls),
            PreviewBlock::Paragraph { text, .. }
            | PreviewBlock::Heading { text, .. }
            | PreviewBlock::ListItem { text, .. }
            | PreviewBlock::FootnoteDefinition { text, .. } => {
                for span in &text.spans {
                    if let Some(image) = &span.image {
                        push(&image.url, urls);
                    }
                }
            }
            PreviewBlock::BlockQuote { children, .. } => {
                for child in children {
                    Self::collect_remote_image_urls_from(child, urls);
                }
            }
            PreviewBlock::Table { rows, .. } => {
                for row in rows {
                    for cell in row {
                        for span in &cell.spans {
                            if let Some(image) = &span.image {
                                push(&image.url, urls);
                            }
                        }
                    }
                }
            }
            PreviewBlock::Html { images, .. } => {
                for image in images {
                    push(image.url.as_ref(), urls);
                }
            }
            _ => {}
        }
    }

    /// Source-ranged Visual Edit model cached strictly by document version.
    /// Cursor, selection, hover, and focus changes therefore reuse the same
    /// allocation and do not trigger another Markdown parse.
    pub fn visual_blocks_shared(&self) -> std::sync::Arc<Vec<VisualBlock>> {
        self.visual_blocks_shared_with_profile().0
    }

    /// Return the same cached VisualBlock model together with diagnostic work
    /// attribution for benchmarks and deterministic work tests.
    #[doc(hidden)]
    pub fn visual_blocks_shared_with_profile(
        &self,
    ) -> (std::sync::Arc<Vec<VisualBlock>>, VisualDerivationProfile) {
        let mut profile = VisualDerivationProfile::default();
        if let Some(cached) = self.cached_visual_blocks.borrow().as_ref()
            && cached.version == self.text_version
        {
            profile.cache_hit = true;
            profile.visual_blocks = cached.value.len();
            profile.preview_blocks = self
                .source_mapped_cache
                .borrow()
                .as_ref()
                .map_or(0, |cache| cache.preview_count());
            return (cached.value.clone(), profile);
        }
        let semantic_started = std::time::Instant::now();
        let previous_cache = self.source_mapped_cache.borrow_mut().take();
        let pending = self.pending_source_edits.borrow().clone();
        let current_cached_full = self
            .cached_preview_blocks
            .borrow()
            .as_ref()
            .filter(|cached| cached.version == self.text_version)
            .and_then(|preview| {
                self.cached_outline
                    .borrow()
                    .as_ref()
                    .filter(|cached| cached.version == self.text_version)
                    .map(|outline| (preview.value.clone(), outline.value.clone()))
            });
        let mut cache = match (previous_cache.as_ref(), pending.edits()) {
            (Some(previous), Some(edits)) if !edits.is_empty() => {
                source_mapped::SourceMappedCache::update(
                    previous,
                    &self.text,
                    self.text_version,
                    edits,
                )
            }
            (Some(previous), Some(_))
                if previous.version == self.text_version
                    && previous.source.as_ref() == self.text =>
            {
                previous.clone()
            }
            _ => current_cached_full.map_or_else(
                || {
                    source_mapped::SourceMappedCache::derive_full(
                        &self.text,
                        self.text_version,
                        self.punctuation_adjacent_bold,
                    )
                },
                |(blocks, headings)| {
                    source_mapped::SourceMappedCache::from_cached_full(
                        &self.text,
                        self.text_version,
                        self.punctuation_adjacent_bold,
                        blocks,
                        headings,
                    )
                },
            ),
        };
        profile.semantic_update = semantic_started.elapsed();
        profile.preview_blocks = cache.preview_count();

        let visual_started = std::time::Instant::now();
        let (mut blocks, rebuilt, reused) =
            with_image_identity_interner(|| cache.build_visual(previous_cache.as_ref()));
        profile.visual_build = visual_started.elapsed();
        profile.rebuilt_visual_blocks = rebuilt;
        profile.reused_visual_blocks = reused;

        let identity_started = std::time::Instant::now();
        if let (Some(previous), Some(edits)) = (previous_cache.as_ref(), pending.edits())
            && !edits.is_empty()
            && let Some(old_visual) = self.cached_visual_blocks.borrow().as_ref()
            && old_visual.version == previous.version
        {
            profile.identity_candidates =
                cache.reconcile_visual(previous, &old_visual.value, &mut blocks, edits);
        }
        profile.identity_reconcile = identity_started.elapsed();
        profile.visual_blocks = blocks.len();
        let blocks = std::sync::Arc::new(blocks);
        cache.retain_visual(blocks.clone());
        *self.cached_preview_blocks.borrow_mut() = cache.cached_blocks().map(|blocks| Cached {
            version: self.text_version,
            value: blocks,
        });
        *self.cached_outline.borrow_mut() = Some(Cached {
            version: self.text_version,
            value: cache.headings.clone(),
        });
        *self.source_mapped_cache.borrow_mut() = Some(cache);
        self.pending_source_edits.borrow_mut().reset_incremental();
        *self.cached_visual_blocks.borrow_mut() = Some(Cached {
            version: self.text_version,
            value: blocks.clone(),
        });
        (blocks, profile)
    }

    /// Build one validated replacement for a dedicated Visual Edit block
    /// field. Prose and complete source islands intentionally return `None`
    /// and keep using the ordinary source-selection path.
    pub fn direct_visual_block_edit(
        &self,
        range: Range<usize>,
        replacement: &str,
    ) -> Option<VisualBlockEdit> {
        if range.start > range.end
            || range.end > self.text.len()
            || !self.text.is_char_boundary(range.start)
            || !self.text.is_char_boundary(range.end)
        {
            return None;
        }
        let blocks = self.visual_blocks_shared();
        let (block, field) = blocks
            .iter()
            .filter(|b| b.touches_offset(range.start))
            .find_map(|block| {
                block
                    .editor
                    .as_ref()?
                    .field_containing(&range)
                    .map(|field| (block, field))
            })?;
        let mut replacement = sanitize_visual_field_replacement(
            &self.text,
            field.kind,
            &field.source_range,
            replacement,
        );
        let mut trailing_separator_len = 0;
        if matches!(
            field.kind,
            VisualEditorFieldKind::CodePayload | VisualEditorFieldKind::MathPayload
        ) && range.end == field.source_range.end
            && !replacement.is_empty()
            && !replacement.ends_with(['\r', '\n'])
        {
            let closing = match block.editor.as_ref()? {
                VisualBlockEditor::Code { closing_fence, .. } => Some(closing_fence),
                VisualBlockEditor::Math {
                    closing_delimiter, ..
                } if field.kind == VisualEditorFieldKind::MathPayload
                    && self.text[closing_delimiter.clone()].starts_with('`') =>
                {
                    Some(closing_delimiter)
                }
                _ => None,
            };
            if closing.is_some_and(|closing| {
                !closing.is_empty() && field.source_range.end == closing.start
            }) {
                let newline = if self.text.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                trailing_separator_len = newline.len();
                replacement.push_str(newline);
            }
        }
        if let VisualEditorFieldKind::TableCell { row, column } = field.kind {
            let source = table::TableSource::new(
                &self.text,
                block.source_range.clone(),
                block.quote_context.as_ref(),
            )?;
            let table_source = source.markdown();
            let authored_cell = table_cell_source_ranges(table_source)?
                .into_iter()
                .find(|cell| cell.row == row && cell.column == column)?;
            if source.source_range(authored_cell.source_range)? != field.source_range {
                return None;
            }
            let mut table = parse_markdown_table(table_source)?;
            if table.rows.get(row)?.get(column)? != &self.text[field.source_range.clone()] {
                return None;
            }
            if !authored_cell.authored {
                if block.quote_context.is_some() || block.list_depth > 0 {
                    return None;
                }
                let block_source = self.text.get(block.source_range.clone())?;
                let prefix_len = source.prefix_len;
                // A parser-padded missing cell has no authored delimiter to
                // patch. Materialize that row through the proven table path.
                let relative =
                    range.start - field.source_range.start..range.end - field.source_range.start;
                table.rows[row][column].replace_range(relative.clone(), &replacement);
                let mut formatted = format_markdown_table(&table);
                if block_source.contains("\r\n") {
                    formatted = formatted.replace('\n', "\r\n");
                }
                let cell = table_cell_source_ranges(&formatted)?
                    .into_iter()
                    .find(|cell| cell.row == row && cell.column == column)?;
                let inserted_start = block.source_range.start
                    + prefix_len
                    + cell.source_range.start
                    + relative.start;
                let inserted_end = inserted_start + replacement.len();
                return Some(VisualBlockEdit {
                    document_version: self.text_version,
                    block_id: block.id,
                    field: field.clone(),
                    range: block.source_range.clone(),
                    replacement: format!("{}{formatted}", &block_source[..prefix_len]),
                    inserted_range_after: inserted_start..inserted_end,
                    selection_after: inserted_end..inserted_end,
                });
            }
            let inserted_start = range.start;
            let inserted_end = inserted_start + replacement.len();
            return Some(VisualBlockEdit {
                document_version: self.text_version,
                block_id: block.id,
                field: field.clone(),
                range,
                replacement,
                inserted_range_after: inserted_start..inserted_end,
                selection_after: inserted_end..inserted_end,
            });
        }
        let inserted_start = range.start;
        let inserted_end = inserted_start + replacement.len();
        Some(VisualBlockEdit {
            document_version: self.text_version,
            block_id: block.id,
            field: field.clone(),
            range,
            replacement,
            inserted_range_after: inserted_start..inserted_end,
            selection_after: inserted_end - trailing_separator_len
                ..inserted_end - trailing_separator_len,
        })
    }

    /// The atomic HTML break containing or adjacent to a Visual Edit cell
    /// caret in the requested direction. Parsed ranges exclude code/escapes.
    pub fn visual_table_break_range_at(
        &self,
        byte_index: usize,
        forward: bool,
    ) -> Option<Range<usize>> {
        let blocks = self.visual_blocks_shared();
        let block = blocks
            .iter()
            .find(|block| block.touches_offset(byte_index))?;
        let VisualBlockEditor::Table { cells } = block.editor.as_ref()? else {
            return None;
        };
        cells
            .iter()
            .flat_map(|cell| &cell.hard_breaks)
            .find(|range| {
                if forward {
                    range.start <= byte_index && byte_index < range.end
                } else {
                    range.start < byte_index && byte_index <= range.end
                }
            })
            .cloned()
    }

    /// One canonical removal of an elided data-URI payload token adjacent to
    /// the caret: Backspace at the token's trailing edge and forward-Delete
    /// at its leading edge remove the whole opaque payload in a single
    /// undoable replacement, because the token is one atomic unit. Works on
    /// every payload-bearing surface (image source, raw-HTML blocks), and
    /// on parsed table-cell HTML breaks displayed as a single newline.
    pub fn visual_atomic_token_edit(
        &self,
        byte_index: usize,
        forward: bool,
    ) -> Option<VisualStructuralEdit> {
        let offset = clamp_to_char_boundary(&self.text, byte_index);
        let blocks = self.visual_blocks_shared();
        if let Some(range) = self.visual_table_break_range_at(offset, forward) {
            return Some(VisualStructuralEdit {
                range: range.clone(),
                replacement: String::new(),
                selection_after: range.start..range.start,
            });
        }
        let payload_range = blocks
            .iter()
            .filter(|b| b.touches_offset(offset))
            .find_map(|block| {
                let editor = block.editor.as_ref()?;
                let payload = match editor {
                    VisualBlockEditor::Image { payload, .. }
                    | VisualBlockEditor::Html { payload } => payload,
                    _ => return None,
                };
                (payload.source_range.contains(&offset)).then(|| payload.source_range.clone())
            })?;
        let token = visual::data_uri_payload_ranges(&self.text, payload_range)
            .into_iter()
            .find(|token| {
                if forward {
                    offset == token.start
                } else {
                    offset == token.end
                }
            })?;
        Some(VisualStructuralEdit {
            range: token.clone(),
            replacement: String::new(),
            selection_after: token.start..token.start,
        })
    }

    pub fn validate_visual_block_edit(&self, edit: &VisualBlockEdit) -> bool {
        edit.document_version == self.text_version
            && self.visual_blocks_shared().iter().any(|block| {
                if block.id != edit.block_id {
                    return false;
                }
                let Some(editor) = block.editor.as_ref() else {
                    return false;
                };
                if !editor
                    .fields()
                    .into_iter()
                    .any(|field| field == &edit.field)
                {
                    return false;
                }
                match edit.field.kind {
                    VisualEditorFieldKind::TableCell { .. } => {
                        edit.range == block.source_range
                            || (edit.range.start >= edit.field.source_range.start
                                && edit.range.end <= edit.field.source_range.end)
                    }
                    _ => {
                        edit.range.start >= edit.field.source_range.start
                            && edit.range.end <= edit.field.source_range.end
                    }
                }
            })
    }

    /// Return the dedicated field that owns the complete canonical selection.
    pub fn visual_editor_field_at(&self, range: &Range<usize>) -> Option<VisualEditorField> {
        self.visual_blocks_shared()
            .iter()
            .filter(|b| b.touches_offset(range.start))
            .find_map(|block| block.editor.as_ref()?.field_containing(range).cloned())
    }

    /// Resolve Tab traversal for multi-field visual editors. Code and math
    /// retain ordinary indentation behavior because each owns one payload.
    pub fn visual_editor_tab_target(
        &self,
        range: &Range<usize>,
        forward: bool,
    ) -> Option<Range<usize>> {
        let blocks = self.visual_blocks_shared();
        let (block_index, editor, field_index) = blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.touches_offset(range.start))
            .find_map(|(block_index, block)| {
                let editor = block.editor.as_ref()?;
                if !matches!(editor, VisualBlockEditor::Table { .. }) {
                    return None;
                }
                let fields = editor.fields();
                let field_index = fields.iter().position(|field| {
                    range.start >= field.source_range.start && range.end <= field.source_range.end
                })?;
                Some((block_index, editor, field_index))
            })?;
        let fields = editor.fields();
        if forward {
            if let Some(field) = fields.get(field_index + 1) {
                return Some(field.source_range.clone());
            }
            let boundary = blocks
                .get(block_index + 1)
                .map_or(fields[field_index].source_range.end, |block| {
                    block.source_range.start
                });
            Some(boundary..boundary)
        } else {
            if field_index > 0 {
                return Some(fields[field_index - 1].source_range.clone());
            }
            let boundary = blocks[..block_index]
                .iter()
                .rev()
                .find(|block| !matches!(block.kind, VisualBlockKind::Whitespace))
                .map_or(fields[field_index].source_range.start, |block| {
                    let source = &self.text[block.source_range.clone()];
                    block.source_range.start + source.trim_end_matches(['\r', '\n']).len()
                });
            Some(boundary..boundary)
        }
    }

    /// Keep arrow/deletion movement out of hidden block delimiters. A field
    /// edge hands off to its sibling field or the adjacent visual block.
    pub fn visual_editor_edge_target(&self, offset: usize, forward: bool) -> Option<usize> {
        let range = offset..offset;
        let blocks = self.visual_blocks_shared();
        let (block_index, fields, field_index) = blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.touches_offset(range.start))
            .find_map(|(block_index, block)| {
                let editor = block.editor.as_ref()?;
                // The language info token is not a mounted sibling editor: for
                // code fences only the payload participates in edge handoff,
                // so stepping off its closing edge still hands to the next
                // visual block instead of the fence header.
                let fields: Vec<&VisualEditorField> = match editor {
                    VisualBlockEditor::Code { payload, .. } => vec![payload],
                    _ => editor.fields(),
                };
                let field_index = fields.iter().position(|field| {
                    range.start >= field.source_range.start && range.end <= field.source_range.end
                })?;
                Some((block_index, fields, field_index))
            })?;
        let field = fields[field_index];
        if forward {
            if offset != field.source_range.end {
                return None;
            }
            Some(
                fields
                    .get(field_index + 1)
                    .map(|next| next.source_range.start)
                    .or_else(|| {
                        blocks
                            .get(block_index + 1)
                            .map(|block| block.source_range.start)
                    })
                    .unwrap_or(offset),
            )
        } else {
            if offset != field.source_range.start {
                return None;
            }
            Some(
                field_index
                    .checked_sub(1)
                    .map(|previous| fields[previous].source_range.end)
                    .or_else(|| {
                        block_index
                            .checked_sub(1)
                            .and_then(|previous| blocks.get(previous))
                            .map(|block| block.source_range.end)
                    })
                    .unwrap_or(offset),
            )
        }
    }

    #[cfg(test)]
    fn source_mapped_derivation_counters(&self) -> source_mapped::DerivationCounters {
        self.source_mapped_cache
            .borrow()
            .as_ref()
            .map(|cache| cache.counters)
            .unwrap_or_default()
    }

    /// Fold derived state computed elsewhere (a background thread running
    /// [`Self::derive_preview_and_outline`] on a snapshot of this document's
    /// text taken at `version`) into the caches. Dropped when the document has
    /// changed since the snapshot, so a slow parse can never overwrite the
    /// derived state of newer text.
    pub fn install_derived(
        &self,
        version: u64,
        blocks: std::sync::Arc<Vec<PreviewBlock>>,
        headings: Vec<Heading>,
    ) {
        if version != self.text_version {
            return;
        }
        *self.cached_preview_blocks.borrow_mut() = Some(Cached {
            version,
            value: blocks,
        });
        *self.cached_outline.borrow_mut() = Some(Cached {
            version,
            value: headings,
        });
    }

    /// Single pulldown pass producing both the preview blocks and the outline
    /// headings. Merging them avoids a second full parse for the outline. The
    /// heading offsets/titles are accumulated exactly as `compute_outline_only`
    /// does (from every `Text`/`Code` event inside a heading) so the two paths
    /// stay byte-identical — an invariant locked by a unit test.
    ///
    /// Takes the text instead of `&self` so a background thread can run it on
    /// a snapshot of the document; the result is folded back into the caches
    /// via [`Self::install_derived`].
    pub fn derive_preview_and_outline(text: &str) -> (Vec<PreviewBlock>, Vec<Heading>) {
        Self::derive_preview_and_outline_with_bold(text, false)
    }

    pub fn derive_preview_and_outline_with_bold(
        text: &str,
        punctuation_adjacent_bold: bool,
    ) -> (Vec<PreviewBlock>, Vec<Heading>) {
        with_image_identity_interner(|| {
            Self::derive_preview_and_outline_inner(text, punctuation_adjacent_bold)
        })
    }

    fn derive_preview_and_outline_inner(
        text: &str,
        punctuation_adjacent_bold: bool,
    ) -> (Vec<PreviewBlock>, Vec<Heading>) {
        let (body, body_offset) = markdown_body_and_offset(text);
        let mut blocks = Vec::new();
        let mut headings: Vec<Heading> = Vec::new();
        let mut outline_current = None::<OutlineHeadingDraft>;
        let mut heading: Option<(u8, Vec<InlineSpan>, std::ops::Range<usize>)> = None;
        let mut paragraph: Option<(Vec<InlineSpan>, std::ops::Range<usize>)> = None;
        let mut quote_depth = 0usize;
        let mut quote: Vec<InlineSpan> = Vec::new();
        let mut quote_children: Vec<PreviewBlock> = Vec::new();
        let mut quote_source_range: Option<std::ops::Range<usize>> = None;
        let mut quote_alert: Option<AlertKind> = None;
        let mut list_stack: Vec<ListLevelDraft> = Vec::new();
        let mut list_item: Option<ListItemDraft> = None;
        let mut after_list_fence = false;
        let mut image: Option<ImageDraft> = None;
        let mut code: Option<(Option<String>, String, std::ops::Range<usize>, bool)> = None;
        let mut table: Option<TableDraft> = None;
        let mut inline = InlineStateDraft::default();
        let mut footnote: Option<(String, Vec<InlineSpan>, std::ops::Range<usize>)> = None;
        // Open definition-list definition: its flattened inline spans and
        // source range. Tight definitions feed `paragraph` directly; loose
        // ones feed it through their own paragraphs.
        let mut definition: Option<(Vec<InlineSpan>, std::ops::Range<usize>)> = None;

        for (event, range) in
            coalesced_offset_events(body, markdown_options(), punctuation_adjacent_bold)
        {
            let source_range = body_offset + range.start..body_offset + range.end;
            // Loose lists send ordinary paragraph events. For a tight list,
            // collect the inline events immediately after a fence into the
            // same paragraph draft until the next block or the item ends.
            if after_list_fence {
                if parse::is_inline_event(&event) {
                    let (_, range) = paragraph.get_or_insert_with(|| {
                        inline.html.clear();
                        (Vec::new(), source_range.clone())
                    });
                    range.end = range.end.max(source_range.end);
                } else {
                    after_list_fence = false;
                    if let Some((spans, range)) = paragraph.take() {
                        emit_finished_paragraph(
                            if quote_depth > 0 {
                                &mut quote_children
                            } else {
                                &mut blocks
                            },
                            text,
                            spans,
                            range,
                            list_stack.len(),
                        );
                    }
                }
            }
            let quoted_block_line_start = (quote_depth > 0
                && matches!(event, Event::Rule | Event::Start(Tag::CodeBlock(_))))
            .then(|| text[..source_range.start].rfind('\n').map_or(0, |i| i + 1));
            // A nested block owns the quote prefix on its own line. When
            // sharing a line with the list marker, leave that prefix intact.
            if let Some(line_start) = quoted_block_line_start
                && let Some(item) = list_item.as_mut()
                && item.destination == ListItemDestination::BlockQuote
            {
                item.record_nested_block_start(if line_start > item.source_range.start {
                    line_start
                } else {
                    source_range.start
                });
            }
            // A nested non-paragraph block ends the definition's own text:
            // emit it now (so it precedes the nested block) with a range that
            // stops where the nested block starts; later content renders as
            // ordinary blocks.
            if definition.is_some()
                && matches!(
                    &event,
                    Event::Start(
                        Tag::List(_)
                            | Tag::CodeBlock(_)
                            | Tag::BlockQuote(_)
                            | Tag::Table(_)
                            | Tag::Heading { .. }
                            | Tag::HtmlBlock
                            | Tag::DefinitionList
                    ) | Event::Rule
                )
                && let Some((mut spans, detail_range)) = definition.take()
            {
                if let Some((direct, _)) = paragraph.take() {
                    append_definition_spans(&mut spans, direct);
                }
                let end = quoted_block_line_start
                    .filter(|start| *start > detail_range.start)
                    .unwrap_or(source_range.start);
                push_nonempty_block(
                    if quote_depth > 0 {
                        &mut quote_children
                    } else {
                        &mut blocks
                    },
                    PreviewBlock::DefinitionDetail {
                        text: finish_rich_text(spans),
                        source_range: detail_range.start..end,
                    },
                );
            }
            match event {
                Event::Start(Tag::DefinitionListTitle) => {
                    inline.html.clear();
                    paragraph = Some((Vec::new(), source_range));
                }
                Event::End(TagEnd::DefinitionListTitle) => {
                    if let Some((spans, title_range)) = paragraph.take() {
                        push_nonempty_block(
                            if quote_depth > 0 {
                                &mut quote_children
                            } else {
                                &mut blocks
                            },
                            PreviewBlock::DefinitionTerm {
                                text: finish_rich_text(spans),
                                source_range: title_range,
                            },
                        );
                    }
                }
                Event::Start(Tag::DefinitionListDefinition) => {
                    inline.html.clear();
                    definition = Some((Vec::new(), source_range.clone()));
                    paragraph = Some((Vec::new(), source_range));
                }
                Event::End(TagEnd::DefinitionListDefinition) => {
                    if let Some((mut spans, detail_range)) = definition.take() {
                        if let Some((direct, _)) = paragraph.take() {
                            append_definition_spans(&mut spans, direct);
                        }
                        push_nonempty_block(
                            if quote_depth > 0 {
                                &mut quote_children
                            } else {
                                &mut blocks
                            },
                            PreviewBlock::DefinitionDetail {
                                text: finish_rich_text(spans),
                                source_range: detail_range,
                            },
                        );
                    }
                }
                Event::Start(Tag::Heading { level, id, .. }) => {
                    let level = heading_level_to_u8(level);
                    heading = Some((level, Vec::new(), source_range.clone()));
                    outline_current = Some(OutlineHeadingDraft::new(
                        level,
                        source_range.start,
                        id.as_deref(),
                    ));
                }
                Event::End(TagEnd::Heading(_)) => {
                    inline.html.clear();
                    if let Some((level, spans, heading_range)) = heading.take() {
                        push_nonempty_block(
                            if quote_depth > 0 {
                                &mut quote_children
                            } else {
                                &mut blocks
                            },
                            PreviewBlock::Heading {
                                level,
                                text: finish_rich_text(spans),
                                source_range: heading_range,
                            },
                        );
                    }
                    if let Some(draft) = outline_current.take() {
                        headings.push(draft.finish());
                    }
                }
                Event::Start(Tag::FootnoteDefinition(label)) => {
                    footnote = Some((label.to_string(), Vec::new(), source_range));
                }
                Event::End(TagEnd::FootnoteDefinition) => {
                    if let Some((label, spans, _)) = footnote.take() {
                        blocks.push(PreviewBlock::FootnoteDefinition {
                            label,
                            text: finish_rich_text(spans),
                            source_range,
                        });
                    }
                }
                Event::Start(Tag::Paragraph) => {
                    inline.html.clear();
                    if let Some((spans, _)) = definition.as_mut()
                        && let Some((direct, _)) = paragraph.take()
                    {
                        append_definition_spans(spans, direct);
                    }
                    paragraph = Some((Vec::new(), source_range));
                }
                Event::End(TagEnd::Paragraph) => {
                    if let Some((spans, paragraph_range)) = paragraph.take() {
                        if let Some((_, footnote_spans, _)) = footnote.as_mut() {
                            if !footnote_spans.is_empty() && !spans.is_empty() {
                                append_span(footnote_spans, "\n", InlineStyle::default(), None);
                            }
                            footnote_spans.extend(spans);
                        } else if let Some((definition_spans, _)) = definition.as_mut() {
                            append_definition_spans(definition_spans, spans);
                        } else if let Some(item) = list_item.as_mut() {
                            // Keep a line break between sibling paragraphs that get
                            // flattened into one list item. Image spans already
                            // land on `item.spans` via `append_preview_image`.
                            append_span(&mut item.spans, "\n", InlineStyle::default(), None);
                            let _ = spans;
                        } else if table.is_none() {
                            emit_finished_paragraph(
                                if quote_depth > 0 {
                                    &mut quote_children
                                } else {
                                    &mut blocks
                                },
                                text,
                                spans,
                                paragraph_range,
                                list_stack.len(),
                            );
                        }
                    }
                }
                Event::Start(Tag::BlockQuote(kind)) => {
                    // A top-level blockquote can be a block nested inside an
                    // open list item. Whether the item's direct source
                    // ownership really ends where the quote begins is decided
                    // when the quote closes (see TagEnd::BlockQuote); until
                    // then the boundary stays tentative on the draft.
                    if quote_depth == 0
                        && let Some(item) = list_item.as_mut()
                    {
                        item.record_open_quote_start(source_range.start);
                    }
                    quote_depth += 1;
                    if quote_depth == 1 {
                        quote.clear();
                        quote_children.clear();
                        quote_source_range = Some(source_range);
                        quote_alert = kind.map(gfm_alert_kind);
                    }
                }
                Event::End(TagEnd::BlockQuote(_)) => {
                    if quote_depth == 1 {
                        let residual = finish_rich_text(std::mem::take(&mut quote));
                        if !residual.is_empty() {
                            quote_children.push(PreviewBlock::Paragraph {
                                text: residual,
                                list_depth: 0,
                                source_range: quote_source_range
                                    .clone()
                                    .unwrap_or_else(|| source_range.clone()),
                            });
                        }
                        let mut alert = quote_alert.take();
                        let mut children = std::mem::take(&mut quote_children);
                        // As at the document root, a list item closes after
                        // its nested blocks. Restore authored order first.
                        children.sort_by_key(|child| child.source_range().start);
                        // `> [!NOTE] Title` is not a GFM alert to the parser;
                        // recognize the titled form here.
                        let mut alert_title = None;
                        if alert.is_none()
                            && let Some((kind, title)) = split_titled_alert(text, &mut children)
                        {
                            alert = Some(kind);
                            alert_title = Some(title);
                        }
                        if !children.is_empty() || alert.is_some() {
                            let quote_range = quote_source_range.take().unwrap_or(source_range);
                            // The quote materializes as its own block, so a
                            // list item containing it stops owning source at
                            // the quote's start.
                            if let Some(item) = list_item.as_mut() {
                                item.close_open_quote(Some(quote_range.start));
                            }
                            blocks.push(PreviewBlock::BlockQuote {
                                children,
                                alert,
                                alert_title,
                                source_range: quote_range,
                            });
                        } else {
                            quote_source_range = None;
                            // Nothing was emitted for this quote (its content
                            // folded back into the open list item), so the
                            // item keeps owning the quote's bytes.
                            if let Some(item) = list_item.as_mut() {
                                item.close_open_quote(None);
                            }
                        }
                    }
                    quote_depth = quote_depth.saturating_sub(1);
                }
                Event::Start(Tag::List(start)) => {
                    list_stack.push(ListLevelDraft {
                        ordered: start.is_some(),
                        next_index: start.unwrap_or(1),
                        quote_depth,
                    });
                }
                Event::End(TagEnd::List(_)) => {
                    list_stack.pop();
                }
                Event::Start(Tag::Item) => {
                    // A new item can begin while the previous one is still
                    // open (a nested list follows the item's own text). Flush
                    // the open draft so the parent item is not lost.
                    flush_list_item(&mut blocks, &mut quote_children, list_item.take());
                    let index = list_stack.last_mut().and_then(|level| {
                        level.ordered.then(|| {
                            let index = level.next_index;
                            level.next_index = level.next_index.saturating_add(1);
                            index
                        })
                    });
                    list_item = Some(ListItemDraft {
                        level: list_stack.len().max(1),
                        ordered: list_stack
                            .last()
                            .map(|level| level.ordered)
                            .unwrap_or(false),
                        index,
                        checked: None,
                        spans: Vec::new(),
                        source_range,
                        destination: if quote_depth > 0 {
                            ListItemDestination::BlockQuote
                        } else {
                            ListItemDestination::Document
                        },
                        nested_block_start: None,
                        open_quote_start: None,
                    });
                }
                Event::End(TagEnd::Item) => {
                    inline.html.clear();
                    if let Some(item) = list_item.as_mut() {
                        item.source_range = source_range;
                    }
                    flush_list_item(&mut blocks, &mut quote_children, list_item.take());
                }
                Event::TaskListMarker(checked) => {
                    if let Some(item) = list_item.as_mut() {
                        item.checked = Some(checked);
                    }
                }
                Event::Start(Tag::Strong) => inline.bold += 1,
                Event::End(TagEnd::Strong) => inline.bold = inline.bold.saturating_sub(1),
                Event::Start(Tag::Emphasis) => inline.italic += 1,
                Event::End(TagEnd::Emphasis) => inline.italic = inline.italic.saturating_sub(1),
                Event::Start(Tag::Strikethrough) => inline.strikethrough += 1,
                Event::End(TagEnd::Strikethrough) => {
                    inline.strikethrough = inline.strikethrough.saturating_sub(1);
                }
                Event::Start(Tag::Link { dest_url, .. }) => {
                    inline.links.push(dest_url.to_string());
                }
                Event::End(TagEnd::Link) => {
                    inline.links.pop();
                }
                Event::Start(Tag::Image {
                    dest_url, title, ..
                }) => {
                    let title = (!title.is_empty()).then(|| title.to_string());
                    image = Some(ImageDraft {
                        alt: String::new(),
                        url: dest_url.to_string(),
                        title: title.clone(),
                        presentation: image_presentation_from_title(title.as_deref()),
                        source_range,
                        identity: ImageSourceIdentity::for_url(dest_url.as_ref()),
                    });
                }
                Event::End(TagEnd::Image) => {
                    if let Some(image) = image.take() {
                        if let Err(image) = append_preview_image(
                            &mut heading,
                            &mut paragraph,
                            &mut quote,
                            quote_depth,
                            &mut list_item,
                            &mut table,
                            image,
                            inline.style(),
                            inline.link(),
                        ) {
                            blocks.push(PreviewBlock::Image {
                                alt: clean_preview_text(&image.alt),
                                url: image.url,
                                title: image.title,
                                presentation: image.presentation,
                                source_range: image.source_range,
                                identity: image.identity,
                            });
                        }
                    }
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    // A code block is emitted separately. Finish the footnote's
                    // direct prose here so its inline projection cannot replay
                    // the code, and later paragraphs follow it in source order.
                    if quote_depth == 0
                        && list_stack.is_empty()
                        && let Some((label, spans, note_range)) = footnote.take()
                    {
                        blocks.push(PreviewBlock::FootnoteDefinition {
                            label,
                            text: finish_rich_text(spans),
                            source_range: note_range.start..source_range.start,
                        });
                    }
                    let fenced = matches!(kind, CodeBlockKind::Fenced(_));
                    let language = match kind {
                        CodeBlockKind::Fenced(info) => info
                            .split_whitespace()
                            .next()
                            .filter(|language| !language.is_empty())
                            .map(ToOwned::to_owned),
                        CodeBlockKind::Indented => None,
                    };
                    code = Some((language, String::new(), source_range, fenced));
                }
                Event::End(TagEnd::CodeBlock) => {
                    if let Some((language, code, code_range, fenced)) = code.take() {
                        if let Some(item) = list_item.as_mut()
                            && item.destination == ListItemDestination::Document
                        {
                            item.record_nested_block_start(code_range.start);
                        }
                        let list_depth = list_stack.len();
                        if fenced
                            && list_stack
                                .last()
                                .is_some_and(|level| level.quote_depth == quote_depth)
                        {
                            // Start(Item) already carries the complete subtree range.
                            // Seal its marker and direct text before later paragraphs
                            // can be appended to that row, keeping the list open.
                            flush_list_item(&mut blocks, &mut quote_children, list_item.take());
                            after_list_fence = true;
                        }
                        let code = code.trim_end_matches('\n').to_string();
                        let target = if quote_depth > 0 {
                            &mut quote_children
                        } else {
                            &mut blocks
                        };
                        if language
                            .as_deref()
                            .is_some_and(|language| language.eq_ignore_ascii_case("math"))
                        {
                            let authored = text
                                .get(code_range.clone())
                                .map_or_else(|| code.clone(), str::to_string);
                            target.push(PreviewBlock::MathBlock {
                                error: validate_latex(&code).err(),
                                latex: code,
                                authored,
                                delimiter: MathDelimiter::Fenced,
                                source_range: code_range,
                                list_depth,
                            });
                        } else {
                            target.push(PreviewBlock::CodeBlock {
                                language,
                                code,
                                source_range: code_range,
                                list_depth,
                                fenced,
                            });
                        }
                    }
                }
                Event::Rule => {
                    let target = if quote_depth > 0 {
                        &mut quote_children
                    } else {
                        &mut blocks
                    };
                    target.push(PreviewBlock::Rule { source_range });
                }
                Event::Start(Tag::Table(alignments)) => {
                    let draft = TableDraft {
                        alignments: alignments
                            .iter()
                            .map(|alignment| match alignment {
                                Alignment::Left => TableAlignment::Left,
                                Alignment::Center => TableAlignment::Center,
                                Alignment::Right => TableAlignment::Right,
                                Alignment::None => TableAlignment::Default,
                            })
                            .collect(),
                        ..TableDraft::default()
                    };
                    table = Some(draft);
                }
                Event::End(TagEnd::Table) => {
                    if let Some(table) = table.take()
                        && !table.rows.is_empty()
                    {
                        let table_range = table_preview_source_range(text, source_range);
                        if table_range.is_empty() {
                            continue;
                        }
                        if let Some(item) = list_item.as_mut() {
                            item.record_nested_block_start(table_range.start);
                        }
                        let children = if quote_depth > 0 {
                            &mut quote_children
                        } else {
                            &mut blocks
                        };
                        children.push(PreviewBlock::Table {
                            rows: table.rows,
                            alignments: table.alignments,
                            source_range: table_range,
                            list_depth: list_stack.len(),
                        });
                    }
                }
                Event::Start(Tag::TableHead) => {
                    if let Some(table) = table.as_mut() {
                        table.current_row = Some(Vec::new());
                    }
                }
                Event::End(TagEnd::TableHead) => {
                    if let Some(table) = table.as_mut()
                        && let Some(row) = table.current_row.take()
                    {
                        table.rows.push(row);
                    }
                }
                Event::Start(Tag::TableRow) => {
                    if let Some(table) = table.as_mut() {
                        table.current_row = Some(Vec::new());
                    }
                }
                Event::End(TagEnd::TableRow) => {
                    if let Some(table) = table.as_mut()
                        && let Some(row) = table.current_row.take()
                    {
                        table.rows.push(row);
                    }
                }
                Event::Start(Tag::TableCell) => {
                    if let Some(table) = table.as_mut() {
                        table.current_cell.clear();
                    }
                }
                Event::End(TagEnd::TableCell) => {
                    inline.html.clear();
                    if let Some(table) = table.as_mut()
                        && let Some(row) = table.current_row.as_mut()
                    {
                        row.push(finish_rich_text(std::mem::take(&mut table.current_cell)));
                    }
                }
                Event::Text(content) => {
                    let (literal, rest) =
                        if parse::escaped_extension_prefix(text, source_range.start, &content) {
                            content.split_at(1)
                        } else {
                            ("", content.as_ref())
                        };
                    let guarded_literal;
                    let literal_fragment = if !literal.is_empty()
                        && image.is_none()
                        && code.is_none()
                        && matches!(literal, "=" | "^" | "~" | ":")
                        && !text.contains(parse::ESCAPED_EXT_GUARD)
                    {
                        guarded_literal = format!("{}{literal}", parse::ESCAPED_EXT_GUARD);
                        guarded_literal.as_str()
                    } else {
                        literal
                    };
                    for (fragment, extended) in [(literal_fragment, false), (rest, true)] {
                        if !fragment.is_empty() {
                            push_preview_rich(
                                &mut heading,
                                &mut paragraph,
                                &mut quote,
                                quote_depth,
                                &mut list_item,
                                &mut image,
                                &mut code,
                                &mut table,
                                fragment,
                                inline.style(),
                                inline.link(),
                                extended,
                            );
                        }
                    }
                    if let Some(draft) = &mut outline_current {
                        draft.push_text(&content);
                    }
                }
                Event::Code(text) => {
                    let mut style = inline.style();
                    style.code = true;
                    if let Some(draft) = &mut outline_current {
                        draft.push_text(&text);
                    }
                    push_preview_rich(
                        &mut heading,
                        &mut paragraph,
                        &mut quote,
                        quote_depth,
                        &mut list_item,
                        &mut image,
                        &mut code,
                        &mut table,
                        &text,
                        style,
                        inline.link(),
                        false,
                    );
                }
                Event::Html(html) => {
                    let html_string = html.to_string();
                    let nested_container = heading.is_none()
                        && image.is_none()
                        && code.is_none()
                        && table.is_none()
                        && (list_item.is_some() || quote_depth > 0);
                    let standalone_html = heading.is_none()
                        && paragraph.is_none()
                        && quote_depth == 0
                        && list_item.is_none()
                        && image.is_none()
                        && code.is_none()
                        && table.is_none();
                    if standalone_html {
                        push_html_block(&mut blocks, text, source_range, 0);
                    } else if nested_container {
                        if let Some(item) = list_item.as_mut() {
                            item.record_nested_block_start(source_range.start);
                        }
                        let target = if quote_depth > 0 {
                            &mut quote_children
                        } else {
                            &mut blocks
                        };
                        push_html_block(target, text, source_range, list_stack.len());
                    } else {
                        let text = html_preview_plain_text(&html_string);
                        if !text.is_empty() {
                            push_preview_rich(
                                &mut heading,
                                &mut paragraph,
                                &mut quote,
                                quote_depth,
                                &mut list_item,
                                &mut image,
                                &mut code,
                                &mut table,
                                &text,
                                inline.style(),
                                inline.link(),
                                false,
                            );
                        }
                    }
                }
                Event::InlineHtml(html) => {
                    if inline.html.handle(&html) {
                        continue;
                    }
                    if let Some(html_image) = parse::parse_inline_html_image(&html) {
                        let draft = ImageDraft {
                            alt: html_image.alt,
                            title: html_image.title,
                            presentation: None,
                            identity: ImageSourceIdentity::for_url(&html_image.url),
                            url: html_image.url,
                            source_range,
                        };
                        let _ = append_preview_image(
                            &mut heading,
                            &mut paragraph,
                            &mut quote,
                            quote_depth,
                            &mut list_item,
                            &mut table,
                            draft,
                            inline.style(),
                            inline.link(),
                        );
                        continue;
                    }
                    if matches!(
                        parse::parse_inline_html_style_tag(&html),
                        Some(parse::InlineHtmlStyleTag::LineBreak)
                    ) {
                        push_preview_rich(
                            &mut heading,
                            &mut paragraph,
                            &mut quote,
                            quote_depth,
                            &mut list_item,
                            &mut image,
                            &mut code,
                            &mut table,
                            "\n",
                            inline.style(),
                            inline.link(),
                            false,
                        );
                        continue;
                    }
                    let standalone_html = heading.is_none()
                        && paragraph.is_none()
                        && quote_depth == 0
                        && list_item.is_none()
                        && image.is_none()
                        && code.is_none()
                        && table.is_none();
                    if standalone_html {
                        push_html_block(&mut blocks, text, source_range, 0);
                    } else {
                        let text = html_preview_plain_text(&html);
                        if !text.is_empty() {
                            push_preview_rich(
                                &mut heading,
                                &mut paragraph,
                                &mut quote,
                                quote_depth,
                                &mut list_item,
                                &mut image,
                                &mut code,
                                &mut table,
                                &text,
                                inline.style(),
                                inline.link(),
                                false,
                            );
                        }
                    }
                }
                Event::FootnoteReference(text) => {
                    let mut style = inline.style();
                    style.superscript = true;
                    push_preview_footnote(
                        &mut heading,
                        &mut paragraph,
                        &mut quote,
                        quote_depth,
                        &mut list_item,
                        &mut table,
                        &text,
                        style,
                    );
                }
                Event::InlineMath(latex) => {
                    if let Some(draft) = &mut outline_current {
                        draft.push_math(&latex);
                    }
                    let authored = text
                        .get(source_range.clone())
                        .map_or_else(|| format!("${latex}$"), str::to_string);
                    push_preview_math(
                        &mut heading,
                        &mut paragraph,
                        &mut quote,
                        quote_depth,
                        &mut list_item,
                        &mut image,
                        &mut code,
                        &mut table,
                        MathSource {
                            latex: latex.to_string(),
                            authored,
                            style: MathLayoutStyle::Text,
                            delimiter: MathDelimiter::InlineDollar,
                            source_range,
                        },
                        inline.style(),
                        inline.link(),
                    );
                }
                Event::DisplayMath(latex) => {
                    if let Some(draft) = &mut outline_current {
                        draft.push_math(&latex);
                    }
                    let standalone = heading.is_none()
                        && list_item.is_none()
                        && image.is_none()
                        && code.is_none()
                        && table.is_none()
                        && quote_depth == 0
                        && paragraph.as_ref().is_some_and(|(paragraph, _)| {
                            paragraph.iter().all(|span| span.text.trim().is_empty())
                        });
                    if standalone {
                        paragraph.take();
                        let authored = text
                            .get(source_range.clone())
                            .map_or_else(|| format!("$${latex}$$"), str::to_string);
                        blocks.push(PreviewBlock::MathBlock {
                            latex: latex.to_string(),
                            authored,
                            delimiter: MathDelimiter::DisplayDollar,
                            error: validate_latex(&latex).err(),
                            source_range,
                            list_depth: 0,
                        });
                    } else {
                        let authored = text
                            .get(source_range.clone())
                            .map_or_else(|| format!("$${latex}$$"), str::to_string);
                        push_preview_math(
                            &mut heading,
                            &mut paragraph,
                            &mut quote,
                            quote_depth,
                            &mut list_item,
                            &mut image,
                            &mut code,
                            &mut table,
                            MathSource {
                                latex: latex.to_string(),
                                authored,
                                style: MathLayoutStyle::Display,
                                delimiter: MathDelimiter::DisplayDollar,
                                source_range,
                            },
                            inline.style(),
                            inline.link(),
                        );
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some(draft) = &mut outline_current {
                        draft.push_text(" ");
                    }
                    push_preview_rich(
                        &mut heading,
                        &mut paragraph,
                        &mut quote,
                        quote_depth,
                        &mut list_item,
                        &mut image,
                        &mut code,
                        &mut table,
                        "\n",
                        InlineStyle::default(),
                        None,
                        false,
                    );
                }
                _ => {}
            }
        }

        Self::recover_invalid_display_math(text, &mut blocks);

        // Blocks pushed at their End events arrive in event order, which for
        // container-nested constructs (a fenced code block inside a list item)
        // is the reverse of document order. A stable sort by source start
        // restores document order for every consumer — preview, Visual Edit,
        // export, and sync scroll alike. For documents without nesting the
        // stream is already ordered, so this is a no-op there.
        blocks.sort_by_key(|block| block.source_range().start);
        absorb_table_column_width_comments(text, &mut blocks, false);
        absorb_table_of_contents(&mut blocks);
        finalize_html_block_images(&mut blocks);
        uniquify_heading_anchors(&mut headings);

        (blocks, headings)
    }

    fn recover_invalid_display_math(text: &str, blocks: &mut [PreviewBlock]) {
        for block in blocks {
            if !matches!(block, PreviewBlock::Paragraph { .. }) {
                continue;
            }
            let source_range = block.source_range().clone();
            let Some(authored) = text.get(source_range.clone()) else {
                continue;
            };
            let authored_without_tail = authored.trim_end_matches(['\r', '\n']);
            let Some(payload) = authored_without_tail
                .strip_prefix("$$\r\n")
                .or_else(|| authored_without_tail.strip_prefix("$$\n"))
            else {
                continue;
            };
            let Some(latex) = payload
                .strip_suffix("\r\n$$")
                .or_else(|| payload.strip_suffix("\n$$"))
            else {
                continue;
            };
            *block = PreviewBlock::MathBlock {
                latex: latex.to_string(),
                authored: authored.to_string(),
                delimiter: MathDelimiter::DisplayDollar,
                error: validate_latex(latex).err(),
                source_range,
                list_depth: 0,
            };
        }
    }

    pub fn footnotes(&self) -> Vec<Footnote> {
        let mut references: HashMap<String, usize> = HashMap::new();
        let mut definitions = Vec::new();
        let mut current_definition: Option<(String, String)> = None;

        for event in Parser::new_ext(self.body_text(), markdown_options())
            .with_punctuation_adjacent_bold(self.punctuation_adjacent_bold)
        {
            match event {
                Event::FootnoteReference(label) => {
                    *references.entry(label.to_string()).or_insert(0) += 1;
                }
                Event::Start(Tag::FootnoteDefinition(label)) => {
                    current_definition = Some((label.to_string(), String::new()));
                }
                Event::End(TagEnd::FootnoteDefinition) => {
                    if let Some((label, text)) = current_definition.take() {
                        definitions.push((label, clean_preview_text(&text)));
                    }
                }
                Event::Text(text)
                | Event::Code(text)
                | Event::Html(text)
                | Event::InlineHtml(text) => {
                    if let Some((_, definition)) = current_definition.as_mut() {
                        definition.push_str(&text);
                    }
                }
                Event::InlineMath(text) | Event::DisplayMath(text) => {
                    if let Some((_, definition)) = current_definition.as_mut() {
                        definition.push('$');
                        definition.push_str(&text);
                        definition.push('$');
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some((_, definition)) = current_definition.as_mut() {
                        definition.push('\n');
                    }
                }
                _ => {}
            }
        }

        definitions
            .into_iter()
            .map(|(label, text)| Footnote {
                references: references.get(&label).copied().unwrap_or(0),
                label,
                text,
            })
            .collect()
    }

    pub fn math_expressions(&self) -> Vec<MathExpression> {
        Parser::new_ext(self.body_text(), markdown_options())
            .filter_map(|event| match event {
                Event::InlineMath(latex) => {
                    let latex = latex.trim().to_string();
                    Some(MathExpression {
                        error: validate_latex(&latex).err(),
                        latex,
                        display: false,
                    })
                }
                Event::DisplayMath(latex) => {
                    let latex = latex.trim().to_string();
                    Some(MathExpression {
                        error: validate_latex(&latex).err(),
                        latex,
                        display: true,
                    })
                }
                _ => None,
            })
            .collect()
    }

    pub fn outline(&self) -> Vec<Heading> {
        if let Some(cached) = self.cached_outline.borrow().as_ref()
            && cached.version == self.text_version
        {
            return cached.value.clone();
        }

        // Reached only when the outline is needed but the (much heavier) preview
        // derive did not run this version — e.g. Edit mode with the outline
        // panel open. A heading-only pass is far cheaper than the full derive.
        let headings = self.compute_outline_only();
        let version = self.text_version;
        *self.cached_outline.borrow_mut() = Some(Cached {
            version,
            value: headings.clone(),
        });
        headings
    }

    /// Heading-only pulldown pass. Kept byte-identical to the outline produced
    /// as a side effect of [`Self::derive_preview_and_outline`]; the two paths are asserted
    /// equal by a unit test so either can populate `cached_outline`.
    fn compute_outline_only(&self) -> Vec<Heading> {
        let (body, body_offset) = self.body_text_and_offset();
        let mut headings = Vec::new();
        let mut current = None::<OutlineHeadingDraft>;

        for (event, range) in Parser::new_ext(body, markdown_options())
            .with_punctuation_adjacent_bold(self.punctuation_adjacent_bold)
            .into_offset_iter()
        {
            match event {
                Event::Start(Tag::Heading { level, id, .. }) => {
                    current = Some(OutlineHeadingDraft::new(
                        heading_level_to_u8(level),
                        body_offset + range.start,
                        id.as_deref(),
                    ));
                }
                Event::Text(text) | Event::Code(text) => {
                    if let Some(draft) = &mut current {
                        draft.push_text(&text);
                    }
                }
                Event::InlineMath(latex) | Event::DisplayMath(latex) => {
                    if let Some(draft) = &mut current {
                        draft.push_math(&latex);
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some(draft) = &mut current {
                        draft.push_text(" ");
                    }
                }
                Event::End(TagEnd::Heading(_)) => {
                    if let Some(draft) = current.take() {
                        headings.push(draft.finish());
                    }
                }
                _ => {}
            }
        }
        uniquify_heading_anchors(&mut headings);
        headings
    }

    pub fn current_heading_index(&self, offset: usize) -> Option<usize> {
        self.outline()
            .iter()
            .enumerate()
            .take_while(|(_, heading)| heading.offset <= offset)
            .map(|(index, _)| index)
            .last()
    }

    pub fn heading_offset_for_anchor(&self, anchor: &str) -> Option<usize> {
        let needle = anchor.trim();
        if needle.is_empty() {
            return None;
        }
        self.outline()
            .into_iter()
            .find(|heading| heading.anchor == needle)
            .map(|heading| heading.offset)
    }

    /// Definition body for a footnote label, if the document defines one.
    pub fn footnote_definition_text(&self, label: &str) -> Option<String> {
        let needle = label.trim().to_lowercase();
        if needle.is_empty() {
            return None;
        }
        self.footnotes()
            .into_iter()
            .find(|note| note.label.to_lowercase() == needle)
            .map(|note| note.text)
    }

    pub fn search(&self, needle: &str) -> Vec<SearchMatch> {
        self.find_matches(&SearchOptions::literal(needle))
            .unwrap_or_default()
            .into_iter()
            .map(|found| SearchMatch {
                line: found.line,
                column: found.column,
                snippet: found.snippet,
            })
            .collect()
    }

    pub fn find_matches(
        &self,
        options: &SearchOptions,
    ) -> Result<Vec<SearchMatchRange>, SearchError> {
        if options.query.is_empty() {
            return Ok(Vec::new());
        }

        let ranges = SearchPattern::compile(options)?.find_ranges(&self.text);
        let line_ends: Vec<_> = self
            .text
            .match_indices('\n')
            .map(|(offset, _)| offset)
            .chain(std::iter::once(self.text.len()))
            .collect();
        let mut offset = 0;
        let mut line = 1;
        let mut column = 1;
        let mut line_start = 0;
        Ok(ranges
            .into_iter()
            .map(|range| {
                // Matches are ordered. Advance character/line metadata once over
                // the source instead of rescanning its prefix for every match.
                for (relative, ch) in self.text[offset..range.start].char_indices() {
                    if ch == '\n' {
                        line += 1;
                        column = 1;
                        line_start = offset + relative + 1;
                    } else {
                        column += 1;
                    }
                }
                offset = range.start;
                let line_end = line_ends[line - 1];
                let mut start = range.start.saturating_sub(120).max(line_start);
                let mut end = range.end.saturating_add(120).min(line_end);
                // A huge regex match must not turn its entire source line into
                // a retained snippet for every result.
                end = end.min(start.saturating_add(240));
                while !self.text.is_char_boundary(start) {
                    start += 1;
                }
                while !self.text.is_char_boundary(end) {
                    end -= 1;
                }
                let mut snippet = self.text[start..end].trim().to_string();
                if start > line_start {
                    snippet.insert(0, '…');
                }
                if end < line_end {
                    snippet.push('…');
                }
                SearchMatchRange {
                    range,
                    line,
                    column,
                    snippet,
                }
            })
            .collect())
    }

    pub fn find_next_match(
        &self,
        options: &SearchOptions,
        after: usize,
        wrap: bool,
    ) -> Result<Option<SearchMatchRange>, SearchError> {
        let matches = self.find_matches(options)?;
        let next = matches
            .iter()
            .find(|found| found.range.start >= after)
            .cloned()
            .or_else(|| wrap.then(|| matches.first().cloned()).flatten());
        Ok(next)
    }

    pub fn find_previous_match(
        &self,
        options: &SearchOptions,
        before: usize,
        wrap: bool,
    ) -> Result<Option<SearchMatchRange>, SearchError> {
        let matches = self.find_matches(options)?;
        let previous = matches
            .iter()
            .rev()
            .find(|found| found.range.end <= before)
            .cloned()
            .or_else(|| wrap.then(|| matches.last().cloned()).flatten());
        Ok(previous)
    }

    pub fn replace_current_match(
        &mut self,
        range: Range<usize>,
        options: &SearchOptions,
        replacement: &str,
    ) -> Result<ReplaceResult, SearchError> {
        let matches = self.find_matches(options)?;
        if !matches.iter().any(|found| found.range == range) {
            return Ok(ReplaceResult {
                replacements: 0,
                selected_range: None,
            });
        }

        let replacement_text = if options.regex {
            let regex = RegexBuilder::new(&options.query)
                .case_insensitive(!options.case_sensitive)
                .build()
                .map_err(|err| SearchError {
                    message: err.to_string(),
                })?;
            let captures = regex
                .captures_iter(&self.text)
                .find(|captures| captures.get(0).is_some_and(|found| found.range() == range))
                .expect("current replacement range was validated against the same regex");
            let mut replacement_text = String::new();
            captures.expand(replacement, &mut replacement_text);
            replacement_text
        } else {
            replacement.to_string()
        };
        let selected_range = range.start..range.start + replacement_text.len();
        self.apply_current_range(MutationOrigin::SearchReplace, range, &replacement_text);

        Ok(ReplaceResult {
            replacements: 1,
            selected_range: Some(selected_range),
        })
    }

    pub fn replace_all_matches(
        &mut self,
        options: &SearchOptions,
        replacement: &str,
    ) -> Result<ReplaceResult, SearchError> {
        if options.query.is_empty() {
            return Ok(ReplaceResult {
                replacements: 0,
                selected_range: None,
            });
        }

        let pattern = if options.regex {
            options.query.clone()
        } else {
            regex::escape(&options.query)
        };
        let regex = RegexBuilder::new(&pattern)
            .case_insensitive(!options.case_sensitive)
            .build()
            .map_err(|err| SearchError {
                message: err.to_string(),
            })?;
        let replacements = regex.find_iter(&self.text).count();
        if replacements == 0 {
            return Ok(ReplaceResult {
                replacements: 0,
                selected_range: None,
            });
        }

        let text = if options.regex {
            regex.replace_all(&self.text, replacement).to_string()
        } else {
            regex
                .replace_all(&self.text, regex::NoExpand(replacement))
                .to_string()
        };
        let mutation = self.prepare_whole_mutation(MutationOrigin::SearchReplaceAll, text);
        self.apply_checked_mutation(mutation)
            .expect("search replace-all mutation is derived from the current document");

        Ok(ReplaceResult {
            replacements,
            selected_range: None,
        })
    }

    #[cfg(test)]
    fn search_match_for_range(&self, range: Range<usize>) -> SearchMatchRange {
        let (line, column) = line_column_at(&self.text, range.start);
        SearchMatchRange {
            range,
            line,
            column,
            snippet: line_snippet_at(&self.text, line),
        }
    }

    pub fn autosave(&mut self, recovery_dir: impl AsRef<Path>) -> io::Result<AutosaveOutcome> {
        if !self.dirty {
            return Ok(AutosaveOutcome::NoChanges);
        }

        if let Some(path) = self.path.clone() {
            self.save()?;
            Ok(AutosaveOutcome::SavedFile(path))
        } else {
            let path = self.save_recovery_copy(recovery_dir)?;
            Ok(AutosaveOutcome::SavedRecovery(path))
        }
    }

    pub fn save_recovery_copy(&self, dir: impl AsRef<Path>) -> io::Result<PathBuf> {
        let dir = dir.as_ref();
        fs::create_dir_all(dir)?;
        let path = recovery_file_path(dir, self.path.as_deref());
        let original_path = self
            .path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        let payload = format!(
            "markion-recovery-v1\npath:{original_path}\n---\n{}",
            self.text
        );
        atomic_write(&path, payload.as_bytes())?;
        Ok(path)
    }

    pub fn save_recovery_copy_with_id(
        &self,
        dir: impl AsRef<Path>,
        recovery_id: u64,
    ) -> io::Result<PathBuf> {
        write_recovery_copy(
            dir.as_ref(),
            recovery_id,
            self.path.as_deref(),
            self.disk_identity.as_ref(),
            &self.text,
        )
    }

    /// Byte/char/word/line counters only. Unlike [`Self::stats`] this never
    /// parses Markdown for headings, so it is safe on the per-keystroke render
    /// path (the status bar) in Edit mode, where the outline cache is cold.
    pub fn basic_stats(&self) -> DocumentBasicStats {
        if let Some(cached) = self.cached_basic_stats.borrow().as_ref()
            && cached.version == self.text_version
        {
            return cached.value;
        }

        let stats = DocumentBasicStats {
            bytes: self.text.len(),
            chars: self.text.chars().count(),
            words: self.text.split_whitespace().count(),
            lines: self.text.lines().count().max(1),
        };
        let version = self.text_version;
        *self.cached_basic_stats.borrow_mut() = Some(Cached {
            version,
            value: stats,
        });
        stats
    }

    pub fn stats(&self) -> DocumentStats {
        if let Some(cached) = self.cached_stats.borrow().as_ref()
            && cached.version == self.text_version
        {
            return cached.value.clone();
        }

        let basic = self.basic_stats();
        let stats = DocumentStats {
            bytes: basic.bytes,
            chars: basic.chars,
            words: basic.words,
            lines: basic.lines,
            headings: self.outline().len(),
        };
        let version = self.text_version;
        *self.cached_stats.borrow_mut() = Some(Cached {
            version,
            value: stats.clone(),
        });
        stats
    }
}

/// Writes a recovery copy addressed by a caller-assigned stable ID.
/// Use [`write_recovery_snapshot`] when the caller does not already own an ID.
pub fn write_recovery_copy(
    dir: &Path,
    recovery_id: u64,
    original_path: Option<&Path>,
    identity: Option<&DiskIdentity>,
    text: &str,
) -> io::Result<PathBuf> {
    let path = stable_recovery_file_path(dir, original_path, recovery_id);
    atomic_write(&path, recovery_payload(original_path, identity, text))?;
    Ok(path)
}

/// Publishes a new recovery snapshot or updates one this tab already owns.
/// A new path is committed without replacing any retained recovery.
pub fn write_recovery_snapshot(
    dir: &Path,
    owned_path: Option<&Path>,
    original_path: Option<&Path>,
    identity: Option<&DiskIdentity>,
    text: &str,
) -> io::Result<PathBuf> {
    let payload = recovery_payload(original_path, identity, text);
    if let Some(path) = owned_path {
        atomic_write(path, &payload)?;
        return Ok(path.to_path_buf());
    }

    loop {
        let path = new_recovery_file_path(dir, original_path);
        match atomic_create(&path, payload.as_bytes()) {
            Ok(()) => return Ok(path),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
}

fn recovery_payload(
    original_path: Option<&Path>,
    identity: Option<&DiskIdentity>,
    text: &str,
) -> String {
    let original_path = original_path
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let (modified, len, digest) =
        identity.map_or((String::new(), String::new(), String::new()), |identity| {
            let modified = identity
                .modified
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis().to_string())
                .unwrap_or_default();
            (
                modified,
                identity.len.to_string(),
                identity.digest.to_string(),
            )
        });
    format!(
        "markion-recovery-v2\npath:{original_path}\ndisk-modified-ms:{modified}\ndisk-len:{len}\ndisk-digest:{digest}\n---\n{text}"
    )
}

fn sanitize_visual_field_replacement(
    source: &str,
    kind: VisualEditorFieldKind,
    field_range: &Range<usize>,
    replacement: &str,
) -> String {
    match kind {
        VisualEditorFieldKind::CodePayload
        | VisualEditorFieldKind::MathPayload
        | VisualEditorFieldKind::HtmlSource
        | VisualEditorFieldKind::FrontMatterSource
        | VisualEditorFieldKind::ImageSource => replacement.to_string(),
        // Every inserted line break must re-enter the indented code block, or
        // the following text would fall out of it into a paragraph.
        VisualEditorFieldKind::IndentedCodePayload => {
            let indent = indented_code_indent_unit(&source[field_range.clone()]);
            replacement
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', &format!("\n{indent}"))
        }
        // Every inserted line break inside a blockquote-nested fenced code
        // block must keep the blockquote prefix so the lines remain inside the
        // quote container.
        VisualEditorFieldKind::QuotedCodePayload { depth } => {
            let prefix = quoted_code_line_prefix(&source[field_range.clone()], depth);
            replacement
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', &format!("\n{prefix}"))
        }
        VisualEditorFieldKind::CodeInfo => replacement
            .chars()
            .filter(|ch| !ch.is_whitespace() && *ch != '`')
            .collect(),
        VisualEditorFieldKind::ImageAlt => {
            escape_unescaped_visual_terminators(&replacement.replace(['\r', '\n'], " "), |ch| {
                ch == ']'
            })
        }
        VisualEditorFieldKind::ImageDestination => {
            let normalized = replacement
                .chars()
                .filter_map(|ch| match ch {
                    '\r' | '\n' => None,
                    ch if ch.is_whitespace() => Some("%20".to_string()),
                    ch => Some(ch.to_string()),
                })
                .collect::<String>();
            escape_unescaped_visual_terminators(&normalized, |ch| ch == ')')
        }
        VisualEditorFieldKind::ImageTitle => {
            let delimiter = field_range
                .start
                .checked_sub(1)
                .and_then(|offset| source.as_bytes().get(offset))
                .copied()
                .unwrap_or(b'"') as char;
            escape_unescaped_visual_terminators(&replacement.replace(['\r', '\n'], " "), |ch| {
                ch == delimiter
            })
        }
        VisualEditorFieldKind::TableCell { .. } => {
            escape_unescaped_visual_terminators(&replacement.replace(['\r', '\n'], " "), |ch| {
                ch == '|'
            })
        }
    }
}

fn escape_unescaped_visual_terminators(
    input: &str,
    mut is_terminator: impl FnMut(char) -> bool,
) -> String {
    let mut output = String::with_capacity(input.len());
    let mut preceding_backslashes = 0usize;
    for ch in input.chars() {
        if ch == '\\' {
            output.push(ch);
            preceding_backslashes += 1;
            continue;
        }
        if is_terminator(ch) && preceding_backslashes.is_multiple_of(2) {
            output.push('\\');
        }
        output.push(ch);
        preceding_backslashes = 0;
    }
    output
}

pub fn default_recovery_dir() -> PathBuf {
    crate::paths::default_recovery_dir()
}

pub fn default_config_dir() -> PathBuf {
    crate::paths::default_config_dir()
}

pub fn default_preferences_path() -> PathBuf {
    crate::paths::default_preferences_path()
}

pub fn default_session_path() -> PathBuf {
    crate::paths::default_session_path()
}

pub fn default_git_sync_policy_path() -> PathBuf {
    crate::paths::default_git_sync_policy_path()
}

pub fn default_git_sync_data_dir() -> PathBuf {
    crate::paths::default_git_sync_data_dir()
}

pub fn default_themes_dir() -> PathBuf {
    crate::paths::default_themes_dir()
}

pub fn bundled_resource_path(relative: impl AsRef<Path>) -> Option<PathBuf> {
    crate::paths::bundled_resource_path(relative)
}

fn escape_html_text(text: &str) -> String {
    crate::escape::escape_html_text(text)
}

fn escape_html_attribute(text: &str) -> String {
    crate::escape::escape_html_attribute(text)
}

#[cfg(test)]
fn line_column_at(text: &str, offset: usize) -> (usize, usize) {
    crate::text_util::line_column_at(text, offset)
}

#[cfg(test)]
fn line_snippet_at(text: &str, line_number: usize) -> String {
    crate::text_util::line_snippet_at(text, line_number)
}

fn clamp_to_char_boundary(text: &str, index: usize) -> usize {
    crate::text_util::clamp_to_char_boundary(text, index)
}

fn clamp_range_to_char_boundaries(
    text: &str,
    range: std::ops::Range<usize>,
) -> std::ops::Range<usize> {
    crate::text_util::clamp_range_to_char_boundaries(text, range)
}

fn offset_with_delta(offset: usize, delta: isize) -> usize {
    crate::text_util::offset_with_delta(offset, delta)
}

fn emit_finished_paragraph(
    blocks: &mut Vec<PreviewBlock>,
    text: &str,
    spans: Vec<InlineSpan>,
    paragraph_range: Range<usize>,
    list_depth: usize,
) {
    if html_only_paragraph_source(&text[paragraph_range.clone()]) {
        push_html_block(blocks, text, paragraph_range, list_depth);
        return;
    }
    let rich = finish_rich_text(spans);
    if let Some(images) = standalone_inline_images(&rich) {
        for image in images {
            push_nonempty_block(
                blocks,
                PreviewBlock::Image {
                    alt: image.alt,
                    url: image.url,
                    title: image.title,
                    presentation: image.presentation,
                    source_range: image.source_range,
                    identity: image.identity,
                },
            );
        }
        return;
    }
    push_nonempty_block(
        blocks,
        PreviewBlock::Paragraph {
            text: rich,
            source_range: paragraph_range,
            list_depth,
        },
    );
}

fn absorb_table_column_width_comments(text: &str, blocks: &mut Vec<PreviewBlock>, quoted: bool) {
    let mut index = 0;
    while index < blocks.len() {
        if matches!(&blocks[index], PreviewBlock::BlockQuote { .. }) {
            if let PreviewBlock::BlockQuote { children, .. } = &mut blocks[index] {
                absorb_table_column_width_comments(text, children, true);
            }
            index += 1;
            continue;
        }
        let html_start = match &blocks[index] {
            PreviewBlock::Html {
                html,
                source_range,
                list_depth,
                ..
            } if parse_table_column_width_comment(html).is_some()
                && matches!(
                    blocks.get(index + 1),
                    Some(PreviewBlock::Table {
                        source_range: table_range,
                        list_depth: table_depth,
                        ..
                    }) if list_depth == table_depth
                        && (!quoted || quote_depth_before(text, source_range.start)
                            == quote_depth_before(text, table_range.start))
                        && text.get(source_range.end..table_range.start).is_some_and(|gap|
                            gap.bytes().all(|byte| byte.is_ascii_whitespace() || quoted && byte == b'>'))
                ) =>
            {
                Some(source_range.start)
            }
            _ => None,
        };
        if let Some(html_start) = html_start {
            if let PreviewBlock::Table { source_range, .. } = &mut blocks[index + 1] {
                source_range.start = html_start;
            }
            blocks.remove(index);
            continue;
        }
        index += 1;
    }
}

fn quote_depth_before(text: &str, start: usize) -> usize {
    let prefix = &text[..start];
    let line = prefix.rsplit_once('\n').map_or(prefix, |(_, line)| line);
    line.bytes().filter(|byte| *byte == b'>').count()
}

/// True when consecutive `Event::Html` ranges should become one preview
/// block. pulldown-cmark 0.13 omits `\r` from CRLF line ranges, leaving a
/// CR-only hole that is not a CommonMark block boundary. A `\n` in the gap
/// is a real line neither event owns (typically the blank line that ends a
/// type-6 HTML block).
fn html_preview_gap_should_merge(gap: &str) -> bool {
    if gap.is_empty() {
        return true;
    }
    if !gap.chars().all(|ch| ch.is_ascii_whitespace()) {
        return false;
    }
    !gap.contains('\n')
}

fn push_html_block(
    blocks: &mut Vec<PreviewBlock>,
    text: &str,
    source_range: Range<usize>,
    list_depth: usize,
) {
    if source_range.start >= source_range.end || source_range.end > text.len() {
        return;
    }
    if let Some(PreviewBlock::Html {
        html: existing_html,
        source_range: existing_range,
        ..
    }) = blocks.last_mut()
        && source_range.start >= existing_range.end
        && html_preview_gap_should_merge(&text[existing_range.end..source_range.start])
    {
        // Append the newly coalesced bytes instead of re-slicing the growing
        // block, and leave image descriptors to `finalize_html_block_images`:
        // deriving them here re-parsed the whole block once per coalesced
        // parser event.
        let previous_end = existing_range.end;
        let block_start = existing_range.start;
        existing_range.end = source_range.end;
        if previous_end >= block_start && existing_html.len() == previous_end - block_start {
            existing_html.push_str(&text[previous_end..source_range.end]);
        } else {
            // Keep the block text a faithful slice of the document even if some
            // other path left it out of sync with its range.
            *existing_html = text[block_start..source_range.end].to_string();
        }
        return;
    }

    blocks.push(PreviewBlock::Html {
        html: text[source_range.clone()].to_string(),
        source_range,
        images: Vec::new(),
        list_depth,
    });
}

/// Derive image descriptors for every HTML preview block, once per block.
///
/// Coalescing merges one parser event at a time, so deriving descriptors while
/// merging re-parsed the whole growing block per event: 4000 coalesced SVG
/// lines cost 27 s of UI-thread derivation. Doing it once here keeps the result
/// identical (descriptors of the final block text) at linear cost.
fn finalize_html_block_images(blocks: &mut [PreviewBlock]) {
    for block in blocks {
        match block {
            PreviewBlock::Html { html, images, .. } => {
                *images = html_image_descriptors(html);
            }
            PreviewBlock::BlockQuote { children, .. } => finalize_html_block_images(children),
            _ => {}
        }
    }
}

fn html_only_paragraph_source(source: &str) -> bool {
    let mut index = 0;
    let mut depth = 0usize;
    let mut saw_tag = false;
    let mut needs_block_renderer = false;
    let mut has_visible_text = false;

    while index < source.len() {
        if source[index..].starts_with('<') {
            let Some(tag_end) = html_tag_end(source, index) else {
                return false;
            };
            let tag = &source[index..tag_end];
            let Some(parsed) = HtmlOnlyTag::parse(tag) else {
                return false;
            };
            saw_tag = true;
            match parse::parse_inline_html_style_tag(tag) {
                // Authored `<br>` breaks paint their own lines; a run of only
                // breaks must keep the paragraph path that renders them.
                Some(parse::InlineHtmlStyleTag::LineBreak) => has_visible_text = true,
                None => needs_block_renderer = true,
                Some(_) => {}
            }
            if parsed.closing {
                depth = depth.saturating_sub(1);
            } else if !parsed.self_closing {
                depth += 1;
            }
            index = tag_end;
            continue;
        }

        let next_tag = source[index..]
            .find('<')
            .map_or(source.len(), |relative| index + relative);
        if !source[index..next_tag].trim().is_empty() {
            if depth == 0 {
                return false;
            }
            has_visible_text = true;
        }
        index = next_tag;
    }

    // Content-free tag runs (`<a id="…"></a>`, `<b></b>`) carry nothing the
    // inline-styling path can render; without the block renderer their bytes
    // would drop into an unsupported source island. Text inside style tags
    // keeps the ordinary styled-paragraph path.
    saw_tag && (needs_block_renderer || !has_visible_text)
}

fn html_tag_end(source: &str, start: usize) -> Option<usize> {
    let mut quote = None;
    for (relative, ch) in source[start..].char_indices() {
        match (quote, ch) {
            (Some(active), current) if current == active => quote = None,
            (None, '"' | '\'') => quote = Some(ch),
            (None, '>') => return Some(start + relative + ch.len_utf8()),
            _ => {}
        }
    }
    None
}

struct HtmlOnlyTag {
    closing: bool,
    self_closing: bool,
}

impl HtmlOnlyTag {
    fn parse(tag: &str) -> Option<Self> {
        let inner = tag.strip_prefix('<')?.strip_suffix('>')?.trim();
        if inner.starts_with('!') || inner.starts_with('?') {
            return Some(Self {
                closing: false,
                self_closing: true,
            });
        }

        let closing = inner.starts_with('/');
        let body = inner.trim_start_matches('/').trim_start();
        let name = body
            .split(|ch: char| ch.is_whitespace() || ch == '/')
            .next()?
            .to_ascii_lowercase();
        if name.is_empty()
            || !name
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphabetic())
        {
            return None;
        }

        Some(Self {
            closing,
            self_closing: body.trim_end().ends_with('/') || html_void_tag(&name),
        })
    }
}

fn html_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

pub fn title_from_path(path: Option<&Path>) -> CowStr<'static> {
    path.and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled.md")
        .to_string()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_41_html_paste_keeps_literal_prose_in_preview_and_export() {
        let markdown = markion_html_import::html_to_markdown(
            "<p><span>1</span><span>. Groceries</span></p><p>Use &amp;copy;, ~~draft~~ and x^2^.</p><p><s>done</s> and <sup>3</sup></p>",
        );
        let document = MarkdownDocument::from_text(markdown);
        let blocks = document.preview_blocks();
        let [
            PreviewBlock::Paragraph { text: first, .. },
            PreviewBlock::Paragraph { text: second, .. },
            PreviewBlock::Paragraph { text: styled, .. },
        ] = blocks.as_slice()
        else {
            panic!("expected three paragraphs, got {blocks:?}");
        };
        assert_eq!(first.text, "1. Groceries");
        assert_eq!(second.text, "Use &copy;, ~~draft~~ and x^2^.");
        assert!(
            second
                .spans
                .iter()
                .all(|span| span.style == InlineStyle::default())
        );
        assert!(
            styled
                .spans
                .iter()
                .any(|span| span.text == "done" && span.style.strikethrough)
        );
        assert!(
            styled
                .spans
                .iter()
                .any(|span| span.text == "3" && span.style.superscript)
        );
        let html = document.render_html_fragment();
        assert!(html.contains("<p>1. Groceries</p>"));
        assert!(html.contains("Use &amp;copy;, &#126;&#126;draft&#126;&#126; and x&#94;2&#94;."));
        assert!(html.contains("<del>done</del> and <sup>3</sup>"));
    }

    #[test]
    fn html_only_paragraph_source_covers_content_free_tag_runs() {
        for source in [
            "<a id=\"english\"></a>\n",
            "<a name='x'></a>",
            "<b></b>",
            "<span class=\"x\"> </span>",
            "<em><strong></strong></em>",
        ] {
            assert!(
                html_only_paragraph_source(source),
                "{source:?} should route to the HTML block renderer"
            );
        }
        // Visible text keeps the ordinary styled-paragraph path, whether the
        // tags are style elements or block containers.
        for source in [
            "<b>bold</b>\n",
            "<a href=\"https://example.com\">label</a>",
            "plain text <b></b>",
        ] {
            assert!(
                !html_only_paragraph_source(source),
                "{source:?} must stay an inline-styled paragraph"
            );
        }

        let doc = MarkdownDocument::from_text("<a id=\"english\"></a>\n\n## English\n");
        assert!(matches!(
            &doc.preview_blocks()[..],
            [
                crate::PreviewBlock::Html { .. },
                crate::PreviewBlock::Heading { .. }
            ]
        ));
    }

    #[test]
    fn rewrite_image_destinations_splices_once_and_preserves_plain_links() {
        let mut doc = MarkdownDocument::from_text(
            "![icon](../../shared/logo.png)\n[site](../../shared/logo.png)\n<img src=\"C:/pictures/banner.png\" alt=\"b\">\n![titled](../../shared/logo.png \"Caption\")\n![keep](my-note.assets/ok.png)\n",
        );
        let version = doc.version();
        let rewrites = vec![
            (
                "../../shared/logo.png".to_string(),
                "my-note.assets/logo-1.png".to_string(),
            ),
            (
                "C:/pictures/banner.png".to_string(),
                "my-note.assets/banner-1.png".to_string(),
            ),
        ];

        let count = doc.rewrite_image_destinations(&rewrites);

        assert_eq!(count, 3);
        assert_eq!(doc.version(), version + 1);
        assert!(doc.text().contains("![icon](my-note.assets/logo-1.png)"));
        assert!(
            doc.text()
                .contains("![titled](my-note.assets/logo-1.png \"Caption\")")
        );
        assert!(doc.text().contains("src=\"my-note.assets/banner-1.png\""));
        assert!(doc.text().contains("![keep](my-note.assets/ok.png)"));
        // A plain link sharing the destination is not an image destination.
        assert!(doc.text().contains("[site](../../shared/logo.png)"));
    }

    #[test]
    fn rewrite_image_destinations_returns_zero_without_matches() {
        let mut doc = MarkdownDocument::from_text("![x](a.png)");
        let version = doc.version();
        let rewrites = vec![("missing.png".to_string(), "b.png".to_string())];

        assert_eq!(doc.rewrite_image_destinations(&rewrites), 0);
        assert_eq!(doc.version(), version);
        assert_eq!(doc.text(), "![x](a.png)");
    }

    #[test]
    fn rewrite_image_destinations_matches_windows_backslash_destinations() {
        // Backslashes before non-punctuation stay literal in pulldown's parsed
        // destination; the rewrite must still find and replace the raw span.
        let mut doc = MarkdownDocument::from_text("![封面](..\\shared\\图片.png) ![next](a.png)\n");
        let rewrites = vec![
            (
                "..\\shared\\图片.png".to_string(),
                "note.assets/cover-1.png".to_string(),
            ),
            ("a.png".to_string(), "note.assets/a-1.png".to_string()),
        ];

        assert_eq!(doc.rewrite_image_destinations(&rewrites), 2);
        assert!(doc.text().contains("![封面](note.assets/cover-1.png)"));
        assert!(doc.text().contains("![next](note.assets/a-1.png)"));
    }

    #[test]
    fn rewrite_image_destinations_matches_html_entities_in_src() {
        let mut doc = MarkdownDocument::from_text(r#"<img src="shared/a&amp;b.png" alt="x">"#);
        let rewrites = vec![(
            "shared/a&b.png".to_string(),
            "note.assets/ab-1.png".to_string(),
        )];

        assert_eq!(doc.rewrite_image_destinations(&rewrites), 1);
        assert!(doc.text().contains(r#"src="note.assets/ab-1.png""#));
    }

    #[test]
    fn renders_common_markdown_to_html() {
        let doc = MarkdownDocument::from_text(
            "# Hello\n\n- [x] shipped\n\n| A | B |\n|---|---|\n| 1 | 2 |",
        );
        let html = doc.render_html_fragment();

        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("checkbox"));
        assert!(html.contains("<table>"));
    }

    #[test]
    fn preview_keeps_raw_html_blocks_for_rendering() {
        let doc = MarkdownDocument::from_text(
            r#"<p align="center">
  <img src="assets/markion-logo.svg" alt="Markion logo" width="128" height="128">
</p>

# Markion"#,
        );
        let blocks = doc.preview_blocks();

        assert!(
            matches!(
                blocks.first(),
                Some(PreviewBlock::Html { html, .. })
                    if html.contains("assets/markion-logo.svg")
            ),
            "raw HTML blocks should reach the rendered preview instead of disappearing"
        );
        assert!(matches!(blocks.get(1), Some(PreviewBlock::Heading { .. })));
    }

    #[test]
    fn html_raw_text_only_ends_at_a_matching_close() {
        let visible = html_preview_parts("<p>ok</p>");
        for body in [
            "<script>alert(1)</script>",
            "<style>body { color: red; }</style>",
            "<SCRIPT>alert(1)</SCRIPT>",
            r#"<script type="text/javascript">const x = 1;</script>"#,
            r#"<script>if (a < b) { console.log("<img src='x.png'>"); }</script>"#,
            "<script data-a='</script>'>x</script-more><b>y</script >",
            "<style>\n</stylefoo><img src='bad'>\n</StYle>",
            "<script>\"</script\"<strong>hidden</script>",
        ] {
            let html = format!("{body}<p>ok</p>");
            assert_eq!(html_preview_parts(&html), visible, "{html}");
            assert_eq!(html_preview_plain_text(&html), "ok");
            assert!(html_image_descriptors(&html).is_empty());
        }
        for html in [
            "<script>alert(1)",
            "<style>body { color: red;",
            "<script>x</scripted>y",
        ] {
            assert!(html_preview_parts(html).is_empty(), "{html}");
        }
        assert_eq!(html_preview_plain_text("a<script>x</script>b"), "ab");
        assert_eq!(
            html_preview_plain_text("<script-extra>ok</script-extra>"),
            "ok"
        );
        assert_eq!(
            html_preview_plain_text(r#"<p title="<script>">ok</p>"#),
            "ok"
        );
        assert_eq!(
            html_image_descriptors("<script>bad</script><img src='good'>").len(),
            1
        );
    }

    #[test]
    fn html_raw_text_is_inert_during_table_discovery_and_cell_parsing() {
        let html = concat!(
            "<script><table><tr><td>fake</td></tr></table></script>",
            "<table><tr><td>a<style></td><img src='bad'></style>b</td>",
            "<td><script></table></script>c</td></tr></table>",
            "<p>after</p>"
        );
        let parts = html_preview_parts(html);
        let [
            HtmlPreviewPart::Table { grid },
            HtmlPreviewPart::Text { text, .. },
        ] = &parts[..]
        else {
            panic!("expected a single visible grid and paragraph, got {parts:?}");
        };
        assert_eq!(grid.rows.len(), 1);
        assert_eq!(grid.rows[0].len(), 2);
        assert_eq!(grid.rows[0][0].content.text, "ab");
        assert_eq!(grid.rows[0][1].content.text, "c");
        assert_eq!(text.text, "after");
        assert!(html_image_descriptors(html).is_empty());
    }

    #[test]
    fn html_raw_text_buffer_preserves_ordinary_clipboard_rows_and_code() {
        let table = MarkdownDocument::from_text("<table>\n<tr><td>cell</td></tr>\n</table>\n");
        assert_eq!(table.plain_text_preview(), "cell");
        let code = MarkdownDocument::from_text("`<script>example</script>`");
        assert_eq!(code.plain_text_preview(), "<script>example</script>");
    }

    #[test]
    fn html_raw_text_stays_in_source_and_out_of_derived_exports() {
        let source = concat!(
            "<script>\nsecretJS <img src='ghost.png'>\n</script>\n\n",
            "<style>\nsecretCSS\n</style>\n\n<p>visible</p>\n"
        );
        let doc = MarkdownDocument::from_text(source);
        let preview = doc.preview_blocks_shared();
        let visual = doc.visual_blocks_shared();
        assert!(visual.iter().any(|block| matches!(&block.kind,
            VisualBlockKind::Html { html, images, .. }
            if html.contains("secretJS") && images.is_empty() && html_preview_parts(html).is_empty()
        ) && matches!(
            block.editor,
            Some(VisualBlockEditor::Html { .. })
        )));
        let bytes =
            export::build_docx_bytes(&doc, &DocxExportOptions::default(), &HashMap::new()).unwrap();
        let xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        let pdf = export::build_pdf_ir(&doc, &PdfExportOptions::default(), None, &HashMap::new());
        for rendered in [
            doc.plain_text_preview(),
            doc.render_latex_body(),
            xml,
            format!("{:?}", pdf.blocks),
        ] {
            assert!(rendered.contains("visible"), "{rendered}");
            for hidden in ["secretJS", "secretCSS", "ghost.png"] {
                assert!(!rendered.contains(hidden), "{rendered}");
            }
        }
        assert_eq!(doc.text(), source);
        assert!(std::sync::Arc::ptr_eq(
            &preview,
            &doc.preview_blocks_shared()
        ));
        assert!(std::sync::Arc::ptr_eq(&visual, &doc.visual_blocks_shared()));
    }

    #[test]
    fn html_preview_parts_render_common_readme_html() {
        let html = r#"<p align="center">
  <img src="assets/markion-logo.svg" alt="Markion logo" width="128" height="128">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>"#;
        let parts = html_preview_parts(html);

        assert!(matches!(
            &parts[0],
            HtmlPreviewPart::Image {
                url,
                alt,
                centered,
                width,
                height,
                ..
            } if url == "assets/markion-logo.svg"
                && alt == "Markion logo"
                && *centered
                && *width == Some(HtmlImgLength::Px(128))
                && *height == Some(HtmlImgLength::Px(128))
        ));
        let HtmlPreviewPart::Text { text, centered, .. } = &parts[1] else {
            panic!("expected text part");
        };
        assert!(*centered);
        assert_eq!(text.text, "English · 简体中文");
        assert!(
            text.spans
                .iter()
                .any(|span| span.text == "English" && span.style.bold)
        );
        assert!(
            text.spans
                .iter()
                .any(|span| span.text == "简体中文"
                    && span.link.as_deref() == Some("README.zh-CN.md"))
        );
    }

    fn cover_sheet_html_table(line_ending: &str) -> String {
        [
            "<table>",
            "<tr><th rowspan=\"5\"></th><th colspan=\"3\"></th><th></th></tr>",
            "<tr><td colspan=\"3\">瀚博载天VA16 AIGC大模型训推一体加速卡</td><td rowspan=\"4\"></td></tr>",
            "<tr><td colspan=\"3\">测试报告</td></tr>",
            "<tr><td>文档版本</td><td colspan=\"2\">01</td></tr>",
            "<tr><td>发布日期</td><td colspan=\"2\">2026-08-10</td></tr>",
            "<tr><td colspan=\"5\"></td></tr>",
            "<tr><td></td><td colspan=\"2\"></td><td></td><td></td></tr>",
            "</table>",
        ]
        .join(line_ending)
    }

    fn assert_cover_sheet_is_one_html_table(source: &str) {
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        let html_blocks: Vec<_> = blocks
            .iter()
            .filter_map(|block| match block {
                PreviewBlock::Html {
                    html, source_range, ..
                } => Some((html, source_range)),
                _ => None,
            })
            .collect();
        assert_eq!(
            html_blocks.len(),
            1,
            "expected one HTML preview block, got {} from {blocks:?}",
            html_blocks.len()
        );
        let (html, source_range) = html_blocks[0];
        assert!(
            source[source_range.clone()].contains("<table")
                && source[source_range.clone()].contains("</table>"),
            "source_range must cover the table, got {:?}",
            &source[source_range.clone()]
        );
        assert_eq!(html, &source[source_range.clone()]);

        let parts = html_preview_parts(html);
        let HtmlPreviewPart::Table { grid } = &parts[0] else {
            panic!("expected a table part, got {parts:?}");
        };
        assert_eq!(grid.columns, 5);
        let version = grid
            .rows
            .iter()
            .flat_map(|row| row.iter())
            .find(|cell| !cell.is_spacer && cell.content.text == "文档版本")
            .expect("文档版本 cell");
        let value = grid
            .rows
            .iter()
            .flat_map(|row| row.iter())
            .find(|cell| !cell.is_spacer && cell.content.text == "01")
            .expect("01 cell");
        assert_eq!(
            version.colspan, 1,
            "文档版本 stays a single column, not concatenated with 01"
        );
        assert_eq!(value.colspan, 2);
        let version_row = grid
            .rows
            .iter()
            .position(|row| {
                row.iter()
                    .any(|cell| !cell.is_spacer && cell.content.text == "文档版本")
            })
            .expect("文档版本 row");
        let value_row = grid
            .rows
            .iter()
            .position(|row| {
                row.iter()
                    .any(|cell| !cell.is_spacer && cell.content.text == "01")
            })
            .expect("01 row");
        assert_eq!(version_row, value_row);
        let version_col = grid.rows[version_row]
            .iter()
            .take_while(|cell| cell.content.text != "文档版本")
            .map(|cell| cell.colspan)
            .sum::<usize>();
        let value_col = grid.rows[value_row]
            .iter()
            .take_while(|cell| cell.content.text != "01")
            .map(|cell| cell.colspan)
            .sum::<usize>();
        assert_ne!(
            version_col, value_col,
            "文档版本 and 01 must occupy different columns"
        );
    }

    #[test]
    fn html_preview_gap_should_merge_crlf_hole_but_not_blank_line() {
        assert!(html_preview_gap_should_merge(""));
        assert!(html_preview_gap_should_merge("\r"));
        assert!(html_preview_gap_should_merge(" \t"));
        assert!(!html_preview_gap_should_merge("\n"));
        assert!(!html_preview_gap_should_merge("\n\n"));
        assert!(!html_preview_gap_should_merge("\r\n\r\n"));
        assert!(!html_preview_gap_should_merge("\n   \n"));
        assert!(!html_preview_gap_should_merge("not-whitespace"));
    }

    #[test]
    fn cover_sheet_html_table_stays_one_preview_block_on_lf_and_crlf() {
        let lf = cover_sheet_html_table("\n");
        let crlf = cover_sheet_html_table("\r\n");
        assert_cover_sheet_is_one_html_table(&lf);
        assert_cover_sheet_is_one_html_table(&crlf);
    }

    #[test]
    fn blank_line_keeps_two_html_preview_blocks_apart() {
        let doc = MarkdownDocument::from_text("<p>one</p>\n\n<p>two</p>");
        let html_blocks: Vec<_> = doc
            .preview_blocks()
            .into_iter()
            .filter_map(|block| match block {
                PreviewBlock::Html { html, .. } => Some(html),
                _ => None,
            })
            .collect();
        assert_eq!(html_blocks.len(), 2, "got {html_blocks:?}");
        assert!(html_blocks[0].contains("one"));
        assert!(html_blocks[1].contains("two"));
    }

    #[test]
    fn visual_edit_maps_crlf_cover_sheet_to_one_html_block() {
        let doc = MarkdownDocument::from_text(cover_sheet_html_table("\r\n"));
        let html_visual: Vec<_> = doc
            .visual_blocks()
            .into_iter()
            .filter(|block| matches!(block.kind, VisualBlockKind::Html { .. }))
            .collect();
        assert_eq!(
            html_visual.len(),
            1,
            "CRLF cover sheet must be one Visual Html block, got {:?}",
            html_visual
                .iter()
                .map(|block| match &block.kind {
                    VisualBlockKind::Html { html, .. } => html.chars().take(40).collect::<String>(),
                    _ => String::new(),
                })
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn visual_edit_renders_html_block_not_source_island() {
        let doc = MarkdownDocument::from_text("<p><strong>HTML</strong></p>\n\nText");
        let blocks = doc.visual_blocks();

        // Visual Edit renders HTML blocks through the shared HTML pipeline
        // and exposes a collapsible source payload instead of a whole-block
        // source island.
        let html_block = blocks
            .first()
            .expect("HTML block should be the first block");
        assert!(
            matches!(&html_block.kind, VisualBlockKind::Html { html, .. } if html.contains("HTML")),
            "expected Html kind, got {:?}",
            html_block.kind
        );
        assert!(
            matches!(html_block.editor, Some(VisualBlockEditor::Html { .. })),
            "rendered HTML block must expose a source payload editor"
        );
        assert!(
            html_block.source_island.is_none(),
            "rendered HTML block must not carry a source island"
        );
    }

    #[test]
    fn extracts_outline_with_stable_anchors() {
        let doc = MarkdownDocument::from_text("# One\n\n## Two Things!\n\n### Rust & GPUI");
        let outline = doc.outline();

        assert_eq!(outline[0].anchor, "one");
        assert_eq!(outline[1].anchor, "two-things");
        assert_eq!(outline[2].level, 3);
    }

    #[test]
    fn heading_anchors_prefer_authored_ids_uniquify_and_keep_cjk() {
        let doc = MarkdownDocument::from_text(
            "## Hello {#custom}\n\n## Hello\n\n## Hello\n\n## 中文标题\n\n#\n",
        );
        let outline = doc.outline();
        assert_eq!(outline[0].anchor, "custom");
        assert_eq!(outline[1].anchor, "hello");
        assert_eq!(outline[2].anchor, "hello-1");
        assert_eq!(outline[3].anchor, "中文标题");
        assert_eq!(outline[4].anchor, "section");
        assert_eq!(
            doc.heading_offset_for_anchor("custom"),
            Some(outline[0].offset)
        );
        assert_eq!(
            doc.heading_offset_for_anchor("hello-1"),
            Some(outline[2].offset)
        );
        assert_eq!(
            doc.heading_offset_for_anchor("中文标题"),
            Some(outline[3].offset)
        );
    }

    #[test]
    fn issue_43_generated_heading_anchors_resolve_to_their_own_offsets() {
        for source in [
            "# Milestone\n\n# Milestone\n\n# Milestone-1\n",
            "# Milestone-1\n\n# Milestone\n\n# Milestone\n",
            "# One {#checkpoint}\n\n# Two {#checkpoint}\n\n# Three {#checkpoint-1}\n",
        ] {
            let doc = MarkdownDocument::from_text(source);
            let outline = doc.outline();
            let anchors = outline
                .iter()
                .map(|heading| heading.anchor.as_str())
                .collect::<std::collections::HashSet<_>>();
            assert_eq!(
                anchors.len(),
                outline.len(),
                "duplicate anchors: {outline:?}"
            );
            for heading in outline {
                assert_eq!(
                    doc.heading_offset_for_anchor(&heading.anchor),
                    Some(heading.offset),
                    "anchor {:?} targeted the wrong heading in {source:?}",
                    heading.anchor
                );
            }
        }
    }

    #[test]
    fn issue_44_multiline_setext_headings_keep_word_separators() {
        let doc = MarkdownDocument::from_text(
            "Winter\nPlanning\n===============\n\nBudget\n*Review*\n---------------\n",
        );
        let outline_only = doc.outline();
        assert_eq!(outline_only[0].title, "Winter Planning");
        assert_eq!(outline_only[0].anchor, "winter-planning");
        assert_eq!(outline_only[1].title, "Budget Review");
        assert_eq!(outline_only[1].anchor, "budget-review");

        let headings = doc
            .preview_blocks()
            .into_iter()
            .filter_map(|block| match block {
                PreviewBlock::Heading { text, .. } => Some(text.text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(headings, ["Winter\nPlanning", "Budget\nReview"]);
        assert_eq!(doc.outline(), outline_only);
        assert!(doc.render_html_fragment().contains("Winter\nPlanning"));
        assert_eq!(doc.heading_offset_for_anchor("winter-planning"), Some(0));
        assert_eq!(
            doc.heading_offset_for_anchor("budget-review"),
            Some(outline_only[1].offset)
        );
    }

    #[test]
    fn toc_token_becomes_table_of_contents_and_keeps_source() {
        let source = "# Hello\n\n[TOC]\n\n## Nested\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        assert!(
            matches!(blocks[1], PreviewBlock::TableOfContents { .. }),
            "standalone [TOC] must become a table-of-contents widget, got {:?}",
            blocks[1]
        );
        assert_eq!(doc.text(), source);
        assert!(
            !blocks
                .iter()
                .any(|block| matches!(block, PreviewBlock::Paragraph { text, .. } if is_toc_marker_text(&text.text))),
            "TOC token must not remain a paragraph"
        );
    }

    fn is_toc_marker_text(text: &str) -> bool {
        text.trim().eq_ignore_ascii_case("[toc]")
    }

    #[test]
    fn list_item_toc_stays_ordinary_text() {
        let doc = MarkdownDocument::from_text("- [TOC]\n");
        let blocks = doc.preview_blocks();
        assert!(
            matches!(
                &blocks[0],
                PreviewBlock::ListItem { text, .. } if text.text == "[TOC]"
            ),
            "list-item [TOC] must stay a list item, got {:?}",
            blocks[0]
        );
    }

    #[test]
    fn quoted_toc_token_is_absorbed() {
        let doc = MarkdownDocument::from_text("> [toc]\n");
        let PreviewBlock::BlockQuote { children, .. } = &doc.preview_blocks()[0] else {
            panic!("expected quote, got {:?}", doc.preview_blocks());
        };
        assert!(
            matches!(children.as_slice(), [PreviewBlock::TableOfContents { .. }]),
            "quoted [TOC] must become a TOC widget, got {children:?}"
        );
    }

    #[test]
    fn footnote_reference_span_carries_label() {
        let doc = MarkdownDocument::from_text("See[^note].\n\n[^note]: body text\n");
        let PreviewBlock::Paragraph { text, .. } = &doc.preview_blocks()[0] else {
            panic!("expected paragraph, got {:?}", doc.preview_blocks());
        };
        assert!(
            text.spans
                .iter()
                .any(|span| span.footnote.as_deref() == Some("note")),
            "footnote reference must keep its label, got {:?}",
            text.spans
        );
        assert_eq!(
            doc.footnote_definition_text("note").as_deref(),
            Some("body text")
        );
        assert_eq!(doc.footnote_definition_text("missing"), None);
    }

    #[test]
    fn edits_at_utf8_boundaries() {
        let mut doc = MarkdownDocument::from_text("a文c");
        doc.insert(2, "字");
        doc.replace_range(1..4, "b");

        assert_eq!(doc.text(), "ab文c");
        assert!(doc.is_dirty());
    }

    #[test]
    fn checked_mutation_replaces_exact_range_once() {
        let mut doc = MarkdownDocument::from_text("prefix §1.1 suffix");
        let before = doc.version();
        let mutation = doc.prepare_range_mutation(
            MutationOrigin::PlatformTextInput,
            7.."prefix §1.1".len(),
            "§1.2",
        );
        let receipt = doc.apply_checked_mutation(mutation).unwrap();

        assert_eq!(doc.text(), "prefix §1.2 suffix");
        // Only the declared range changed: the prefix and suffix bytes are
        // preserved byte-for-byte by construction, never re-clamped.
        assert_eq!(&doc.text()[..7], "prefix ");
        assert_eq!(&doc.text()["prefix §1.2".len()..], " suffix");
        assert_eq!(receipt.before_version, before);
        assert_eq!(receipt.after_version, before + 1);
        assert_eq!(doc.version(), before + 1);
        assert_eq!(doc.mutation_journal_len(), 1);
        assert_eq!(
            doc.mutation_journal()[0].origin,
            MutationOrigin::PlatformTextInput
        );
        // The journal fingerprints only the touched slices, not the document.
        let entry = &doc.mutation_journal()[0];
        assert_eq!(entry.replaced_len, "§1.1".len());
        assert_eq!(entry.replacement_len, "§1.2".len());
    }

    /// Table-driven mutation contract (task 4.1): every origin performs the
    /// exact declared splice when current, and every rejection class leaves
    /// text, version, dirty flag, and journal-correlated state unchanged for
    /// every origin that could carry it.
    #[test]
    fn mutation_contract_table_covers_every_origin() {
        const RANGE_ORIGINS: &[MutationOrigin] = &[
            MutationOrigin::Trusted,
            MutationOrigin::PlatformTextInput,
            MutationOrigin::ImeComposition,
            MutationOrigin::StructuralEdit,
            MutationOrigin::MarkdownFormat,
            MutationOrigin::ExactBlockEdit,
            MutationOrigin::TableEdit,
            MutationOrigin::SearchReplace,
            MutationOrigin::SearchReplaceAll,
            MutationOrigin::Undo,
            MutationOrigin::Redo,
            MutationOrigin::ExternalReload,
            MutationOrigin::Recovery,
        ];

        for &origin in RANGE_ORIGINS {
            // Accepted exact splice: one version step, exact prefix/suffix.
            let base = "# §1.1\n\nbody";
            let mut doc = MarkdownDocument::from_text(base);
            let before = doc.version();
            let mutation = doc.prepare_range_mutation(origin, 2.."§1.1".len() + 2, "§9.9");
            let receipt = doc
                .apply_checked_mutation(mutation)
                .unwrap_or_else(|e| panic!("{origin:?} splice must be accepted: {e}"));
            assert_eq!(doc.text(), "# §9.9\n\nbody", "{origin:?}");
            assert_eq!(receipt.before_version, before, "{origin:?}");
            assert_eq!(receipt.after_version, before + 1, "{origin:?}");
            assert_eq!(doc.version(), before + 1, "{origin:?}");
            assert!(doc.is_dirty(), "{origin:?}");
            assert_eq!(doc.mutation_journal().last().unwrap().rejection, None);

            // Stale version: unchanged state for every origin.
            let mut doc = MarkdownDocument::from_text(base);
            let stale = doc.prepare_range_mutation(origin, 0..0, "x");
            doc.set_text("# moved on");
            let before = (doc.text().to_string(), doc.version(), doc.is_dirty());
            let journal_len = doc.mutation_journal_len();
            assert_eq!(
                doc.apply_checked_mutation(stale).unwrap_err().reason,
                MutationRejectionReason::StaleVersion,
                "{origin:?}"
            );
            assert_eq!(
                (doc.text().to_string(), doc.version(), doc.is_dirty()),
                before,
                "{origin:?}"
            );
            assert_eq!(doc.mutation_journal_len(), journal_len + 1, "{origin:?}");

            // Wrong document: unchanged state for every origin.
            let mut doc = MarkdownDocument::from_text(base);
            let other = MarkdownDocument::from_text("other");
            let wrong =
                CheckedMutation::range(other.instance_id(), doc.version(), origin, 0..0, "", "x");
            assert_eq!(
                doc.apply_checked_mutation(wrong).unwrap_err().reason,
                MutationRejectionReason::WrongDocument,
                "{origin:?}"
            );
            assert_eq!(doc.text(), base, "{origin:?}");
        }

        // Whole-document authorization matrix: only lifecycle origins may
        // replace the whole document; editing origins are rejected unchanged.
        for &(origin, authorized) in &[
            (MutationOrigin::Trusted, true),
            (MutationOrigin::PlatformTextInput, false),
            (MutationOrigin::ImeComposition, false),
            (MutationOrigin::StructuralEdit, false),
            (MutationOrigin::MarkdownFormat, false),
            (MutationOrigin::ExactBlockEdit, false),
            (MutationOrigin::TableEdit, false),
            (MutationOrigin::SearchReplace, false),
            (MutationOrigin::SearchReplaceAll, true),
            (MutationOrigin::Undo, true),
            (MutationOrigin::Redo, true),
            (MutationOrigin::ExternalReload, true),
            (MutationOrigin::Recovery, true),
        ] {
            let mut doc = MarkdownDocument::from_text("# §1.1\n");
            let before = (doc.text().to_string(), doc.version());
            let mutation = doc.prepare_whole_mutation(origin, "# replaced\n".to_string());
            let outcome = doc.apply_checked_mutation(mutation);
            assert_eq!(outcome.is_ok(), authorized, "{origin:?}");
            if authorized {
                assert_eq!(doc.text(), "# replaced\n", "{origin:?}");
                assert_eq!(doc.version(), before.1 + 1, "{origin:?}");
            } else {
                assert_eq!(
                    outcome.unwrap_err().reason,
                    MutationRejectionReason::UnauthorizedWholeDocument,
                    "{origin:?}"
                );
                assert_eq!(
                    (doc.text().to_string(), doc.version()),
                    before,
                    "{origin:?}"
                );
            }
        }
    }

    /// Task 3.4: a range edit on a large document must advance the version
    /// exactly once, must not parse or populate any derived Markdown cache at
    /// mutation time, and must fingerprint only the touched slices.
    #[test]
    fn large_document_range_edits_stay_lazy_and_single_step() {
        let mut section = String::new();
        for n in 1..=9 {
            section.push_str(&format!("# §1.{n}\n\nbody {n}\n\n"));
        }
        let base = section.repeat(220);
        let mut doc = MarkdownDocument::from_text(base.clone());
        let initial_version = doc.version();

        for i in 0..50usize {
            let end = doc.text().len();
            let mutation =
                doc.prepare_range_mutation(MutationOrigin::PlatformTextInput, end..end, "字");
            let receipt = doc.apply_checked_mutation(mutation).unwrap();
            assert_eq!(receipt.after_version, initial_version + 1 + i as u64);
            assert_eq!(receipt.changed, true);
            let entry = doc.mutation_journal().last().cloned().unwrap();
            assert_eq!(entry.replaced_len, 0);
            assert_eq!(entry.replacement_len, "字".len());
            assert!(entry.rejection.is_none());
        }

        // No derived state was computed or invalidated more than once per
        // edit: none of the caches is populated at all until a read happens.
        let breakdown = doc.memory_breakdown();
        for cache in ["preview_blocks", "visual_blocks", "outline", "stats"] {
            assert!(!breakdown.site(cache).unwrap().populated, "{cache}");
        }
        // The document grew by exactly the inserted bytes.
        assert_eq!(doc.text().len(), base.len() + 50 * "字".len());
    }

    /// Task 1.4 audit: production sources must submit canonical mutations
    /// through the checked boundary with an explicit origin. The trusted
    /// convenience mutators (`set_text`/`insert`/`replace_range`/
    /// `apply_external_reload`) are test/benchmark helpers only: this test
    /// scans every production line of `src/` for call sites on documents.
    #[test]
    fn production_code_cannot_bypass_checked_mutations() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders: Vec<String> = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(error) => panic!("cannot read {}: {error}", dir.display()),
            };
            for entry in entries {
                let path = entry.expect("directory entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(std::ffi::OsStr::to_str) != Some("rs") {
                    continue;
                }
                if path.file_name().and_then(std::ffi::OsStr::to_str) == Some("tests.rs") {
                    continue; // dedicated test module
                }
                let source = fs::read_to_string(&path).expect("utf-8 source file");
                // Inline `mod tests` blocks are test code; everything from
                // the first such declaration to the end of the file is
                // excluded from the production audit.
                let production = source.split("mod tests").next().unwrap_or("");
                for (index, line) in production.lines().enumerate() {
                    let trimmed = line.trim_start();
                    if trimmed.starts_with("//") || trimmed.starts_with("///") {
                        continue;
                    }
                    let convenience_call = trimmed.contains("document.set_text(")
                        || trimmed.contains("doc.set_text(")
                        || trimmed.contains("document.insert(")
                        || trimmed.contains("doc.insert(")
                        || trimmed.contains("document.replace_range(")
                        || trimmed.contains("doc.replace_range(")
                        || trimmed.contains(".apply_external_reload(");
                    if convenience_call {
                        offenders.push(format!("{}:{}: {}", path.display(), index + 1, trimmed));
                    }
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "production code must submit checked mutations with an explicit origin \
             (prepare_range_mutation / prepare_whole_mutation / apply_external_reload_checked); \
             trusted convenience mutators are test-only:\n{offenders:#?}"
        );
    }

    #[test]
    fn checked_mutation_rejects_stale_wrong_target_and_source_mismatch_without_changes() {
        let mut doc = MarkdownDocument::from_text("# §1.1\n# §1.2\n");
        let stale = doc.prepare_range_mutation(MutationOrigin::ExactBlockEdit, 2..7, "§9.9");
        doc.insert(doc.text().len(), "body\n");
        let before = (doc.text().to_string(), doc.version(), doc.is_dirty());
        let rejection = doc.apply_checked_mutation(stale).unwrap_err();
        assert_eq!(rejection.reason, MutationRejectionReason::StaleVersion);
        assert_eq!(
            (doc.text().to_string(), doc.version(), doc.is_dirty()),
            before
        );

        let other = MarkdownDocument::from_text("other");
        let wrong_target = CheckedMutation::range(
            other.instance_id(),
            doc.version(),
            MutationOrigin::PlatformTextInput,
            0..0,
            "",
            "x",
        );
        assert_eq!(
            doc.apply_checked_mutation(wrong_target).unwrap_err().reason,
            MutationRejectionReason::WrongDocument
        );

        let mismatch = CheckedMutation::range(
            doc.instance_id(),
            doc.version(),
            MutationOrigin::PlatformTextInput,
            0..1,
            "not-the-current-byte",
            "x",
        );
        assert_eq!(
            doc.apply_checked_mutation(mismatch).unwrap_err().reason,
            MutationRejectionReason::SourceMismatch
        );
        assert_eq!(
            (doc.text().to_string(), doc.version(), doc.is_dirty()),
            before
        );
    }

    #[test]
    #[allow(clippy::reversed_empty_ranges)] // the reversed literal IS the fixture
    fn checked_mutation_rejects_invalid_ranges_and_unauthorized_whole_replacement() {
        let cases = [
            (
                CheckedMutation::range(
                    DocumentInstanceId(1),
                    0,
                    MutationOrigin::Trusted,
                    3..2,
                    "",
                    "x",
                ),
                MutationRejectionReason::ReversedRange,
            ),
            (
                CheckedMutation::range(
                    DocumentInstanceId(1),
                    0,
                    MutationOrigin::Trusted,
                    0..99,
                    "",
                    "x",
                ),
                MutationRejectionReason::OutOfBounds,
            ),
        ];
        for (template, reason) in cases {
            let mut doc = MarkdownDocument::from_text("a文c");
            let mutation = match template.edit {
                CheckedMutationEdit::Range {
                    range,
                    expected_source,
                    replacement,
                } => CheckedMutation::range(
                    doc.instance_id(),
                    doc.version(),
                    template.origin,
                    range,
                    expected_source,
                    replacement,
                ),
                CheckedMutationEdit::Whole { .. } => unreachable!(),
            };
            assert_eq!(
                doc.apply_checked_mutation(mutation).unwrap_err().reason,
                reason
            );
            assert_eq!(doc.text(), "a文c");
        }

        let mut doc = MarkdownDocument::from_text("a文c");
        let invalid_utf8 = CheckedMutation::range(
            doc.instance_id(),
            doc.version(),
            MutationOrigin::PlatformTextInput,
            2..3,
            "",
            "x",
        );
        assert_eq!(
            doc.apply_checked_mutation(invalid_utf8).unwrap_err().reason,
            MutationRejectionReason::InvalidUtf8Boundary
        );
        let unauthorized = CheckedMutation::whole(
            doc.instance_id(),
            doc.version(),
            MutationOrigin::PlatformTextInput,
            "replacement",
        );
        assert_eq!(
            doc.apply_checked_mutation(unauthorized).unwrap_err().reason,
            MutationRejectionReason::UnauthorizedWholeDocument
        );
        assert_eq!(doc.text(), "a文c");
    }

    #[test]
    fn mutation_journal_is_bounded_and_does_not_populate_derived_caches() {
        let mut doc = MarkdownDocument::from_text("x".repeat(200_000));
        let initial_version = doc.version();
        for _ in 0..MUTATION_JOURNAL_CAPACITY + 8 {
            let end = doc.text().len();
            let mutation =
                doc.prepare_range_mutation(MutationOrigin::PlatformTextInput, end..end, "x");
            doc.apply_checked_mutation(mutation).unwrap();
        }
        assert_eq!(doc.mutation_journal_len(), MUTATION_JOURNAL_CAPACITY);
        assert_eq!(
            doc.version(),
            initial_version + MUTATION_JOURNAL_CAPACITY as u64 + 8
        );
        let breakdown = doc.memory_breakdown();
        assert_eq!(
            breakdown.site("mutation_journal").unwrap().item_count,
            MUTATION_JOURNAL_CAPACITY
        );
        for cache in ["preview_blocks", "visual_blocks", "outline", "stats"] {
            assert!(!breakdown.site(cache).unwrap().populated, "{cache}");
        }
    }

    #[test]
    fn search_is_case_insensitive_and_line_based() {
        let doc = MarkdownDocument::from_text("Alpha\nbeta alpha");
        assert_eq!(
            doc.search("ALPHA"),
            vec![
                SearchMatch {
                    line: 1,
                    column: 1,
                    snippet: "Alpha".into()
                },
                SearchMatch {
                    line: 2,
                    column: 6,
                    snippet: "beta alpha".into()
                }
            ]
        );
    }

    #[test]
    fn builtin_backend_preference_exports_directly_without_engine_attempt() {
        let dir = tempfile::tempdir().unwrap();
        let doc = MarkdownDocument::from_text("# Built-in\n\nBody");

        // The default (and explicit built-in) preference must produce the
        // file through the built-in writers with no engine failure to
        // disclose — no pandoc subprocess is ever spawned.
        {
            let settings = ExportPreferences {
                backend: ExportBackendPreference::BuiltIn,
                ..ExportPreferences::default()
            };
            let docx = dir.path().join("builtin.docx");
            let outcome = doc
                .export_to_with(&docx, ExportFormat::Docx, &settings, &HashMap::new())
                .unwrap();
            assert_eq!(outcome.backend, ExportBackend::BuiltIn);
            assert_eq!(outcome.engine_failure, None);
            assert!(fs::read(docx).unwrap().starts_with(b"PK\x03\x04"));
        }
        // The plain default preference reports no engine failure (no attempt
        // happened), so the status message stays neutral.
        let settings = ExportPreferences::default();
        assert_eq!(settings.backend, ExportBackendPreference::BuiltIn);
        let outcome = doc
            .export_to_with(
                dir.path().join("default.docx"),
                ExportFormat::Docx,
                &settings,
                &HashMap::new(),
            )
            .unwrap();
        assert_eq!(outcome.backend, ExportBackend::BuiltIn);
        assert_eq!(outcome.engine_failure, None);
    }

    #[test]
    fn pandoc_backend_preference_falls_back_with_binary_missing() {
        let dir = tempfile::tempdir().unwrap();
        let doc = MarkdownDocument::from_text("# Fallback\n\nBody");
        let settings = ExportPreferences {
            backend: ExportBackendPreference::Pandoc,
            // A path that cannot exist keeps the engine attempt hermetic —
            // the test never depends on whether pandoc is installed.
            pandoc_path: Some(
                dir.path()
                    .join("definitely-missing-pandoc")
                    .display()
                    .to_string(),
            ),
            ..ExportPreferences::default()
        };

        let docx = dir.path().join("note.docx");
        let outcome = doc
            .export_to_with(&docx, ExportFormat::Docx, &settings, &HashMap::new())
            .unwrap();
        assert_eq!(outcome.backend, ExportBackend::BuiltIn);
        assert_eq!(
            outcome.engine_failure,
            Some(EngineFailureCategory::BinaryMissing)
        );
        assert!(fs::read(docx).unwrap().starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn saves_and_exports_all_formats() {
        let dir = tempfile::tempdir().unwrap();
        let markdown = dir.path().join("note.md");
        let html = dir.path().join("note.html");
        let pdf = dir.path().join("note.pdf");
        let docx = dir.path().join("note.docx");
        let png = dir.path().join("note.png");
        let jpeg = dir.path().join("note.jpg");
        let mut doc = MarkdownDocument::from_text("# Export\n\nBody");

        doc.save_as(&markdown).unwrap();
        doc.export_to(&html, ExportFormat::Html).unwrap();
        doc.export_to(&pdf, ExportFormat::Pdf).unwrap();
        doc.export_to(&docx, ExportFormat::Docx).unwrap();
        doc.export_to(&png, ExportFormat::Png).unwrap();
        doc.export_to(&jpeg, ExportFormat::Jpeg).unwrap();

        assert_eq!(fs::read_to_string(markdown).unwrap(), "# Export\n\nBody");
        assert!(
            fs::read_to_string(html)
                .unwrap()
                .contains("<h1>Export</h1>")
        );
        // Version-agnostic prefix: the built-in fallback writes PDF-1.4, while
        // the pandoc engine path (when pandoc + xelatex are installed) emits a
        // newer PDF version.
        assert!(fs::read(pdf).unwrap().starts_with(b"%PDF-"));
        assert!(fs::read(docx).unwrap().starts_with(b"PK\x03\x04"));
        assert!(fs::read(png).unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(fs::read(jpeg).unwrap().starts_with(&[0xff, 0xd8, 0xff]));
    }

    #[test]
    fn docx_export_contains_metadata_blocks_and_tables() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("paper.docx");
        let doc = MarkdownDocument::from_text(
            "---\ntitle: Research Note\nauthor: Ada\ndate: 2026-06-30\n---\n# Findings\n\nBody & details\n\n```rust\nfn main() {}\n```\n\n$$\na^2 + b^2\n$$\n\n| Name | Score |\n|---|---|\n| Ada | 10 |",
        );

        // Exercise the built-in writer directly: `export_to` defaults to the
        // built-in backend preference. Package entries are
        // deflate-compressed, so assertions read them through the
        // decompressing `read_zip_entry` helper.
        export::write_docx(&docx, &doc, &DocxExportOptions::default(), &HashMap::new()).unwrap();
        let bytes = fs::read(docx).unwrap();
        let package_names = String::from_utf8_lossy(&bytes);
        let part = |name: &str| {
            String::from_utf8(
                export::read_zip_entry(&bytes, name)
                    .unwrap_or_else(|| panic!("missing part {name}")),
            )
            .unwrap()
        };

        assert!(bytes.starts_with(b"PK\x03\x04"));
        assert!(package_names.contains("[Content_Types].xml"));
        assert!(package_names.contains("word/document.xml"));
        let core = part("docProps/core.xml");
        assert!(core.contains("<dc:title>Research Note</dc:title>"));
        assert!(core.contains("<dc:creator>Ada</dc:creator>"));
        let document_xml = part("word/document.xml");
        assert!(document_xml.contains("<w:pStyle w:val=\"Heading1\"/>"));
        assert!(document_xml.contains("Body &amp; details"));
        assert!(document_xml.contains("fn main() {}"));
        assert!(document_xml.contains("<m:oMathPara>"));
        assert!(document_xml.contains("<w:tbl>"));
        assert!(document_xml.contains("<w:t xml:space=\"preserve\">Ada</w:t>"));
    }

    #[test]
    fn docx_export_includes_blockquote_list_items() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("quote.docx");
        let doc = MarkdownDocument::from_text("> intro\n>\n> 1. first\n> 2. second\n>\n> outro\n");

        export::write_docx(&docx, &doc, &DocxExportOptions::default(), &HashMap::new()).unwrap();
        let bytes = fs::read(docx).unwrap();
        let document_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .expect("document.xml part")
                .to_vec(),
        )
        .unwrap();

        // Quoted content uses the Quote paragraph style, and quoted ordered
        // items become real numbered paragraphs instead of literal markers.
        assert!(document_xml.contains("<w:pStyle w:val=\"Quote\"/>"));
        assert!(document_xml.contains("<w:numPr>"));
        assert!(!document_xml.contains("&gt; intro"));
        assert!(!document_xml.contains(">1. first</w:t>"));
        assert!(document_xml.find("intro") < document_xml.find("first"));
        assert!(document_xml.find("second") < document_xml.find("outro"));
    }

    /// Tiny valid PNG for embed tests (distinct solid color).
    fn test_png_bytes(width: u32, height: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(width, height, image::Rgba([20, 190, 110, 255]));
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png)
            .expect("encode png");
        buf.into_inner()
    }

    #[test]
    fn remote_image_urls_collects_deduplicates_and_scopes_to_remote() {
        let doc = MarkdownDocument::from_text(
            "![a](https://example.com/a.png)\n\n![a again](https://example.com/a.png)\n\n\
             ![local](pic.png)\n\n![inline](data:image/png;base64,AAA)\n\n\
             <img src=\"https://example.com/b.png\" alt=\"b\">",
        );
        assert_eq!(
            doc.remote_image_urls(),
            vec![
                "https://example.com/a.png".to_string(),
                "https://example.com/b.png".to_string(),
            ]
        );
    }

    #[test]
    fn docx_export_embeds_prefetched_remote_and_data_uri_images() {
        use base64::{Engine, engine::general_purpose::STANDARD};

        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("images.docx");
        let remote_png = test_png_bytes(40, 20);
        let inline_png = test_png_bytes(12, 34);
        let data_uri = format!("data:image/png;base64,{}", STANDARD.encode(&inline_png));
        let remote_url = "https://example.com/chart.png";
        let bogus_url = "https://example.com/payload.webp";
        let unfetched_url = "https://example.com/gone.png";
        let doc = MarkdownDocument::from_text(format!(
            "![chart]({remote_url})\n\n![pasted]({data_uri})\n\n\
             ![not raster]({bogus_url})\n\n![unfetched]({unfetched_url})"
        ));

        let mut remote_images = HashMap::new();
        remote_images.insert(remote_url.to_string(), remote_png.clone());
        // A payload that is not PNG/JPEG cannot embed — it keeps the text
        // fallback like an unfetched URL.
        remote_images.insert(bogus_url.to_string(), b"RIFF....WEBP".to_vec());
        export::write_docx(&docx, &doc, &DocxExportOptions::default(), &remote_images).unwrap();

        let bytes = fs::read(docx).unwrap();
        let document_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .expect("document.xml part")
                .to_vec(),
        )
        .unwrap();
        // Exactly the two raster payloads embed; the non-raster and
        // unfetched URLs keep the `alt: url` text fallback.
        assert_eq!(document_xml.matches("<w:drawing>").count(), 2);
        assert!(document_xml.contains("descr=\"chart\""));
        assert!(document_xml.contains("descr=\"pasted\""));
        assert!(document_xml.contains("not raster: https://example.com/payload.webp"));
        assert!(document_xml.contains("unfetched: https://example.com/gone.png"));
        assert_eq!(
            export::read_zip_entry(&bytes, "word/media/image1.png").as_deref(),
            Some(remote_png.as_slice())
        );
        assert_eq!(
            export::read_zip_entry(&bytes, "word/media/image2.png").as_deref(),
            Some(inline_png.as_slice())
        );
        let content_types = String::from_utf8(
            export::read_zip_entry(&bytes, "[Content_Types].xml")
                .expect("content types part")
                .to_vec(),
        )
        .unwrap();
        assert!(content_types.contains("Extension=\"png\""));
    }

    #[test]
    fn docx_export_text_fallback_policy_still_drops_remote_images() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("text.docx");
        let remote_url = "https://example.com/chart.png";
        let doc = MarkdownDocument::from_text(format!("![chart]({remote_url})"));

        let mut remote_images = HashMap::new();
        remote_images.insert(remote_url.to_string(), test_png_bytes(8, 8));
        export::write_docx(
            &docx,
            &doc,
            &DocxExportOptions {
                image_policy: DocxImagePolicy::TextFallback,
                ..DocxExportOptions::default()
            },
            &remote_images,
        )
        .unwrap();

        let bytes = fs::read(docx).unwrap();
        let document_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .expect("document.xml part")
                .to_vec(),
        )
        .unwrap();
        assert!(!document_xml.contains("<w:drawing>"));
        assert!(document_xml.contains(&format!("chart: {remote_url}")));
    }

    /// Tiny GIF for normalization tests (single solid frame).
    fn test_gif_bytes(width: u32, height: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(width, height, image::Rgba([90, 60, 200, 255]));
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Gif)
            .expect("encode gif");
        buf.into_inner()
    }

    #[test]
    fn docx_export_normalizes_gif_and_svg_payloads() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("raster.docx");
        let gif_url = "https://example.com/spin.gif";
        let svg_url = "https://example.com/diagram.svg";
        let doc =
            MarkdownDocument::from_text(format!("![spin]({gif_url})\n\n![diagram]({svg_url})"));

        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"32\">\
                   <rect width=\"64\" height=\"32\" fill=\"#3366cc\"/></svg>";
        let mut remote_images = HashMap::new();
        remote_images.insert(gif_url.to_string(), test_gif_bytes(24, 18));
        remote_images.insert(svg_url.to_string(), svg.as_bytes().to_vec());
        export::write_docx(&docx, &doc, &DocxExportOptions::default(), &remote_images).unwrap();

        let bytes = fs::read(docx).unwrap();
        let document_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .expect("document.xml part")
                .to_vec(),
        )
        .unwrap();
        assert_eq!(document_xml.matches("<w:drawing>").count(), 2);
        // The GIF is re-encoded and the SVG rasterized — both land as PNG
        // parts instead of the text fallback.
        for part in ["word/media/image1.png", "word/media/image2.png"] {
            let png = export::read_zip_entry(&bytes, part)
                .unwrap_or_else(|| panic!("missing part {part}"));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{part} is not a PNG");
        }
    }

    #[test]
    fn build_pdf_ir_embeds_remote_data_and_normalized_images() {
        use base64::{Engine, engine::general_purpose::STANDARD};
        use markion_pdf::{Block as PdfBlock, ImageData as PdfImageData};

        let remote_url = "https://example.com/chart.png";
        let gif_url = "https://example.com/spin.gif";
        let svg_url = "https://example.com/diagram.svg";
        let inline_png = test_png_bytes(30, 10);
        let data_uri = format!("data:image/png;base64,{}", STANDARD.encode(&inline_png));
        let doc = MarkdownDocument::from_text(format!(
            "![remote]({remote_url})\n\n![inline]({data_uri})\n\n![spin]({gif_url})\n\n\
             ![vector]({svg_url})\n\n![missing](https://example.com/gone.png)"
        ));

        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"32\">\
                   <rect width=\"64\" height=\"32\" fill=\"#3366cc\"/></svg>";
        let mut remote_images = HashMap::new();
        remote_images.insert(remote_url.to_string(), test_png_bytes(40, 20));
        remote_images.insert(gif_url.to_string(), test_gif_bytes(24, 18));
        remote_images.insert(svg_url.to_string(), svg.as_bytes().to_vec());

        let ir = export::build_pdf_ir(&doc, &PdfExportOptions::default(), None, &remote_images);

        let mut kinds: Vec<&PdfImageData> = Vec::new();
        let mut fallbacks = 0usize;
        for block in &ir.blocks {
            match block {
                PdfBlock::Image { data, .. } => kinds.push(data),
                PdfBlock::Paragraph { content, .. }
                    if content.iter().any(|run| run.text.contains("missing:")) =>
                {
                    fallbacks += 1;
                }
                _ => {}
            }
        }
        // Remote PNG, inline data-URI PNG, GIF normalized to PNG, SVG kept
        // as the native vector variant; the unfetched URL keeps the text
        // fallback.
        assert_eq!(kinds.len(), 4);
        assert_eq!(
            kinds
                .iter()
                .filter(|data| matches!(data, PdfImageData::Svg(_)))
                .count(),
            1
        );
        assert_eq!(
            kinds
                .iter()
                .filter(|data| matches!(data, PdfImageData::Png(_)))
                .count(),
            3
        );
        assert_eq!(fallbacks, 1);
    }

    #[test]
    fn docx_fallback_package_is_complete_and_styles_resolve() {
        let doc = MarkdownDocument::from_text(
            "# H1\n\n#### H4\n\n##### H5\n\n###### H6\n\nBody with [a link](https://example.com)\n",
        );
        let bytes =
            export::build_docx_bytes(&doc, &DocxExportOptions::default(), &HashMap::new()).unwrap();

        const PARTS: [&str; 10] = [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/core.xml",
            "word/document.xml",
            "word/_rels/document.xml.rels",
            "word/styles.xml",
            "word/numbering.xml",
            "word/settings.xml",
            "word/fontTable.xml",
            "word/theme/theme1.xml",
        ];
        for part in PARTS {
            assert!(
                export::read_zip_entry(&bytes, part).is_some(),
                "missing package part {part}"
            );
        }

        let document_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/document.xml")
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        let styles_xml = String::from_utf8(
            export::read_zip_entry(&bytes, "word/styles.xml")
                .unwrap()
                .to_vec(),
        )
        .unwrap();

        // H4/H5/H6 map to distinct styles (no collapse into Heading4).
        for heading in ["Heading1", "Heading4", "Heading5", "Heading6"] {
            assert!(
                document_xml.contains(&format!("<w:pStyle w:val=\"{heading}\"/>")),
                "{heading} missing from document.xml"
            );
        }

        // Every pStyle referenced by the document resolves to a style def.
        let mut rest = document_xml.as_str();
        while let Some(start) = rest.find("<w:pStyle w:val=\"") {
            let value_start = start + "<w:pStyle w:val=\"".len();
            let value_end = rest[value_start..].find('"').unwrap() + value_start;
            let style = &rest[value_start..value_end];
            assert!(
                styles_xml.contains(&format!("w:styleId=\"{style}\"")),
                "style {style} referenced but not defined in styles.xml"
            );
            rest = &rest[value_end..];
        }

        // A4 page setup with 1440-twip margins.
        assert!(document_xml.contains("<w:pgSz w:w=\"11906\" w:h=\"16838\"/>"));
        assert!(document_xml.contains("w:top=\"1440\""));

        // The link keeps its target through an external relationship.
        let rels = String::from_utf8(
            export::read_zip_entry(&bytes, "word/_rels/document.xml.rels")
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(document_xml.contains("<w:hyperlink r:id=\""));
        assert!(rels.contains("Target=\"https://example.com\""));
        assert!(rels.contains("TargetMode=\"External\""));
    }

    #[test]
    fn latex_export_keeps_blockquote_list_items_inside_quote() {
        let doc = MarkdownDocument::from_text("> intro\n>\n> 1. first\n> 2. second\n>\n> outro\n");
        let latex = doc.render_latex_document();

        let quote_start = latex.find("\\begin{quote}").expect("quote environment");
        let quote_end = latex.find("\\end{quote}").expect("quote environment end");
        let itemize = latex.find("\\begin{enumerate}").expect("quoted enumerate");
        assert!(itemize > quote_start && itemize < quote_end);
        assert!(latex[quote_start..quote_end].contains("\\item[1.] first"));
        assert!(latex[quote_start..quote_end].contains("\\item[2.] second"));
        let quote = &latex[quote_start..quote_end];
        assert!(quote.find("intro") < quote.find("\\item[1.] first"));
        assert!(quote.find("\\item[2.] second") < quote.find("outro"));
    }

    #[test]
    fn parses_markdown_preview_blocks() {
        let doc = MarkdownDocument::from_text(
            "# Title\n\nParagraph with **bold** text.\n\n- [x] Done\n- [ ] Next\n\n> Quote\n\n```rust\nfn main() {}\n```\n\n---\n\n| A | B |\n|---|---|\n| 1 | 2 |",
        );
        let table_start = doc.text().find("| A").unwrap();
        let table_range = table_start..doc.text().len();

        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 8);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::Heading {
                level: 1,
                text,
                ..
            } if text.text == "Title"
        ));
        let PreviewBlock::Paragraph { text: para, .. } = &blocks[1] else {
            panic!("expected paragraph, got {:?}", blocks[1]);
        };
        assert_eq!(
            para,
            &RichText::new(
                "Paragraph with bold text.".into(),
                vec![
                    InlineSpan {
                        hard_break: false,
                        text: "Paragraph with ".into(),
                        ..InlineSpan::default()
                    },
                    InlineSpan {
                        hard_break: false,
                        text: "bold".into(),
                        style: InlineStyle {
                            bold: true,
                            ..InlineStyle::default()
                        },
                        link: None,
                        math: None,
                        image: None,
                        footnote: None,
                    },
                    InlineSpan {
                        hard_break: false,
                        text: " text.".into(),
                        ..InlineSpan::default()
                    },
                ]
            )
        );
        assert!(matches!(
            &blocks[2],
            PreviewBlock::ListItem {
                level: 1,
                ordered: false,
                index: None,
                checked: Some(true),
                text,
                ..
            } if text.text == "Done"
        ));
        assert!(matches!(
            &blocks[3],
            PreviewBlock::ListItem {
                level: 1,
                ordered: false,
                index: None,
                checked: Some(false),
                text,
                ..
            } if text.text == "Next"
        ));
        assert!(matches!(
            &blocks[4],
            PreviewBlock::BlockQuote { children, .. }
                if matches!(children.as_slice(), [PreviewBlock::Paragraph { text, .. }] if text.text == "Quote")
        ));
        assert!(matches!(
            &blocks[5],
            PreviewBlock::CodeBlock {
                language: Some(lang),
                code,
                ..
            } if lang == "rust" && code == "fn main() {}"
        ));
        assert!(matches!(&blocks[6], PreviewBlock::Rule { .. }));
        assert_eq!(
            &blocks[7],
            &PreviewBlock::Table {
                rows: vec![vec!["A".into(), "B".into()], vec!["1".into(), "2".into()]],
                alignments: vec![TableAlignment::Default, TableAlignment::Default],
                source_range: table_range,
                list_depth: 0,
            }
        );
    }

    #[test]
    fn blockquote_keeps_ordered_list_items_as_children() {
        let doc = MarkdownDocument::from_text("> intro\n>\n> 1. first\n> 2. second\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote, got {:?}", blocks[0]);
        };
        assert_eq!(children.len(), 3);
        assert!(matches!(
            &children[0],
            PreviewBlock::Paragraph { text, .. } if text.text == "intro"
        ));
        assert!(matches!(
            &children[1],
            PreviewBlock::ListItem {
                level: 1,
                ordered: true,
                index: Some(1),
                checked: None,
                text,
                ..
            } if text.text == "first"
        ));
        assert!(matches!(
            &children[2],
            PreviewBlock::ListItem {
                level: 1,
                ordered: true,
                index: Some(2),
                text,
                ..
            } if text.text == "second"
        ));
        // The list items must not leak out as top-level blocks.
        assert!(
            !blocks
                .iter()
                .any(|block| matches!(block, PreviewBlock::ListItem { .. }))
        );
        // Plain-text extraction folds in the child list items.
        assert_eq!(blocks[0].plain_text(), "intro\nfirst\nsecond");
    }

    #[test]
    fn blockquote_preserves_intro_list_outro_author_order() {
        let doc = MarkdownDocument::from_text(
            "> intro *em*\n>\n> 3. first $x$\n> 4. second\n>\n> outro **bold**\n",
        );
        let blocks = doc.preview_blocks();
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote");
        };
        assert_eq!(children.len(), 4);
        assert!(matches!(&children[0], PreviewBlock::Paragraph { text, .. }
            if text.text == "intro em" && text.spans.iter().any(|span| span.style.italic)));
        assert!(
            matches!(&children[1], PreviewBlock::ListItem { index: Some(3), text, .. }
            if text.text == "first $x$" && text.spans.iter().any(|span| span.math.is_some()))
        );
        assert!(
            matches!(&children[2], PreviewBlock::ListItem { index: Some(4), text, .. }
            if text.text == "second")
        );
        assert!(matches!(&children[3], PreviewBlock::Paragraph { text, .. }
            if text.text == "outro bold" && text.spans.iter().any(|span| span.style.bold)));
        assert_eq!(
            blocks[0].plain_text(),
            "intro em\nfirst $x$\nsecond\noutro bold"
        );
    }

    #[test]
    fn blockquote_ordered_list_honors_start_index() {
        let doc = MarkdownDocument::from_text("> 3. third\n> 4. fourth\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote, got {:?}", blocks[0]);
        };
        assert_eq!(children.len(), 2);
        assert!(matches!(
            &children[0],
            PreviewBlock::ListItem {
                ordered: true,
                index: Some(3),
                ..
            }
        ));
        assert!(matches!(
            &children[1],
            PreviewBlock::ListItem {
                ordered: true,
                index: Some(4),
                ..
            }
        ));
    }

    #[test]
    fn blockquote_keeps_unordered_and_task_list_items_as_children() {
        let doc = MarkdownDocument::from_text("> - plain\n> - [x] done\n> - [ ] todo\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote, got {:?}", blocks[0]);
        };
        assert_eq!(children.len(), 3);
        assert!(matches!(
            &children[0],
            PreviewBlock::ListItem {
                ordered: false,
                checked: None,
                text,
                ..
            } if text.text == "plain"
        ));
        assert!(matches!(
            &children[1],
            PreviewBlock::ListItem {
                checked: Some(true),
                text,
                ..
            } if text.text == "done"
        ));
        assert!(matches!(
            &children[2],
            PreviewBlock::ListItem {
                checked: Some(false),
                text,
                ..
            } if text.text == "todo"
        ));
    }

    #[test]
    fn blockquote_preserves_nested_list_levels() {
        let doc = MarkdownDocument::from_text("> - outer\n>   - inner\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote, got {:?}", blocks[0]);
        };
        assert_eq!(children.len(), 2);
        assert!(matches!(
            &children[0],
            PreviewBlock::ListItem { level: 1, text, .. } if text.text == "outer"
        ));
        assert!(matches!(
            &children[1],
            PreviewBlock::ListItem { level: 2, text, .. } if text.text == "inner"
        ));
    }

    #[test]
    fn list_nested_blockquote_list_preserves_container_ownership() {
        let source = "- outer\n\n  > - inner\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        assert_eq!(blocks.len(), 2, "unexpected preview blocks: {blocks:#?}");
        let PreviewBlock::ListItem {
            text: outer,
            source_range: outer_range,
            ..
        } = &blocks[0]
        else {
            panic!("outer item must remain document-level: {blocks:#?}");
        };
        assert_eq!(outer.text, "outer");

        let PreviewBlock::BlockQuote {
            children,
            source_range: quote_range,
            ..
        } = &blocks[1]
        else {
            panic!("nested quote must remain a document-level block: {blocks:#?}");
        };
        assert!(matches!(
            children.as_slice(),
            [PreviewBlock::ListItem { text, .. }] if text.text == "inner"
        ));
        assert!(
            outer_range.end <= quote_range.start,
            "outer item {outer_range:?} overlaps nested quote {quote_range:?}"
        );
    }

    #[test]
    fn list_nested_blockquote_list_variants_keep_ownership_and_order() {
        // UTF-8 content, CRLF line endings, ordered markers, and task items
        // all exercise the same destination-ownership path as the minimal
        // fixture.
        for (source, outer_text, inner_text) in [
            ("- 外层 🌍\n\n  > - 内层\n", "外层 🌍", "内层"),
            ("- outer\r\n\r\n  > - inner\r\n", "outer", "inner"),
            ("1. outer\n\n   > 1. inner\n", "outer", "inner"),
            ("- [x] outer\n\n  > - [ ] inner\n", "outer", "inner"),
        ] {
            let blocks = MarkdownDocument::from_text(source).preview_blocks();
            assert_eq!(blocks.len(), 2, "source: {source:?}\nblocks: {blocks:#?}");
            let PreviewBlock::ListItem {
                text: outer,
                source_range: outer_range,
                ..
            } = &blocks[0]
            else {
                panic!("outer item must remain document-level: {source:?}");
            };
            assert_eq!(outer.text, outer_text, "source: {source:?}");
            let PreviewBlock::BlockQuote {
                children,
                source_range: quote_range,
                ..
            } = &blocks[1]
            else {
                panic!("nested quote must remain a document-level block: {source:?}");
            };
            assert!(
                matches!(
                    children.as_slice(),
                    [PreviewBlock::ListItem { text, .. }] if text.text == inner_text
                ),
                "inner item must remain a quote child: {source:?}"
            );
            assert!(
                outer_range.end <= quote_range.start,
                "outer item {outer_range:?} overlaps nested quote {quote_range:?}: {source:?}"
            );
            for range in [outer_range, quote_range] {
                assert!(
                    range.start <= range.end
                        && range.end <= source.len()
                        && source.is_char_boundary(range.start)
                        && source.is_char_boundary(range.end),
                    "invalid range {range:?} for source: {source:?}"
                );
            }
        }
    }

    #[test]
    fn list_siblings_around_nested_blockquote_keep_ownership() {
        let source = "- first\n- second\n\n  > - quoted\n- third\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        let texts = blocks
            .iter()
            .map(PreviewBlock::plain_text)
            .collect::<Vec<_>>();
        assert_eq!(
            texts,
            ["first", "second", "quoted", "third"],
            "unexpected preview blocks: {blocks:#?}"
        );
        assert!(
            matches!(
                blocks.as_slice(),
                [
                    PreviewBlock::ListItem { .. },
                    PreviewBlock::ListItem { .. },
                    PreviewBlock::BlockQuote { .. },
                    PreviewBlock::ListItem { .. },
                ]
            ),
            "siblings must stay document-level around the nested quote: {blocks:#?}"
        );
        let PreviewBlock::BlockQuote { children, .. } = &blocks[2] else {
            unreachable!();
        };
        assert!(matches!(
            children.as_slice(),
            [PreviewBlock::ListItem { text, .. }] if text.text == "quoted"
        ));
        for pair in blocks.windows(2) {
            let (before, after) = (pair[0].source_range(), pair[1].source_range());
            assert!(
                before.end <= after.start,
                "blocks out of order or overlapping: {blocks:#?}"
            );
        }
    }

    #[test]
    fn list_item_continuation_before_nested_blockquote_keeps_ownership() {
        let source = "- outer\n  continued\n\n  > - inner\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        assert_eq!(blocks.len(), 2, "unexpected preview blocks: {blocks:#?}");
        let PreviewBlock::ListItem {
            text: outer,
            source_range: outer_range,
            ..
        } = &blocks[0]
        else {
            panic!("outer item must remain document-level: {blocks:#?}");
        };
        assert_eq!(outer.text, "outer\ncontinued");
        let PreviewBlock::BlockQuote {
            children,
            source_range: quote_range,
            ..
        } = &blocks[1]
        else {
            panic!("nested quote must remain a document-level block: {blocks:#?}");
        };
        assert!(matches!(
            children.as_slice(),
            [PreviewBlock::ListItem { text, .. }] if text.text == "inner"
        ));
        assert!(
            outer_range.end <= quote_range.start,
            "outer item {outer_range:?} overlaps nested quote {quote_range:?}"
        );
    }

    #[test]
    fn list_nested_blockquote_with_paragraph_only_keeps_ownership() {
        // A paragraph-only quote nested in a list item is not emitted as a
        // separate block: its text folds into the item, which keeps owning
        // the quote's bytes. This preserves the existing rendered semantics
        // and introduces no new unsupported source fallback.
        let source = "- item\n\n  > just text\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        assert_eq!(blocks.len(), 1, "unexpected preview blocks: {blocks:#?}");
        let PreviewBlock::ListItem {
            text: item_text,
            source_range: item_range,
            ..
        } = &blocks[0]
        else {
            panic!("item must remain document-level: {blocks:#?}");
        };
        assert_eq!(item_text.text, "item\njust text");
        assert_eq!(item_range.clone(), 0..source.len());
    }

    #[test]
    fn top_level_blockquote_after_list_does_not_steal_item() {
        // A quote at column 0 cannot belong to the preceding list item, so
        // the item is flushed before the quote opens; both stay
        // document-level and the quoted item remains a quote child.
        let source = "- top\n\n> - quoted\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        assert_eq!(blocks.len(), 2, "unexpected preview blocks: {blocks:#?}");
        assert!(matches!(
            &blocks[0],
            PreviewBlock::ListItem { text, .. } if text.text == "top"
        ));
        let PreviewBlock::BlockQuote { children, .. } = &blocks[1] else {
            panic!("quote must remain a document-level block: {blocks:#?}");
        };
        assert!(matches!(
            children.as_slice(),
            [PreviewBlock::ListItem { text, .. }] if text.text == "quoted"
        ));
    }

    #[test]
    fn nested_list_items_remain_document_level() {
        let source = "- parent\n  - child\n";
        let blocks = MarkdownDocument::from_text(source).preview_blocks();

        assert_eq!(blocks.len(), 2, "unexpected preview blocks: {blocks:#?}");
        assert!(matches!(
            &blocks[0],
            PreviewBlock::ListItem { level: 1, text, .. } if text.text == "parent"
        ));
        assert!(matches!(
            &blocks[1],
            PreviewBlock::ListItem { level: 2, text, .. } if text.text == "child"
        ));
    }

    #[test]
    fn blockquote_with_only_paragraphs_has_one_ordered_child() {
        let doc = MarkdownDocument::from_text("> just a quote\n> continued\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::BlockQuote {
                children,
                ..
            } if matches!(children.as_slice(), [PreviewBlock::Paragraph { text, .. }]
                if text.text == "just a quote\ncontinued")
        ));
    }

    #[test]
    fn gfm_alert_quote_carries_alert_kind() {
        for (source, expected) in [
            ("> [!NOTE]\n> body\n", AlertKind::Note),
            ("> [!TIP]\n> body\n", AlertKind::Tip),
            ("> [!IMPORTANT]\n> body\n", AlertKind::Important),
            ("> [!WARNING]\n> body\n", AlertKind::Warning),
            ("> [!CAUTION]\n> body\n", AlertKind::Caution),
            // Alert types are case-insensitive upstream.
            ("> [!note]\n> body\n", AlertKind::Note),
        ] {
            let doc = MarkdownDocument::from_text(source);
            let blocks = doc.preview_blocks();
            assert_eq!(blocks.len(), 1, "{source:?}");
            assert!(
                matches!(&blocks[0], PreviewBlock::BlockQuote { alert: Some(kind), .. } if *kind == expected),
                "{source:?}"
            );
        }
    }

    #[test]
    fn plain_quote_and_marker_with_trailing_text_have_no_alert() {
        // `> [!NOTE] extra` is now a titled alert (see
        // `titled_alert_marker_becomes_alert_title`); a marker glued to text
        // without whitespace is still not an alert.
        for source in [
            "> just a quote\n",
            "> [!NOTE]extra\n> body\n",
            "> [!CUSTOM]\n> body\n",
            "> [!CUSTOM] Title\n> body\n",
        ] {
            let doc = MarkdownDocument::from_text(source);
            let blocks = doc.preview_blocks();
            assert!(
                blocks
                    .iter()
                    .all(|block| matches!(block, PreviewBlock::BlockQuote { alert: None, .. })),
                "{source:?}"
            );
        }
    }

    #[test]
    fn body_less_alert_quote_is_kept() {
        let doc = MarkdownDocument::from_text("> [!WARNING]\n");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::BlockQuote {
                children,
                alert: Some(AlertKind::Warning),
                ..
            } if children.is_empty()
        ));
    }

    #[test]
    fn table_cells_parse_inline_formatting() {
        let doc = MarkdownDocument::from_text(
            "| Syntax | Example |\n|---|---|\n| `**bold**` | **bold** |\n| `[text](url)` | [link](https://github.com/willmove/markion) |",
        );
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1);
        let PreviewBlock::Table { rows, .. } = &blocks[0] else {
            panic!("expected table, got {:?}", blocks[0]);
        };
        // Header row: plain text cells.
        assert_eq!(rows[0][0].text, "Syntax");
        assert_eq!(rows[0][1].text, "Example");
        // Row 1, col 0: inline code span (the backtick fence).
        assert_eq!(rows[1][0].text, "**bold**");
        assert!(rows[1][0].spans.iter().any(|span| span.style.code));
        // Row 1, col 1: bold.
        assert_eq!(rows[1][1].text, "bold");
        assert!(rows[1][1].spans.iter().any(|span| span.style.bold));
        // Row 2, col 0: plain text of the link syntax example.
        assert_eq!(rows[2][0].text, "[text](url)");
        // Row 2, col 1: rendered link.
        assert_eq!(rows[2][1].text, "link");
        assert!(
            rows[2][1]
                .spans
                .iter()
                .any(|span| span.link.as_deref() == Some("https://github.com/willmove/markion"))
        );
    }

    #[test]
    fn markdown_newline_inserts_real_line_break() {
        let mut doc = MarkdownDocument::from_text("AlphaBeta");
        let cursor = doc.insert_markdown_newline(5);

        assert_eq!(doc.text(), "Alpha\nBeta");
        assert_eq!(cursor, 6);
        assert!(doc.is_dirty());
    }

    #[test]
    fn issue_98_crlf_newlines_match_document_style() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("crlf-newline.md");
        fs::write(&path, b"AlphaBeta\r\nTail\r\n").unwrap();
        let mut document = MarkdownDocument::open(&path).unwrap();
        let cursor = document.insert_markdown_newline(5);
        assert_eq!(document.text(), "Alpha\r\nBeta\r\nTail\r\n");
        assert_eq!(cursor, 7);
        document.force_save().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"Alpha\r\nBeta\r\nTail\r\n");

        let mut visual = MarkdownDocument::from_text("- AlphaBeta\r\nTail\r\n");
        let edit = visual.visual_enter_edit(7).unwrap();
        visual.replace_range(edit.range, &edit.replacement);
        assert_eq!(visual.text(), "- Alpha\r\n- Beta\r\nTail\r\n");
        assert_eq!(edit.selection_after, 11..11);

        let mut lf = MarkdownDocument::from_text("AlphaBeta\nTail\n");
        assert_eq!(lf.insert_markdown_newline(5), 6);
        assert_eq!(lf.text(), "Alpha\nBeta\nTail\n");
    }

    #[test]
    fn markdown_newline_continues_lists() {
        let mut unordered = MarkdownDocument::from_text("- item");
        let cursor = unordered.insert_markdown_newline(unordered.text().len());
        assert_eq!(unordered.text(), "- item\n- ");
        assert_eq!(cursor, unordered.text().len());

        let mut ordered = MarkdownDocument::from_text("9. item");
        ordered.insert_markdown_newline(ordered.text().len());
        assert_eq!(ordered.text(), "9. item\n10. ");

        let mut task = MarkdownDocument::from_text("- [x] done");
        task.insert_markdown_newline(task.text().len());
        assert_eq!(task.text(), "- [x] done\n- [ ] ");
    }

    #[test]
    fn issue_45_ordered_task_newlines_continue_and_exit() {
        let mut continued = MarkdownDocument::from_text("4. [ ] Review café");
        let cursor = continued.insert_markdown_newline(continued.text().len());
        assert_eq!(continued.text(), "4. [ ] Review café\n5. [ ] ");
        assert_eq!(cursor, continued.text().len());

        let mut split = MarkdownDocument::from_text("4) [x] Review café");
        let cursor = split.text().find("café").unwrap();
        let next = split.insert_markdown_newline(cursor);
        assert_eq!(split.text(), "4) [x] Review \n5) [ ] café");
        assert_eq!(&split.text()[next..], "café");
        let checked = split
            .preview_blocks()
            .iter()
            .filter_map(|block| match block {
                PreviewBlock::ListItem { checked, .. } => Some(*checked),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(checked, [Some(true), Some(false)]);

        let mut empty = MarkdownDocument::from_text("6. [ ] ");
        let cursor = empty.insert_markdown_newline(empty.text().len());
        assert_eq!(cursor, 0);
        empty.replace_range(cursor..cursor, "Résumé notes.");
        assert_eq!(empty.text(), "Résumé notes.");
        assert!(matches!(
            empty.preview_blocks().as_slice(),
            [PreviewBlock::Paragraph { .. }]
        ));

        let mut visual = MarkdownDocument::from_text("3. [x] Pack samples");
        let edit = visual.visual_enter_edit(visual.text().len()).unwrap();
        visual.replace_range(edit.range, &edit.replacement);
        assert_eq!(visual.text(), "3. [x] Pack samples\n4. [ ] ");
        assert_eq!(
            edit.selection_after,
            visual.text().len()..visual.text().len()
        );

        let mut visual_empty = MarkdownDocument::from_text("3. [ ] ");
        let edit = visual_empty
            .visual_enter_edit(visual_empty.text().len())
            .unwrap();
        visual_empty.replace_range(edit.range, &edit.replacement);
        assert_eq!(visual_empty.text(), "");
        assert_eq!(edit.selection_after, 0..0);
    }

    #[test]
    fn markdown_newline_continues_blockquotes() {
        let mut doc = MarkdownDocument::from_text("> quoted");
        doc.insert_markdown_newline(doc.text().len());

        assert_eq!(doc.text(), "> quoted\n> ");
    }

    #[test]
    fn markdown_newline_exits_empty_list_marker() {
        let mut doc = MarkdownDocument::from_text("- ");
        let cursor = doc.insert_markdown_newline(doc.text().len());

        assert_eq!(doc.text(), "");
        assert_eq!(cursor, 0);
    }

    #[test]
    fn visual_enter_edits_cover_supported_block_transitions() {
        let cases = [
            ("# 标题", "# 标题\n"),
            ("> 引用", "> 引用\n> "),
            ("- item", "- item\n- "),
            ("3. item", "3. item\n4. "),
            ("- [x] done", "- [x] done\n- [ ] "),
        ];
        for (source, expected) in cases {
            let mut doc = MarkdownDocument::from_text(source);
            let version = doc.version();
            let edit = doc
                .visual_enter_edit(source.len())
                .unwrap_or_else(|| panic!("missing structural Enter for {source:?}"));
            doc.replace_range(edit.range, &edit.replacement);
            assert_eq!(doc.text(), expected, "source: {source:?}");
            assert_eq!(edit.selection_after, expected.len()..expected.len());
            assert!(doc.version() > version);
            assert!(doc.is_dirty());
        }

        for source in ["> ", "- ", "- [ ] ", "1. "] {
            let mut doc = MarkdownDocument::from_text(source);
            let edit = doc
                .visual_enter_edit(source.len())
                .unwrap_or_else(|| panic!("missing empty-structure exit for {source:?}"));
            doc.replace_range(edit.range, &edit.replacement);
            assert_eq!(doc.text(), "", "source: {source:?}");
            assert_eq!(edit.selection_after, 0..0);
        }

        let mut middle = MarkdownDocument::from_text("before\n> \nafter");
        let cursor = middle.text().find("> ").unwrap() + 2;
        let edit = middle
            .visual_enter_edit(cursor)
            .expect("empty blockquote in the middle of a document should exit");
        middle.replace_range(edit.range, &edit.replacement);
        assert_eq!(middle.text(), "before\n\nafter");
        assert_eq!(edit.selection_after, 7..7);

        let code = MarkdownDocument::from_text("```text\n> \n- \n1. \n- [ ] \n```\n");
        for source in ["> ", "- ", "1. ", "- [ ] "] {
            let cursor = code.text().find(source).unwrap() + source.len();
            assert!(
                code.visual_enter_edit(cursor).is_none(),
                "source-island prefix must remain literal: {source:?}"
            );
        }
    }

    #[test]
    fn issue_100_visual_enter_continues_lazy_quote_lines() {
        for (source, expected) in [
            (
                "> Keep\nthese words # Topic",
                "> Keep\nthese words \n> # Topic",
            ),
            (
                "> Outer\n> > Inner\ncontinued # Topic",
                "> Outer\n> > Inner\ncontinued \n> > # Topic",
            ),
        ] {
            let mut document = MarkdownDocument::from_text(source);
            let cursor = source.find('#').unwrap();
            let edit = document.visual_enter_edit(cursor).unwrap();
            document.replace_range(edit.range, &edit.replacement);
            assert_eq!(document.text(), expected);
            assert_eq!(
                edit.selection_after.start,
                document.text().rfind('#').unwrap()
            );
            assert!(edit.selection_after.is_empty());
        }

        let plain = MarkdownDocument::from_text("Alpha\nBeta");
        assert!(plain.visual_enter_edit(9).is_none());
    }

    #[test]
    fn visual_backspace_demotes_top_level_blocks_and_outdents_nested_lists() {
        let cases = [
            ("# 标题", 2, "标题"),
            ("> quote", 2, "quote"),
            ("- item", 2, "item"),
            ("4. item", 3, "item"),
            ("- [x] done", 6, "done"),
        ];
        for (source, cursor, expected) in cases {
            let mut doc = MarkdownDocument::from_text(source);
            let edit = doc
                .visual_backspace_edit(cursor)
                .unwrap_or_else(|| panic!("missing structural Backspace for {source:?}"));
            doc.replace_range(edit.range, &edit.replacement);
            assert_eq!(doc.text(), expected, "source: {source:?}");
            assert_eq!(edit.selection_after, 0..0);
        }

        let mut nested = MarkdownDocument::from_text("  - 项目");
        let edit = nested.visual_backspace_edit(4).unwrap();
        nested.replace_range(edit.range, &edit.replacement);
        assert_eq!(nested.text(), "- 项目");
        assert_eq!(edit.selection_after, 2..2);
        assert!(nested.visual_backspace_edit(nested.text().len()).is_none());
    }

    #[test]
    fn issue_77_plain_paragraph_after_container_gets_blank_boundary() {
        let mut source = MarkdownDocument::from_text("- Tea");
        source.insert_markdown_newline(source.text().len());
        let cursor = source.insert_markdown_newline(source.text().len());
        assert_eq!(source.text(), "- Tea\n\n");
        source.insert(cursor, "Done.");
        assert_eq!(source.text(), "- Tea\n\nDone.");
        assert!(matches!(
            source.preview_blocks().as_slice(),
            [
                PreviewBlock::ListItem { .. },
                PreviewBlock::Paragraph { .. }
            ]
        ));

        let mut visual = MarkdownDocument::from_text("- Tea");
        let edit = visual.visual_enter_edit(visual.text().len()).unwrap();
        visual.replace_range(edit.range, &edit.replacement);
        let edit = visual.visual_enter_edit(visual.text().len()).unwrap();
        visual.replace_range(edit.range, &edit.replacement);
        visual.insert(edit.selection_after.start, "Done.");
        assert_eq!(visual.text(), "- Tea\n\nDone.");

        let mut demoted = MarkdownDocument::from_text("* Tea\n* Note.\n* Cocoa");
        let cursor = demoted.text().find("Note.").unwrap();
        let edit = demoted.visual_backspace_edit(cursor).unwrap();
        demoted.replace_range(edit.range, &edit.replacement);
        assert_eq!(demoted.text(), "* Tea\n\nNote.\n* Cocoa");
        assert!(demoted.preview_blocks().iter().any(|block| matches!(
            block,
            PreviewBlock::Paragraph { text, .. } if text.text == "Note."
        )));

        let mut quote = MarkdownDocument::from_text("> Memo\r\n> ");
        let edit = quote.visual_enter_edit(quote.text().len()).unwrap();
        quote.replace_range(edit.range, &edit.replacement);
        quote.insert(edit.selection_after.start, "Outside.");
        assert_eq!(quote.text(), "> Memo\r\n\r\nOutside.");
    }

    #[test]
    fn visual_structural_edits_demote_quoted_list_before_quote() {
        let mut continued = MarkdownDocument::from_text("> 1. item");
        let edit = continued.visual_enter_edit(continued.text().len()).unwrap();
        continued.replace_range(edit.range, &edit.replacement);
        assert_eq!(continued.text(), "> 1. item\n> 2. ");

        let mut empty = MarkdownDocument::from_text("> 1. ");
        let edit = empty.visual_enter_edit(empty.text().len()).unwrap();
        empty.replace_range(edit.range, &edit.replacement);
        assert_eq!(empty.text(), "> ");
        assert_eq!(edit.selection_after, 2..2);

        let mut demoted = MarkdownDocument::from_text("> 1. item");
        let edit = demoted.visual_backspace_edit(5).unwrap();
        demoted.replace_range(edit.range, &edit.replacement);
        assert_eq!(demoted.text(), "> item");
        assert_eq!(edit.selection_after, 2..2);
        let edit = demoted.visual_backspace_edit(2).unwrap();
        demoted.replace_range(edit.range, &edit.replacement);
        assert_eq!(demoted.text(), "item");
    }

    #[test]
    fn visual_structural_helpers_are_non_mutating_until_applied() {
        let doc = MarkdownDocument::from_text("- item");
        let version = doc.version();
        let blocks = doc.visual_blocks_shared();
        assert!(doc.visual_enter_edit(doc.text().len()).is_some());
        assert!(doc.visual_backspace_edit(2).is_some());
        assert_eq!(doc.version(), version);
        assert!(std::sync::Arc::ptr_eq(&blocks, &doc.visual_blocks_shared()));

        let code = MarkdownDocument::from_text("```text\n- item\n> quote\n```\n");
        let list_cursor = code.text().find("item").unwrap();
        let quote_cursor = code.text().find("quote").unwrap();
        assert!(code.visual_enter_edit(list_cursor).is_none());
        assert!(code.visual_backspace_edit(list_cursor).is_none());
        assert!(code.visual_enter_edit(quote_cursor).is_none());
        assert!(code.visual_backspace_edit(quote_cursor).is_none());
    }

    #[test]
    fn fenced_code_copy_preserves_blank_lines_and_removes_only_fence_margin() {
        let trailing = "```text\none\n\n\n```";
        let block = MarkdownDocument::from_text(trailing).preview_blocks()[0].clone();
        assert_eq!(
            fenced_code_copy_text(trailing, block.source_range().clone()).as_deref(),
            Some("one\n\n\n")
        );

        let indented = "  ```text\n  one\n    two\n  three\n  ```";
        let block = MarkdownDocument::from_text(indented).preview_blocks()[0].clone();
        assert_eq!(
            fenced_code_copy_text(indented, block.source_range().clone()).as_deref(),
            Some("one\n  two\nthree\n")
        );
    }

    #[test]
    fn preview_preserves_nonbreaking_space_paragraphs_and_line_edges() {
        let doc = MarkdownDocument::from_text("Before.\n\n&nbsp;\n\nAfter.");
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 3);
        assert!(matches!(
            &blocks[1],
            PreviewBlock::Paragraph { text, .. } if text.text == "\u{a0}"
        ));

        let doc = MarkdownDocument::from_text("Office  \n&nbsp;&nbsp;Reception");
        let PreviewBlock::Paragraph { text, .. } = &doc.preview_blocks()[0] else {
            panic!("paragraph");
        };
        assert!(text.text.contains("\u{a0}\u{a0}Reception"));
        assert!(doc.render_html_fragment().contains("\u{a0}\u{a0}Reception"));
    }

    #[test]
    fn leading_utf8_bom_is_an_encoding_signature_not_markdown_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("signed.md");
        fs::write(
            &path,
            "\u{feff}# Field notes\n\n## Route\n\nBody: ab\u{feff}cd",
        )
        .unwrap();
        let mut document = MarkdownDocument::open(&path).unwrap();
        assert!(matches!(
            &document.preview_blocks()[0],
            PreviewBlock::Heading { level: 1, text, .. } if text.text == "Field notes"
        ));
        assert_eq!(
            document
                .outline()
                .iter()
                .map(|heading| heading.title.as_str())
                .collect::<Vec<_>>(),
            ["Field notes", "Route"]
        );
        assert!(
            document
                .visual_blocks()
                .iter()
                .any(|block| matches!(block.kind, VisualBlockKind::Heading { level: 1 }))
        );
        assert!(document.visual_blocks().iter().any(|block| {
            matches!(block.kind, VisualBlockKind::Paragraph)
                && block
                    .editable_runs
                    .iter()
                    .any(|run| run.visible_text.contains('\u{feff}'))
        }));

        let end = document.text().len();
        document.replace_range(end..end, "!");
        document.force_save().unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(bytes.ends_with(b"ab\xef\xbb\xbfcd!"));
    }

    #[test]
    fn preview_marks_ordered_list_items() {
        let doc = MarkdownDocument::from_text("1. First\n2. Second");

        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 2);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::ListItem {
                level: 1,
                ordered: true,
                index: Some(1),
                checked: None,
                text,
                ..
            } if text.text == "First"
        ));
        assert!(matches!(
            &blocks[1],
            PreviewBlock::ListItem {
                level: 1,
                ordered: true,
                index: Some(2),
                checked: None,
                text,
                ..
            } if text.text == "Second"
        ));
    }

    #[test]
    fn preview_numbers_ordered_lists_from_start_attribute() {
        let doc = MarkdownDocument::from_text("3. Third\n4. Fourth");
        let indexes: Vec<Option<u64>> = doc
            .preview_blocks()
            .iter()
            .map(|block| match block {
                PreviewBlock::ListItem { index, .. } => *index,
                _ => None,
            })
            .collect();

        assert_eq!(indexes, vec![Some(3), Some(4)]);
    }

    #[test]
    fn preview_keeps_parent_item_of_nested_lists() {
        let doc = MarkdownDocument::from_text("- parent\n  - child");
        let blocks = doc.preview_blocks();

        assert_eq!(blocks.len(), 2);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::ListItem {
                level: 1,
                ordered: false,
                index: None,
                checked: None,
                text,
                ..
            } if text.text == "parent"
        ));
        assert!(matches!(
            &blocks[1],
            PreviewBlock::ListItem {
                level: 2,
                ordered: false,
                index: None,
                checked: None,
                text,
                ..
            } if text.text == "child"
        ));
    }

    #[test]
    fn preview_tracks_inline_styles_for_bold_italic_code_links() {
        let doc = MarkdownDocument::from_text(
            "**bold** *italic* ~~gone~~ `code` [Zed](https://zed.dev) ==mark==",
        );
        let blocks = doc.preview_blocks();
        let PreviewBlock::Paragraph { text: rich, .. } = &blocks[0] else {
            panic!("expected paragraph, got {blocks:?}");
        };

        assert_eq!(rich.text, "bold italic gone code Zed mark");
        let span_for = |needle: &str| {
            rich.spans
                .iter()
                .find(|span| span.text == needle)
                .unwrap_or_else(|| panic!("missing span {needle:?} in {:?}", rich.spans))
        };
        assert!(span_for("bold").style.bold);
        assert!(span_for("italic").style.italic);
        assert!(span_for("gone").style.strikethrough);
        assert!(span_for("code").style.code);
        assert_eq!(span_for("Zed").link.as_deref(), Some("https://zed.dev"));
        assert!(span_for("mark").style.highlight);
        assert!(span_for("bold").link.is_none());
    }

    #[test]
    fn preview_rich_text_concatenates_spans_into_plain_text() {
        let doc = MarkdownDocument::from_text("# Head **strong**\n\n> quoted *soft*\n");
        let blocks = doc.preview_blocks();

        for block in &blocks {
            let rich = match block {
                PreviewBlock::Heading { text, .. } => text,
                PreviewBlock::BlockQuote { children, .. } => {
                    let Some(PreviewBlock::Paragraph { text, .. }) = children.first() else {
                        continue;
                    };
                    text
                }
                _ => continue,
            };
            let joined: String = rich.spans.iter().map(|span| span.text.as_str()).collect();
            assert_eq!(joined, rich.text);
        }
        assert!(matches!(
            &blocks[0],
            PreviewBlock::Heading { level: 1, text, .. } if text.text == "Head strong"
        ));
    }

    #[test]
    fn preview_extracts_markdown_images() {
        let doc = MarkdownDocument::from_text(
            "Intro\n\n![Architecture Diagram](images/arch.png \"System overview\")",
        );

        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 2);
        assert!(matches!(
            &blocks[0],
            PreviewBlock::Paragraph { text, .. } if text.text == "Intro"
        ));
        assert!(matches!(
            &blocks[1],
            PreviewBlock::Image {
                alt,
                url,
                title: Some(title),
                ..
            } if alt == "Architecture Diagram"
                && url == "images/arch.png"
                && title == "System overview"
        ));
    }

    #[test]
    fn preview_preserves_markdown_image_presentation_metadata() {
        let source = "![image](image.png \"Caption {width=50 align=center}\")";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();

        let PreviewBlock::Image {
            presentation: Some(presentation),
            ..
        } = &blocks[0]
        else {
            panic!("expected a standalone Markdown image with presentation metadata");
        };
        assert_eq!(presentation.width_percent, 50);
        assert_eq!(presentation.alignment, ImageAlignment::Center);

        let mixed = MarkdownDocument::from_text(
            "before ![image](image.png \"{width=50 align=right}\") after",
        );
        let PreviewBlock::Paragraph { text, .. } = &mixed.preview_blocks()[0] else {
            panic!("expected a mixed image paragraph");
        };
        let image = text
            .spans
            .iter()
            .find_map(|span| span.image.as_ref())
            .expect("mixed image metadata should stay attached to its inline atom");
        assert_eq!(image.presentation.unwrap().alignment, ImageAlignment::Right);
    }

    #[test]
    fn preview_keeps_mixed_markdown_image_inline_with_trailing_prose() {
        let source = "![image.png](https://example.com/a.png)和其他瀚博半导体商标均为瀚博。";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        assert_eq!(blocks.len(), 1, "got {blocks:?}");
        let PreviewBlock::Paragraph { text, .. } = &blocks[0] else {
            panic!("expected one mixed paragraph, got {blocks:?}");
        };
        assert_eq!(text.text, "和其他瀚博半导体商标均为瀚博。");
        let image = text
            .spans
            .iter()
            .find_map(|span| span.image.as_ref())
            .unwrap_or_else(|| panic!("missing inline image span in {:?}", text.spans));
        assert_eq!(image.alt, "image.png");
        assert_eq!(image.url, "https://example.com/a.png");
        assert!(text.spans.iter().any(
            |span| span.image.is_none() && span.text.contains("和其他瀚博半导体商标均为瀚博。")
        ));

        let hello = MarkdownDocument::from_text("hello ![alt](url) world");
        let blocks = hello.preview_blocks();
        let PreviewBlock::Paragraph { text, .. } = &blocks[0] else {
            panic!("expected mixed paragraph, got {blocks:?}");
        };
        assert_eq!(text.text, "hello  world");
        assert_eq!(
            text.spans
                .iter()
                .filter_map(|span| span.image.as_ref().map(|image| image.url.as_str()))
                .collect::<Vec<_>>(),
            ["url"]
        );
    }

    #[test]
    fn preview_preserves_fragment_bearing_remote_image_destination() {
        let authored =
            "https://mmbiz.qpic.cn/sz_mmbiz_png/example/640?wx_fmt=png&from=appmsg#imgIndex=0";
        let doc = MarkdownDocument::from_text(format!("![Image]({authored})"));

        let blocks = doc.preview_blocks();
        assert!(matches!(
            blocks.as_slice(),
            [PreviewBlock::Image { url, .. }] if url == authored
        ));
    }

    #[test]
    fn preview_renders_extended_inline_markdown_as_readable_text() {
        let doc = MarkdownDocument::from_text(
            "Water H~2~O, ==marked text==, x^2^, :smile:, and https://example.com/docs.",
        );

        let blocks = doc.preview_blocks();
        let PreviewBlock::Paragraph { text: rich, .. } = &blocks[0] else {
            panic!("expected paragraph, got {blocks:?}");
        };

        assert_eq!(
            rich.text,
            "Water H2O, marked text, x2, 🙂, and https://example.com/docs."
        );
        let span_for = |needle: &str| {
            rich.spans
                .iter()
                .find(|span| span.text == needle)
                .unwrap_or_else(|| panic!("missing span {needle:?} in {:?}", rich.spans))
        };
        assert!(span_for("marked text").style.highlight);
        assert!(
            rich.spans
                .iter()
                .any(|span| span.text == "2" && span.style.subscript)
        );
        assert!(
            rich.spans
                .iter()
                .any(|span| span.text == "2" && span.style.superscript)
        );
        assert_eq!(
            span_for("https://example.com/docs").link.as_deref(),
            Some("https://example.com/docs")
        );
    }

    #[test]
    fn preview_trailing_subscript_reaches_preview_spans() {
        let doc = MarkdownDocument::from_text("H~2~");
        let blocks = doc.preview_blocks();
        let PreviewBlock::Paragraph { text: rich, .. } = &blocks[0] else {
            panic!("expected paragraph, got {blocks:?}");
        };
        assert!(
            rich.spans
                .iter()
                .any(|span| span.text == "2" && span.style.subscript),
            "trailing subscript must reach preview spans, got {:?}",
            rich.spans
        );
    }

    #[test]
    fn html_export_trailing_subscript_reaches_sub_element() {
        let html = MarkdownDocument::from_text("H~2~").render_html_fragment();
        assert!(
            html.contains("<sub>2</sub>"),
            "trailing subscript must reach HTML export, got {html}"
        );
    }

    #[test]
    fn html_export_renders_extended_inline_semantics() {
        let doc = MarkdownDocument::from_text(
            "Water H~2~O, ==marked text==, x^2^, :rocket:, and www.example.com.\n\n`==code==`\n\n```text\n==code==\n```",
        );
        let html = doc.render_html_fragment();

        assert!(html.contains("H<sub>2</sub>O"));
        assert!(html.contains("<mark>marked text</mark>"));
        assert!(html.contains("x<sup>2</sup>"));
        assert!(html.contains("🚀"));
        assert!(html.contains("<a href=\"https://www.example.com\">www.example.com</a>"));
        assert!(html.contains("<code>==code==</code>"));
        assert!(html.contains("<pre><code class=\"language-text\">==code==\n</code></pre>"));
    }

    #[test]
    fn footnotes_track_definitions_references_and_extended_text() {
        let doc = MarkdownDocument::from_text(
            "See the note[^details] and again[^details].\n\n[^details]: Footnote with ==mark== and :check:",
        );

        assert_eq!(
            doc.footnotes(),
            vec![Footnote {
                label: "details".into(),
                text: "Footnote with mark and ✅".into(),
                references: 2,
            }]
        );

        let html = doc.render_html_fragment();
        assert!(html.contains("class=\"footnote-reference\""));
        assert!(html.contains("<mark>mark</mark>"));
    }

    #[test]
    fn line_navigation_uses_logical_lines_and_utf8_columns() {
        let doc = MarkdownDocument::from_text("alpha\n中文ab\nz");

        let second_line_b = doc.text().find('b').unwrap();
        assert_eq!(doc.line_start_at(second_line_b), 6);
        assert_eq!(doc.line_end_at(second_line_b), "alpha\n中文ab".len());
        assert_eq!(doc.previous_line_offset(second_line_b), "alp".len());

        let first_line_p = doc.text().find('p').unwrap();
        assert_eq!(doc.next_line_offset(first_line_p), "alpha\n中文".len());
    }

    #[test]
    fn indents_and_outdents_selected_lines() {
        let mut doc = MarkdownDocument::from_text("one\ntwo\nthree");
        let range = 1.."one\ntwo".len();
        let range = doc.indent_lines(range);

        assert_eq!(doc.text(), "    one\n    two\nthree");
        assert_eq!(range, 5.."    one\n    two".len());

        let range = doc.outdent_lines(range);
        assert_eq!(doc.text(), "one\ntwo\nthree");
        assert_eq!(range, 1.."one\ntwo".len());
    }

    #[test]
    fn outdent_removes_up_to_four_spaces_or_one_tab() {
        let mut doc = MarkdownDocument::from_text("  two\n\tthree\nplain");
        doc.outdent_lines(0..doc.text().len());

        assert_eq!(doc.text(), "two\nthree\nplain");
    }

    #[test]
    fn issue_72_partial_indent_selection_endpoints_clamp_to_line_start() {
        let source = "KEEP\n    alpha\n    beta\nTAIL";
        let mut doc = MarkdownDocument::from_text(source);
        let range = doc.outdent_lines(6..24);
        assert_eq!(doc.text(), "KEEP\nalpha\nbeta\nTAIL");
        assert_eq!(range, 5..16);
        assert_eq!(&doc.text()[range.clone()], "alpha\nbeta\n");
        doc.indent_lines(range);
        assert_eq!(doc.text(), source);

        let mut endpoint = MarkdownDocument::from_text("KEEP\n    alpha\nTAIL");
        let range = endpoint.outdent_lines(6..7);
        assert_eq!(endpoint.text(), "KEEP\nalpha\nTAIL");
        assert_eq!(range, 5..5);
    }

    #[test]
    fn outdent_keeps_empty_cursor_range_valid_at_line_start() {
        let mut doc = MarkdownDocument::from_text("top\n    nested");
        let cursor = "top\n".len();
        let range = doc.outdent_lines(cursor..cursor);

        assert_eq!(doc.text(), "top\nnested");
        assert_eq!(range, cursor..cursor);
    }

    #[test]
    fn markdown_format_wraps_and_unwraps_inline_selection() {
        let mut doc = MarkdownDocument::from_text("write text");
        let range = doc.apply_markdown_format(6..10, MarkdownFormat::Bold);

        assert_eq!(doc.text(), "write **text**");
        assert_eq!(range, 8..12);

        let range = doc.apply_markdown_format(range, MarkdownFormat::Bold);
        assert_eq!(doc.text(), "write text");
        assert_eq!(range, 6..10);
    }

    #[test]
    fn issue_63_italic_combines_with_and_unwraps_only_bold_italic_layer() {
        for word in ["draft", "café"] {
            let mut doc = MarkdownDocument::from_text(format!("Review {word} today."));
            let start = "Review ".len();
            let range = doc.apply_markdown_format(start..start + word.len(), MarkdownFormat::Bold);
            assert_eq!(doc.text(), format!("Review **{word}** today."));

            let range = doc.apply_markdown_format(range, MarkdownFormat::Italic);
            assert_eq!(doc.text(), format!("Review ***{word}*** today."));
            let blocks = doc.preview_blocks();
            assert!(blocks.iter().any(|block| {
                match block {
                    PreviewBlock::Paragraph { text, .. } => text
                        .spans
                        .iter()
                        .any(|span| span.text == word && span.style.bold && span.style.italic),
                    _ => false,
                }
            }));

            let range = doc.apply_markdown_format(range, MarkdownFormat::Italic);
            assert_eq!(doc.text(), format!("Review **{word}** today."));
            assert_eq!(&doc.text()[range], word);
        }
    }

    #[test]
    fn issue_68_inline_code_preserves_backticks_and_edge_spaces() {
        for selected in ["a`b", "naïve`note", "`note", "note`", " plan "] {
            let mut doc = MarkdownDocument::from_text(format!("Say {selected} today."));
            let start = "Say ".len();
            let range = doc
                .apply_markdown_format(start..start + selected.len(), MarkdownFormat::InlineCode);
            assert_eq!(&doc.text()[range.clone()], selected);
            let blocks = doc.preview_blocks();
            assert!(
                blocks.iter().any(|block| match block {
                    PreviewBlock::Paragraph { text, .. } => text
                        .spans
                        .iter()
                        .any(|span| span.style.code && span.text == selected),
                    _ => false,
                }),
                "selected text was not one exact code span: {:?}",
                doc.text()
            );

            let restored = doc.apply_markdown_format(range, MarkdownFormat::InlineCode);
            assert_eq!(doc.text(), format!("Say {selected} today."));
            assert_eq!(&doc.text()[restored], selected);
        }
    }

    #[test]
    fn markdown_format_inserts_placeholder_for_empty_inline_selection() {
        let mut doc = MarkdownDocument::new();
        let range = doc.apply_markdown_format(0..0, MarkdownFormat::InlineCode);

        assert_eq!(doc.text(), "`code`");
        assert_eq!(range, 1..5);
        assert!(doc.is_dirty());
    }

    #[test]
    fn markdown_format_inserts_link_and_selects_next_placeholder() {
        let mut selected = MarkdownDocument::from_text("OpenAI");
        let range = selected.apply_markdown_format(0..6, MarkdownFormat::Link);

        assert_eq!(selected.text(), "[OpenAI](url)");
        assert_eq!(range, 9..12);

        let mut empty = MarkdownDocument::new();
        let range = empty.apply_markdown_format(0..0, MarkdownFormat::Link);

        assert_eq!(empty.text(), "[text](url)");
        assert_eq!(range, 1..5);
    }

    #[test]
    fn markdown_format_inserts_image_and_selects_next_placeholder() {
        let mut selected = MarkdownDocument::from_text("Diagram");
        let range = selected.apply_markdown_format(0..7, MarkdownFormat::Image);

        assert_eq!(selected.text(), "![Diagram](image.png)");
        assert_eq!(range, 11..20);

        let mut empty = MarkdownDocument::new();
        let range = empty.apply_markdown_format(0..0, MarkdownFormat::Image);

        assert_eq!(empty.text(), "![alt](image.png)");
        assert_eq!(range, 2..5);
    }

    #[test]
    fn markdown_format_sets_and_toggles_headings() {
        let mut doc = MarkdownDocument::from_text("Title\nBody");
        let range = doc.apply_markdown_format(0..5, MarkdownFormat::Heading(2));

        assert_eq!(doc.text(), "## Title\nBody");
        assert_eq!(range, 0..8);

        let range = doc.apply_markdown_format(range, MarkdownFormat::Heading(2));
        assert_eq!(doc.text(), "Title\nBody");
        assert_eq!(range, 0..5);
    }

    #[test]
    fn markdown_format_paragraph_removes_atx_headings_and_preserves_content_ranges() {
        for level in 1..=6 {
            let prefix = format!("{} ", "#".repeat(level));
            let source = format!("{prefix}标题 Title\nBody");
            let content_start = prefix.len();
            let content_end = content_start + "标题 Title".len();
            let mut doc = MarkdownDocument::from_text(&source);

            let range =
                doc.apply_markdown_format(content_start..content_end, MarkdownFormat::Paragraph);

            assert_eq!(doc.text(), "标题 Title\nBody", "H{level} conversion");
            assert_eq!(&doc.text()[range], "标题 Title", "H{level} selection");
        }

        let mut caret = MarkdownDocument::from_text("### Heading\nBody");
        let range = caret.apply_markdown_format(7..7, MarkdownFormat::Paragraph);
        assert_eq!(caret.text(), "Heading\nBody");
        assert_eq!(range, 3..3);
    }

    #[test]
    fn issue_80_indented_atx_headings_convert_without_literal_hashes() {
        for source in [" # Budget\n\nFollow-up", " #\tBudget\n\nFollow-up"] {
            let mut paragraph = MarkdownDocument::from_text(source);
            let start = source.find("Budget").unwrap();
            let range = paragraph
                .apply_markdown_format(start..start + "Budget".len(), MarkdownFormat::Paragraph);
            assert_eq!(paragraph.text(), "Budget\n\nFollow-up");
            assert_eq!(&paragraph.text()[range.clone()], "Budget");
            assert!(paragraph.outline().is_empty());

            let range = paragraph.apply_markdown_format(range, MarkdownFormat::Heading(2));
            assert_eq!(paragraph.text(), "## Budget\n\nFollow-up");
            assert_eq!(&paragraph.text()[range], "## Budget");
            assert_eq!(paragraph.outline()[0].title, "Budget");
            assert_eq!(paragraph.outline()[0].level, 2);

            let mut heading = MarkdownDocument::from_text(source);
            let range = heading
                .apply_markdown_format(start..start + "Budget".len(), MarkdownFormat::Heading(2));
            assert_eq!(heading.text(), "## Budget\n\nFollow-up");
            assert_eq!(&heading.text()[range], "Budget");
        }
    }

    #[test]
    fn markdown_format_paragraph_only_changes_intersected_atx_heading_lines() {
        let source = "# One\nordinary\n### 标题\n####### not a heading\n##no separator\n    # code";
        let mut doc = MarkdownDocument::from_text(source);
        let selected_start = source.find("One").unwrap();
        let selected_end = source.find("code").unwrap() + "code".len();

        let range =
            doc.apply_markdown_format(selected_start..selected_end, MarkdownFormat::Paragraph);

        assert_eq!(
            doc.text(),
            "One\nordinary\n标题\n####### not a heading\n##no separator\n    # code"
        );
        assert_eq!(
            &doc.text()[range],
            "One\nordinary\n标题\n####### not a heading\n##no separator\n    # code"
        );
    }

    #[test]
    fn markdown_format_paragraph_noop_preserves_version_dirty_state_and_derived_caches() {
        let mut doc = MarkdownDocument::from_text("ordinary paragraph");
        let preview = doc.preview_blocks_shared();
        let visual = doc.visual_blocks_shared();
        let version = doc.version();
        assert!(!doc.is_dirty());

        let range = doc.apply_markdown_format(5..5, MarkdownFormat::Paragraph);

        assert_eq!(range, 5..5);
        assert_eq!(doc.text(), "ordinary paragraph");
        assert_eq!(doc.version(), version);
        assert!(!doc.is_dirty());
        assert!(std::sync::Arc::ptr_eq(
            &preview,
            &doc.preview_blocks_shared()
        ));
        assert!(std::sync::Arc::ptr_eq(&visual, &doc.visual_blocks_shared()));
    }

    #[test]
    fn markdown_format_keeps_partial_line_selection_on_same_text() {
        let mut list = MarkdownDocument::from_text("hello world");
        let range = list.apply_markdown_format(6..11, MarkdownFormat::UnorderedList);
        assert_eq!(list.text(), "- hello world");
        assert_eq!(&list.text()[range.clone()], "world");

        let mut heading = MarkdownDocument::from_text("hello world");
        let range = heading.apply_markdown_format(6..11, MarkdownFormat::Heading(1));
        assert_eq!(heading.text(), "# hello world");
        assert_eq!(&heading.text()[range.clone()], "world");

        let range = heading.apply_markdown_format(range, MarkdownFormat::Heading(1));
        assert_eq!(heading.text(), "hello world");
        assert_eq!(&heading.text()[range], "world");
    }

    #[test]
    fn repro_switch_heading_level_with_cursor_on_heading() {
        // 光标停留在 H1 标题行内（无选区），然后把该行切换为 H2/H3。
        // 文本 "# Title"：offset 5 落在 "Title" 的 'i' 上。切换 marker 长度
        // 变化时光标随之平移：H1 marker 是 2 字节，H{target} 是 target+1 字节。
        for target in [2u8, 3, 4, 5, 6] {
            let mut doc = MarkdownDocument::from_text("# Title\nBody");
            let range = doc.apply_markdown_format(5..5, MarkdownFormat::Heading(target));
            let expected = format!("{} Title\nBody", "#".repeat(target as usize));
            assert_eq!(doc.text(), expected, "switching H1 -> H{target}");
            let expected_cursor = 5 + target as usize - 1;
            assert_eq!(
                range,
                expected_cursor..expected_cursor,
                "cursor for H{target}"
            );
        }

        // 反向：光标在 H3 行（marker 4 字节），切换为 H1/H2，光标左移。
        for target in [1u8, 2] {
            let mut doc = MarkdownDocument::from_text("### Title\nBody");
            let range = doc.apply_markdown_format(7..7, MarkdownFormat::Heading(target));
            let expected = format!("{} Title\nBody", "#".repeat(target as usize));
            assert_eq!(doc.text(), expected, "switching H3 -> H{target}");
            let expected_cursor = (7 + (target as isize - 3)) as usize;
            assert_eq!(
                range,
                expected_cursor..expected_cursor,
                "cursor for H{target}"
            );
        }
    }

    #[test]
    fn markdown_format_prefixes_selected_lines() {
        let mut doc = MarkdownDocument::from_text("one\ntwo");
        let range = doc.apply_markdown_format(0..doc.text().len(), MarkdownFormat::TaskList);

        assert_eq!(doc.text(), "- [ ] one\n- [ ] two");
        assert_eq!(range, 0..doc.text().len());
    }

    #[test]
    fn markdown_format_converts_unordered_list_to_ordered_and_back() {
        let mut doc = MarkdownDocument::from_text("- 列表项1\n- 列表项2\n- 列表项3");
        let range = doc.apply_markdown_format(0..doc.text().len(), MarkdownFormat::OrderedList);

        assert_eq!(doc.text(), "1. 列表项1\n2. 列表项2\n3. 列表项3");
        assert_eq!(range, 0..doc.text().len());

        let range = doc.apply_markdown_format(range, MarkdownFormat::UnorderedList);
        assert_eq!(doc.text(), "- 列表项1\n- 列表项2\n- 列表项3");
        assert_eq!(range, 0..doc.text().len());
    }

    #[test]
    fn markdown_format_toggles_each_list_kind_off_in_place() {
        let mut bullets = MarkdownDocument::from_text("- one\n* two\n+ three");
        let range =
            bullets.apply_markdown_format(0..bullets.text().len(), MarkdownFormat::UnorderedList);
        assert_eq!(bullets.text(), "one\ntwo\nthree");
        assert_eq!(range, 0..bullets.text().len());

        let mut numbers = MarkdownDocument::from_text("1) one\n2. two");
        numbers.apply_markdown_format(0..numbers.text().len(), MarkdownFormat::OrderedList);
        assert_eq!(numbers.text(), "one\ntwo");

        let mut tasks = MarkdownDocument::from_text("- [ ] one\n- [x] two");
        tasks.apply_markdown_format(0..tasks.text().len(), MarkdownFormat::TaskList);
        assert_eq!(tasks.text(), "- one\n- two");
    }

    #[test]
    fn markdown_format_converts_markers_in_place_without_nesting() {
        let mut from_ordered = MarkdownDocument::from_text("1. one\n2. two");
        from_ordered
            .apply_markdown_format(0..from_ordered.text().len(), MarkdownFormat::UnorderedList);
        assert_eq!(from_ordered.text(), "- one\n- two");

        let mut from_tasks = MarkdownDocument::from_text("- [ ] one\n- [x] two");
        from_tasks.apply_markdown_format(0..from_tasks.text().len(), MarkdownFormat::OrderedList);
        assert_eq!(from_tasks.text(), "1. one\n2. two");

        let mut from_bullets = MarkdownDocument::from_text("- one\n- two");
        from_bullets.apply_markdown_format(0..from_bullets.text().len(), MarkdownFormat::TaskList);
        assert_eq!(from_bullets.text(), "- [ ] one\n- [ ] two");
    }

    #[test]
    fn markdown_format_list_toggle_ignores_blank_lines_and_renumbers_content() {
        let mut doc = MarkdownDocument::from_text("- one\n\n- two");
        doc.apply_markdown_format(0..doc.text().len(), MarkdownFormat::UnorderedList);
        assert_eq!(doc.text(), "one\n\ntwo");

        let mut plain = MarkdownDocument::from_text("one\n\ntwo");
        let range = plain.apply_markdown_format(0..plain.text().len(), MarkdownFormat::OrderedList);
        assert_eq!(plain.text(), "1. one\n\n2. two");
        assert_eq!(range, 0..plain.text().len());

        // Applying the same kind to a mixed selection normalizes every
        // non-empty line instead of toggling anything off.
        let mut mixed = MarkdownDocument::from_text("- one\nplain");
        mixed.apply_markdown_format(0..mixed.text().len(), MarkdownFormat::UnorderedList);
        assert_eq!(mixed.text(), "- one\n- plain");
    }

    #[test]
    fn markdown_format_caret_on_empty_line_still_starts_a_list() {
        let mut doc = MarkdownDocument::from_text("intro\n");
        let caret = doc.text().len();
        let range = doc.apply_markdown_format(caret..caret, MarkdownFormat::UnorderedList);
        assert_eq!(doc.text(), "intro\n- ");
        assert_eq!(range, caret + 2..caret + 2);
    }

    #[test]
    fn markdown_format_list_markers_replace_with_caret_and_indent_tracking() {
        let mut doc = MarkdownDocument::from_text("- item\nnext");
        let caret = 3;
        let range = doc.apply_markdown_format(caret..caret, MarkdownFormat::OrderedList);
        assert_eq!(doc.text(), "1. item\nnext");
        assert_eq!(range, 4..4, "caret follows the marker swap");

        let mut toggled = MarkdownDocument::from_text("1. item\nnext");
        let caret = 4;
        let range = toggled.apply_markdown_format(caret..caret, MarkdownFormat::OrderedList);
        assert_eq!(toggled.text(), "item\nnext");
        assert_eq!(range, 1..1, "caret keeps its offset inside the word");

        let mut indented = MarkdownDocument::from_text("  - nested");
        let range = indented.apply_markdown_format(4..4, MarkdownFormat::OrderedList);
        assert_eq!(indented.text(), "  1. nested");
        assert_eq!(range, 5..5, "caret lands after the replacement marker");
    }

    #[test]
    fn issue_81_task_list_format_preserves_overlong_ordered_numbers() {
        let mut long =
            MarkdownDocument::from_text("1234567890. Check shipment status.\n\nFile the receipt.");
        long.apply_markdown_format(0..long.text().len(), MarkdownFormat::TaskList);
        assert_eq!(
            long.text(),
            "- [ ] 1234567890. Check shipment status.\n\n- [ ] File the receipt."
        );

        let mut parenthesized = MarkdownDocument::from_text("1234567890123) Catalog entry.");
        parenthesized
            .apply_markdown_format(0..parenthesized.text().len(), MarkdownFormat::TaskList);
        assert_eq!(parenthesized.text(), "- [ ] 1234567890123) Catalog entry.");

        let mut valid = MarkdownDocument::from_text("123456789. Check shipment status.");
        valid.apply_markdown_format(0..valid.text().len(), MarkdownFormat::TaskList);
        assert_eq!(valid.text(), "- [ ] Check shipment status.");
    }

    #[test]
    fn markdown_format_wraps_selection_in_code_fence() {
        let mut doc = MarkdownDocument::from_text("fn main() {}");
        let range = doc.apply_markdown_format(0..doc.text().len(), MarkdownFormat::CodeFence);

        assert_eq!(doc.text(), "```\nfn main() {}\n```");
        assert_eq!(range, 4.."```\nfn main() {}".len());
    }

    #[test]
    fn issue_74_code_fence_closes_on_its_own_line_before_suffix() {
        for (source, selected, expected) in [
            ("one\ntwo\n# After\n", 0..8, "```\none\ntwo\n```\n# After\n"),
            (
                "one\ntwo tail.\n\n# After\n",
                0..7,
                "```\none\ntwo\n```\n tail.\n\n# After\n",
            ),
        ] {
            let mut doc = MarkdownDocument::from_text(source);
            doc.apply_markdown_format(selected, MarkdownFormat::CodeFence);
            assert_eq!(doc.text(), expected);
            let blocks = doc.preview_blocks();
            assert!(matches!(blocks[0], PreviewBlock::CodeBlock { .. }));
            assert!(blocks.iter().any(|block| matches!(
                block,
                PreviewBlock::Heading { level: 1, text, .. } if text.text == "After"
            )));
        }
    }

    #[test]
    fn issue_75_code_fence_uses_delimiter_longer_than_selected_lines() {
        for source in [
            "Example:\n```md\nfirst\n```\nEnd example.",
            "Example:\n````md\nfirst\n````\nEnd example.",
        ] {
            let mut doc = MarkdownDocument::from_text(source);
            doc.apply_markdown_format(0..source.len(), MarkdownFormat::CodeFence);
            let blocks = doc.preview_blocks();
            assert_eq!(blocks.len(), 1, "{:?}", doc.text());
            match &blocks[0] {
                PreviewBlock::CodeBlock { code, .. } => {
                    assert_eq!(code, source);
                }
                other => panic!("expected one code block, got {other:?}"),
            }
        }

        let mut control = MarkdownDocument::from_text("literal `` line");
        control.apply_markdown_format(0..control.text().len(), MarkdownFormat::CodeFence);
        assert_eq!(control.text(), "```\nliteral `` line\n```");
    }

    #[test]
    fn table_edit_finds_formats_and_adds_rows() {
        let mut doc = MarkdownDocument::from_text(
            "Intro\n\n| Name | Score |\n|---|---|\n| Ada | 10 |\n| Linus | 9 |\n\nDone",
        );
        let cursor = doc.text().find("Ada").unwrap();
        let result = doc.edit_table_at(cursor, TableEdit::AddRow).unwrap();

        assert_eq!(
            doc.table_range_at(result.selected_range.start),
            Some("Intro\n\n".len().."Intro\n\n| Name  | Score |\n| ----- | ----- |\n| Ada   | 10    |\n|       |       |\n| Linus | 9     |".len())
        );
        assert_eq!(
            doc.text(),
            "Intro\n\n| Name  | Score |\n| ----- | ----- |\n| Ada   | 10    |\n|       |       |\n| Linus | 9     |\n\nDone"
        );
        assert_eq!(result.row, 2);
        assert_eq!(result.column, 0);
        assert!(doc.is_dirty());
    }

    #[test]
    fn table_edits_target_exact_non_first_rows_and_columns_and_return_exact_cells() {
        fn assert_result_cell(
            document: &MarkdownDocument,
            result: &TableEditResult,
            row: usize,
            column: usize,
        ) {
            assert_eq!((result.row, result.column), (row, column));
            let field = document
                .visual_editor_field_at(&result.selected_range)
                .expect("table edit result selects an exact visual cell");
            assert_eq!(field.kind, VisualEditorFieldKind::TableCell { row, column });
            assert_eq!(field.source_range, result.selected_range);
        }

        let source = "| H1 | H2 | H3 |\n| :--- | :---: | ---: |\n| a1 | a2 | a3 |\n| b1 | b2 | b3 |\n| c1 | c2 | c3 |";

        let mut add_from_header = MarkdownDocument::from_text(source);
        let header_cursor = add_from_header.text().find("H2").unwrap();
        let result = add_from_header
            .edit_table_at(header_cursor, TableEdit::AddRow)
            .unwrap();
        let parsed = parse_markdown_table(add_from_header.text()).unwrap();
        assert_eq!(parsed.rows[1], vec!["", "", ""]);
        assert_eq!(parsed.rows[2], vec!["a1", "a2", "a3"]);
        assert_result_cell(&add_from_header, &result, 1, 1);

        let mut add_after_body = MarkdownDocument::from_text(source);
        let body_cursor = add_after_body.text().find("b2").unwrap();
        let result = add_after_body
            .edit_table_at(body_cursor, TableEdit::AddRow)
            .unwrap();
        let parsed = parse_markdown_table(add_after_body.text()).unwrap();
        assert_eq!(parsed.rows[2], vec!["b1", "b2", "b3"]);
        assert_eq!(parsed.rows[3], vec!["", "", ""]);
        assert_eq!(parsed.rows[4], vec!["c1", "c2", "c3"]);
        assert_result_cell(&add_after_body, &result, 3, 1);

        let mut delete_body = MarkdownDocument::from_text(source);
        let cursor = delete_body.text().find("b2").unwrap();
        let result = delete_body
            .edit_table_at(cursor, TableEdit::DeleteRow)
            .unwrap();
        let parsed = parse_markdown_table(delete_body.text()).unwrap();
        assert_eq!(
            parsed.rows,
            vec![
                vec!["H1", "H2", "H3"],
                vec!["a1", "a2", "a3"],
                vec!["c1", "c2", "c3"],
            ]
        );
        assert_result_cell(&delete_body, &result, 2, 1);

        let mut move_up = MarkdownDocument::from_text(source);
        let cursor = move_up.text().find("b2").unwrap();
        let result = move_up.edit_table_at(cursor, TableEdit::MoveRowUp).unwrap();
        let parsed = parse_markdown_table(move_up.text()).unwrap();
        assert_eq!(parsed.rows[1], vec!["b1", "b2", "b3"]);
        assert_eq!(parsed.rows[2], vec!["a1", "a2", "a3"]);
        assert_result_cell(&move_up, &result, 1, 1);

        let mut move_down = MarkdownDocument::from_text(source);
        let cursor = move_down.text().find("b2").unwrap();
        let result = move_down
            .edit_table_at(cursor, TableEdit::MoveRowDown)
            .unwrap();
        let parsed = parse_markdown_table(move_down.text()).unwrap();
        assert_eq!(parsed.rows[2], vec!["c1", "c2", "c3"]);
        assert_eq!(parsed.rows[3], vec!["b1", "b2", "b3"]);
        assert_result_cell(&move_down, &result, 3, 1);

        let mut add_column = MarkdownDocument::from_text(source);
        let cursor = add_column.text().find("b2").unwrap();
        let result = add_column
            .edit_table_at(cursor, TableEdit::AddColumn)
            .unwrap();
        let parsed = parse_markdown_table(add_column.text()).unwrap();
        assert_eq!(parsed.rows[2], vec!["b1", "b2", "", "b3"]);
        assert_eq!(
            parsed.alignments,
            vec![
                TableAlignment::Left,
                TableAlignment::Center,
                TableAlignment::Default,
                TableAlignment::Right,
            ]
        );
        assert_result_cell(&add_column, &result, 2, 2);

        let mut delete_column = MarkdownDocument::from_text(source);
        let cursor = delete_column.text().find("b2").unwrap();
        let result = delete_column
            .edit_table_at(cursor, TableEdit::DeleteColumn)
            .unwrap();
        let parsed = parse_markdown_table(delete_column.text()).unwrap();
        assert_eq!(parsed.rows[2], vec!["b1", "b3"]);
        assert_eq!(
            parsed.alignments,
            vec![TableAlignment::Left, TableAlignment::Right]
        );
        assert_result_cell(&delete_column, &result, 2, 1);

        let mut first_body = MarkdownDocument::from_text(source);
        let cursor = first_body.text().find("a2").unwrap();
        assert_eq!(first_body.edit_table_at(cursor, TableEdit::MoveRowUp), None);
        let mut last_body = MarkdownDocument::from_text(source);
        let cursor = last_body.text().find("c2").unwrap();
        assert_eq!(
            last_body.edit_table_at(cursor, TableEdit::MoveRowDown),
            None
        );
        let mut final_column = MarkdownDocument::from_text("| H |\n| --- |\n| v |");
        let cursor = final_column.text().find('v').unwrap();
        assert_eq!(
            final_column.edit_table_at(cursor, TableEdit::DeleteColumn),
            None
        );
    }

    #[test]
    fn table_ranges_track_multiple_source_tables() {
        let doc = MarkdownDocument::from_text(
            "Intro\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\nText\n\n| C | D |\n|---|---|\n| 3 | 4 |",
        );
        let ranges = doc.table_ranges();

        assert_eq!(ranges.len(), 2);
        assert_eq!(
            &doc.text()[ranges[0].clone()],
            "| A | B |\n|---|---|\n| 1 | 2 |"
        );
        assert_eq!(
            &doc.text()[ranges[1].clone()],
            "| C | D |\n|---|---|\n| 3 | 4 |"
        );

        let tables = doc
            .preview_blocks()
            .into_iter()
            .filter_map(|block| match block {
                PreviewBlock::Table { source_range, .. } => Some(source_range),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(tables.len(), 2);
        assert!(
            doc.text()[tables[0].clone()].contains("| A | B |"),
            "preview table range covers the first parser-emitted table"
        );
        assert!(
            doc.text()[tables[1].clone()].contains("| C | D |"),
            "preview table range covers the second parser-emitted table"
        );
        assert!(
            tables.iter().all(|range| !range.is_empty()),
            "preview table ranges must not be empty placeholders"
        );
    }

    #[test]
    fn issue_31_table_format_keeps_adjacent_pipe_prose_and_other_tables() {
        for ending in ["\n", "\r\n"] {
            for prose in ["Notes | choices\n", "備註 | 選項\n更多 | 說明\n"] {
                let prefix = format!(
                    "---\ntitle: example\n---\n\n~~~text\n| Fake | Table |\n| --- | --- |\n~~~\n\n{prose}"
                )
                .replace('\n', ending);
                let table = "| Product | Count |\n| --- | --- |\n| Tea | 2 |".replace('\n', ending);
                let suffix = "\n\nAfter | prose\n\n| Other | Value |\n| --- | --- |\n| A | B |\n"
                    .replace('\n', ending);
                let source = format!("{prefix}{table}{suffix}");
                let mut doc = MarkdownDocument::from_text(&source);
                let at = source.find("Product").unwrap();
                let original_html = doc.render_html_fragment();
                assert_eq!(
                    doc.table_range_at(at),
                    Some(prefix.len()..prefix.len() + table.len())
                );
                for outside in [
                    source.find("Fake").unwrap(),
                    prefix.len() - ending.len() - 1,
                ] {
                    assert_eq!(doc.table_range_at(outside), None);
                    assert!(doc.edit_table_at(outside, TableEdit::Format).is_none());
                    assert_eq!(doc.text(), source);
                }
                let result = doc.edit_table_at(at, TableEdit::Format).unwrap();
                assert_eq!(&doc.text()[..result.table_range.start], prefix);
                assert_eq!(&doc.text()[result.table_range.end..], suffix);
                assert_eq!(&doc.text()[result.selected_range], "Product");
                assert_eq!(doc.render_html_fragment(), original_html);
                if ending == "\r\n" {
                    assert!(!doc.text().replace("\r\n", "").contains('\n'));
                }
            }
        }
    }

    #[test]
    fn table_format_preserves_list_continuation_indentation() {
        let source = "- first\n\n  | Name | Value |\n  | --- | --- |\n  | a | b |\n\n- second\n";
        let mut doc = MarkdownDocument::from_text(source);
        let before = doc.render_html_fragment();
        let offset = source.find("Value").unwrap();
        let result = doc.edit_table_at(offset, TableEdit::Format).unwrap();
        assert_eq!(doc.render_html_fragment(), before);
        assert!(doc.text().starts_with("- first\n\n  | Name"));
        assert!(doc.text().ends_with("\n\n- second\n"));
        assert_eq!(&doc.text()[result.selected_range], "Value");
    }

    #[test]
    fn column_width_comment_is_absorbed_into_the_following_table() {
        let source = "<!-- markion-cols:30,70 -->\n| A | B |\n| --- | --- |\n| 1 | 2 |\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        assert!(
            blocks
                .iter()
                .all(|block| !matches!(block, PreviewBlock::Html { .. })),
            "column-width comments must not remain Html islands"
        );
        let PreviewBlock::Table {
            source_range, rows, ..
        } = &blocks[0]
        else {
            panic!("expected absorbed table");
        };
        assert_eq!(source_range.start, 0);
        assert!(source[source_range.clone()].starts_with("<!-- markion-cols:30,70 -->"));
        assert_eq!(
            authored_table_column_percents(&source[source_range.clone()], 2),
            Some(vec![30, 70])
        );
        let visual = doc.visual_blocks();
        let VisualBlockEditor::Table { cells } = visual[0].editor.as_ref().unwrap() else {
            panic!("expected table editor");
        };
        assert_eq!(&source[cells[0].field.source_range.clone()], "A");
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn table_lookup_excludes_a_width_comment_separated_by_a_link_definition() {
        let prefix = "<!-- markion-cols:30,70 -->\n\n[guide]: /help\n\n";
        let source = format!("{prefix}| A | B |\n| --- | --- |\n| one | two |");
        let mut doc = MarkdownDocument::from_text(&source);
        let at = source.find("one").unwrap();
        assert_eq!(doc.table_range_at(at), Some(prefix.len()..source.len()));
        assert_eq!(doc.table_range_at(0), None);
        doc.edit_table_at(at, TableEdit::Format).unwrap();
        assert!(doc.text().starts_with(prefix));
    }

    #[test]
    fn set_table_column_widths_inserts_and_replaces_comment() {
        let mut doc = MarkdownDocument::from_text("| A | B |\n| --- | --- |\n| 1 | 2 |");
        let cursor = doc.text().find('A').unwrap();
        doc.set_table_column_widths_at(cursor, &[30, 70]).unwrap();
        assert!(
            doc.text()
                .starts_with("<!-- markion-cols:30,70 -->\n| A | B |")
        );
        let cursor = doc.text().find('A').unwrap();
        doc.set_table_column_widths_at(cursor, &[25, 75]).unwrap();
        assert!(
            doc.text()
                .starts_with("<!-- markion-cols:25,75 -->\n| A | B |")
        );
        assert_eq!(doc.text().matches("markion-cols").count(), 1);
    }

    #[test]
    fn add_column_rewrites_existing_width_comment_in_one_mutation() {
        let mut doc = MarkdownDocument::from_text(
            "<!-- markion-cols:40,60 -->\n| A | B |\n| --- | --- |\n| 1 | 2 |",
        );
        let cursor = doc.text().find('A').unwrap();
        doc.edit_table_at(cursor, TableEdit::AddColumn).unwrap();
        assert_eq!(doc.text().matches("markion-cols").count(), 1);
        let comment_line = doc.text().lines().next().unwrap();
        let percents = crate::table::parse_table_column_width_comment(comment_line).unwrap();
        assert_eq!(percents.len(), 3);
        assert_eq!(percents.iter().map(|value| *value as u16).sum::<u16>(), 100);
    }

    #[test]
    fn markdown_format_rejects_cross_cell_table_selection() {
        let source = "| A | B |\n| --- | --- |\n| hello | world |";
        let mut doc = MarkdownDocument::from_text(source);
        let hello = source.find("hello").unwrap();
        let world = source.find("world").unwrap();
        let range = doc.apply_markdown_format(hello..world + 5, MarkdownFormat::Bold);
        assert_eq!(doc.text(), source);
        assert_eq!(range, hello..world + 5);

        let wrapped = doc.apply_markdown_format(hello..hello + 5, MarkdownFormat::Bold);
        assert!(doc.text().contains("| **hello** | world |"));
        assert_eq!(&doc.text()[wrapped.clone()], "hello");
    }

    #[test]
    fn table_ranges_editing_index_includes_one_column_tables() {
        let source = "\
| A | B |
| --- | --- |
| 1 | 2 |

| only-one |
| --- |

| C | D |
| --- | --- |
| 3 | 4 |
";
        let doc = MarkdownDocument::from_text(source);
        let edit_ranges = doc.table_ranges();
        assert_eq!(edit_ranges.len(), 3, "all GFM column counts stay editable");
        assert!(source[edit_ranges[0].clone()].contains("| A | B |"));
        assert!(source[edit_ranges[1].clone()].contains("only-one"));
        assert!(source[edit_ranges[2].clone()].contains("| C | D |"));
        assert!(!source[edit_ranges[0].clone()].contains("only-one"));
        assert!(!source[edit_ranges[2].clone()].contains("only-one"));

        let preview_headers: Vec<String> = doc
            .preview_blocks()
            .iter()
            .filter_map(|block| match block {
                PreviewBlock::Table { rows, .. } => Some(rows[0][0].text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(preview_headers, ["A", "only-one", "C"]);
    }

    fn structure_rows(doc: &MarkdownDocument, table_index: usize) -> Vec<Vec<String>> {
        let range = doc.table_ranges()[table_index].clone();
        parse_markdown_table(&doc.text()[range]).unwrap().rows
    }

    fn structure_alignments(doc: &MarkdownDocument) -> Vec<TableAlignment> {
        let range = doc.table_ranges()[0].clone();
        parse_markdown_table(&doc.text()[range]).unwrap().alignments
    }

    const STRUCTURE_TABLE: &str = "Intro\n\n| H1 | H2 | H3 |\n| :--- | :---: | ---: |\n| a1 | a2 | a3 |\n| b1 | b2 | b3 |\n| c1 | c2 | c3 |\n\nAfter";

    fn structure_edit(edit: TableStructureEdit) -> (MarkdownDocument, Option<TableEditResult>) {
        let mut doc = MarkdownDocument::from_text(STRUCTURE_TABLE);
        let offset = doc.text().find("| H1").unwrap();
        let result = doc.edit_table_structure_at(offset, edit);
        (doc, result)
    }

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|cell| cell.to_string()).collect()
    }

    #[test]
    fn table_structure_row_edits_target_explicit_indices() {
        let (doc, result) = structure_edit(TableStructureEdit::InsertRow { at: 2 });
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows[2], row(&["", "", ""]));
        assert_eq!(rows[3], row(&["b1", "b2", "b3"]));
        let result = result.unwrap();
        assert_eq!((result.row, result.column), (2, 0));
        assert_eq!(
            doc.table_range_at(result.selected_range.start),
            Some(result.table_range.clone())
        );

        let (doc, _) = structure_edit(TableStructureEdit::InsertRow { at: 4 });
        assert_eq!(structure_rows(&doc, 0)[4], row(&["", "", ""]));

        let (doc, _) = structure_edit(TableStructureEdit::DuplicateRow(1));
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows[1], rows[2]);
        assert_eq!(rows.len(), 5);

        let (doc, _) = structure_edit(TableStructureEdit::ClearRow(2));
        assert_eq!(structure_rows(&doc, 0)[2], row(&["", "", ""]));

        let (doc, _) = structure_edit(TableStructureEdit::ClearRow(0));
        assert_eq!(structure_rows(&doc, 0)[0], row(&["", "", ""]));

        let (doc, result) = structure_edit(TableStructureEdit::DeleteRow(3));
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2], row(&["b1", "b2", "b3"]));
        assert_eq!(result.unwrap().row, 2);

        let (doc, result) = structure_edit(TableStructureEdit::MoveRow { from: 3, to: 1 });
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows[1], row(&["c1", "c2", "c3"]));
        assert_eq!(rows[2], row(&["a1", "a2", "a3"]));
        assert_eq!(rows[3], row(&["b1", "b2", "b3"]));
        assert_eq!(result.unwrap().row, 1);

        let (doc, _) = structure_edit(TableStructureEdit::MoveRow { from: 1, to: 3 });
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows[1], row(&["b1", "b2", "b3"]));
        assert_eq!(rows[3], row(&["a1", "a2", "a3"]));
        assert!(doc.text().starts_with("Intro\n\n") && doc.text().ends_with("\n\nAfter"));
    }

    #[test]
    fn table_structure_edits_protect_the_header_and_reject_out_of_range() {
        for edit in [
            TableStructureEdit::InsertRow { at: 0 },
            TableStructureEdit::InsertRow { at: 5 },
            TableStructureEdit::DuplicateRow(0),
            TableStructureEdit::DeleteRow(0),
            TableStructureEdit::DeleteRow(4),
            TableStructureEdit::MoveRow { from: 0, to: 1 },
            TableStructureEdit::MoveRow { from: 1, to: 0 },
            TableStructureEdit::MoveRow { from: 2, to: 2 },
            TableStructureEdit::ClearRow(4),
            TableStructureEdit::InsertColumn { at: 4 },
            TableStructureEdit::DuplicateColumn(3),
            TableStructureEdit::ClearColumn(3),
            TableStructureEdit::DeleteColumn(3),
            TableStructureEdit::MoveColumn { from: 0, to: 3 },
            TableStructureEdit::MoveColumn { from: 1, to: 1 },
            TableStructureEdit::AlignColumn {
                column: 3,
                alignment: TableAlignment::Left,
            },
        ] {
            let mut doc = MarkdownDocument::from_text(STRUCTURE_TABLE);
            let before = doc.version();
            let offset = doc.text().find("| H1").unwrap();
            assert!(
                doc.edit_table_structure_at(offset, edit).is_none(),
                "{edit:?} must be rejected"
            );
            assert_eq!(doc.text(), STRUCTURE_TABLE, "{edit:?} must not mutate");
            assert_eq!(doc.version(), before);
        }

        let mut single = MarkdownDocument::from_text("| A |\n| --- |\n| 1 |");
        assert!(
            single
                .edit_table_structure_at(0, TableStructureEdit::DeleteColumn(0))
                .is_none()
        );
    }

    #[test]
    fn table_structure_column_edits_keep_alignments_with_their_columns() {
        use TableAlignment::{Center, Default, Left, Right};

        let (doc, result) = structure_edit(TableStructureEdit::InsertColumn { at: 1 });
        let rows = structure_rows(&doc, 0);
        assert_eq!(rows[0], row(&["H1", "", "H2", "H3"]));
        assert_eq!(structure_alignments(&doc), [Left, Default, Center, Right]);
        assert_eq!(result.unwrap().column, 1);

        let (doc, _) = structure_edit(TableStructureEdit::InsertColumn { at: 3 });
        assert_eq!(structure_rows(&doc, 0)[1], row(&["a1", "a2", "a3", ""]));

        let (doc, _) = structure_edit(TableStructureEdit::DuplicateColumn(1));
        assert_eq!(structure_rows(&doc, 0)[2], row(&["b1", "b2", "b2", "b3"]));
        assert_eq!(structure_alignments(&doc), [Left, Center, Center, Right]);

        let (doc, _) = structure_edit(TableStructureEdit::ClearColumn(2));
        assert_eq!(structure_rows(&doc, 0)[0], row(&["H1", "H2", ""]));
        assert_eq!(structure_alignments(&doc), [Left, Center, Right]);

        let (doc, result) = structure_edit(TableStructureEdit::DeleteColumn(2));
        assert_eq!(structure_rows(&doc, 0)[3], row(&["c1", "c2"]));
        assert_eq!(structure_alignments(&doc), [Left, Center]);
        assert_eq!(result.unwrap().column, 1);

        let (doc, _) = structure_edit(TableStructureEdit::MoveColumn { from: 0, to: 2 });
        assert_eq!(structure_rows(&doc, 0)[0], row(&["H2", "H3", "H1"]));
        assert_eq!(structure_alignments(&doc), [Center, Right, Left]);

        let (doc, _) = structure_edit(TableStructureEdit::AlignColumn {
            column: 1,
            alignment: Default,
        });
        assert_eq!(structure_alignments(&doc), [Left, Default, Right]);
    }

    #[test]
    fn table_structure_column_edits_rewrite_the_width_comment_in_one_mutation() {
        let source =
            "<!-- markion-cols:20,30,50 -->\n| A | B | C |\n| --- | --- | --- |\n| 1 | 2 | 3 |";
        let edit = |edit| {
            let mut doc = MarkdownDocument::from_text(source);
            let offset = doc.text().find("| A").unwrap();
            let before = doc.version();
            doc.edit_table_structure_at(offset, edit).unwrap();
            assert_eq!(doc.version(), before + 1, "{edit:?} is one mutation");
            doc.text().lines().next().unwrap().to_string()
        };
        assert_eq!(
            edit(TableStructureEdit::MoveColumn { from: 0, to: 2 }),
            "<!-- markion-cols:30,50,20 -->"
        );
        assert_eq!(
            edit(TableStructureEdit::InsertColumn { at: 3 })
                .matches(',')
                .count(),
            3
        );
        assert_eq!(
            edit(TableStructureEdit::DuplicateColumn(0))
                .matches(',')
                .count(),
            3
        );
        assert_eq!(
            edit(TableStructureEdit::DeleteColumn(0))
                .matches(',')
                .count(),
            1
        );
        assert_eq!(
            edit(TableStructureEdit::ClearColumn(0)),
            "<!-- markion-cols:20,30,50 -->"
        );
    }

    #[test]
    fn issue_48_deleting_to_one_column_removes_stale_widths() {
        let source =
            "<!-- markion-cols:37,63 -->\n| Cedar | Larch |\n| :--- | ---: |\n| twelve | nine |";
        let mut doc = MarkdownDocument::from_text(source);
        let offset = doc.text().find("| Cedar").unwrap();
        let version = doc.version();
        doc.edit_table_structure_at(offset, TableStructureEdit::DeleteColumn(0))
            .unwrap();
        assert_eq!(doc.version(), version + 1);
        assert!(!doc.text().contains("markion-cols"), "{}", doc.text());
        assert_eq!(structure_rows(&doc, 0)[0], row(&["Larch"]));
        assert_eq!(structure_alignments(&doc), [TableAlignment::Right]);

        let offset = doc.text().find("| Larch").unwrap();
        doc.edit_table_structure_at(offset, TableStructureEdit::InsertColumn { at: 1 })
            .unwrap();
        assert!(!doc.text().contains("markion-cols"), "{}", doc.text());
        assert_eq!(structure_rows(&doc, 0)[0], row(&["Larch", ""]));
        assert_eq!(structure_rows(&doc, 0)[1], row(&["nine", ""]));
        assert_eq!(
            structure_alignments(&doc),
            [TableAlignment::Right, TableAlignment::Default]
        );
    }

    #[test]
    fn table_structure_edits_are_isolated_to_the_addressed_table() {
        let source = "| A | B |\n| --- | --- |\n| 1 | 2 |\n\n| X | Y |\n| --- | --- |\n| 7 | 8 |";
        let mut doc = MarkdownDocument::from_text(source);
        let second = doc.text().find("| X").unwrap();
        doc.edit_table_structure_at(second, TableStructureEdit::InsertRow { at: 2 })
            .unwrap();
        assert!(
            doc.text()
                .starts_with("| A | B |\n| --- | --- |\n| 1 | 2 |\n\n")
        );
        assert_eq!(structure_rows(&doc, 1).len(), 3);
    }

    #[test]
    fn edit_table_at_targets_the_caret_two_column_table() {
        let mut doc = MarkdownDocument::from_text(
            "| Left | L |\n| --- | --- |\n| keep | me |\n\n| cmd |\n| --- |\n\n| Right | R |\n| --- | --- |\n| Ada | 10 |\n",
        );
        let cursor = doc.text().find("Ada").unwrap();
        let result = doc.edit_table_at(cursor, TableEdit::AddRow).unwrap();

        assert!(
            doc.text()[result.table_range.clone()].contains("Ada"),
            "edit must stay inside the caret's two-column table"
        );
        assert!(
            !doc.text()[result.table_range.clone()].contains("keep"),
            "must not mutate the earlier two-column table"
        );
        assert!(
            doc.text().contains("| keep | me |") || doc.text().contains("| keep"),
            "the neighbor two-column table must remain"
        );
        assert!(doc.text().contains("cmd"), "one-column table must remain");
        assert_eq!(
            doc.text()[result.table_range.clone()]
                .matches("Ada")
                .count(),
            1
        );
        let right_table = &doc.text()[result.table_range.clone()];
        assert!(
            right_table
                .lines()
                .filter(|line| line.contains('|'))
                .count()
                >= 4,
            "AddRow should grow the caret's table, got {right_table:?}"
        );
    }

    #[test]
    fn list_item_with_nested_table_stays_in_document_order() {
        let source = "- first\n\n  | A | B |\n  | --- | --- |\n  | 1 | 2 |\n\n- second\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        let kinds = blocks
            .iter()
            .map(|block| match block {
                PreviewBlock::ListItem { .. } => "item",
                PreviewBlock::Table { .. } => "table",
                _ => "other",
            })
            .collect::<Vec<_>>();
        assert!(
            kinds
                .windows(3)
                .any(|window| window == ["item", "table", "item"]),
            "nested table should sit between its item and the next item, got {kinds:?}"
        );

        let table_index = blocks
            .iter()
            .position(|block| matches!(block, PreviewBlock::Table { .. }))
            .expect("nested table");
        let item_index = table_index
            .checked_sub(1)
            .filter(|&index| matches!(blocks[index], PreviewBlock::ListItem { .. }))
            .expect("list item before nested table");
        assert!(
            blocks[item_index].source_range().end <= blocks[table_index].source_range().start,
            "list item must not swallow the nested table: {:?} then {:?}",
            blocks[item_index].source_range(),
            blocks[table_index].source_range()
        );
        assert!(!blocks[table_index].source_range().is_empty());
        assert!(source[blocks[table_index].source_range().clone()].contains("| A | B |"));
    }

    #[test]
    fn mixed_one_and_multi_column_tables_keep_authored_order() {
        // Compact shape of the VA16 hoist bug: ordinary 2-col tables, then
        // one-column `| command |\n| --- |` tables that `table_ranges()` skips,
        // then later Dies result tables. Those later tables must not land at
        // offset 0 between the leading H2 and H3.
        let source = "\
## 1. Preface

### 1.1 Purpose

Intro.

### 1.2 Versions

| Version | Note |
| --- | --- |
| 01 | First |

## 2. Setup

| Name | Value |
| --- | --- |
| OS | Ubuntu |

| vasmi setconfig dpm=enable -d all |
| --- |

| cd /home/username |
| --- |

## 3. Results

| Dies | Throughput (qps) |
| --- | --- |
| 0-3 | 3971.93 |

| Dies | Throughput (qps) |
| --- | --- |
| 0-3 | 19023.2 |
";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();

        let h2 = blocks.iter().position(|block| {
            matches!(
                block,
                PreviewBlock::Heading {
                    level: 2,
                    text,
                    ..
                } if text.text == "1. Preface"
            )
        });
        let h3 = blocks.iter().position(|block| {
            matches!(
                block,
                PreviewBlock::Heading {
                    level: 3,
                    text,
                    ..
                } if text.text == "1.1 Purpose"
            )
        });
        let (h2, h3) = (h2.expect("H2"), h3.expect("H3"));
        assert!(h2 < h3);
        assert!(
            blocks[h2 + 1..h3]
                .iter()
                .all(|block| !matches!(block, PreviewBlock::Table { .. })),
            "no table between leading H2 and H3 when the source gap is only whitespace, got {:?}",
            blocks[h2 + 1..h3]
                .iter()
                .map(|block| format!("{:?}", std::mem::discriminant(block)))
                .collect::<Vec<_>>()
        );

        let tables: Vec<&PreviewBlock> = blocks
            .iter()
            .filter(|block| matches!(block, PreviewBlock::Table { .. }))
            .collect();
        assert_eq!(tables.len(), 6, "expected six GFM tables, got {tables:?}");

        let headers: Vec<String> = tables
            .iter()
            .map(|block| match block {
                PreviewBlock::Table { rows, .. } => rows[0][0].text.clone(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            headers,
            [
                "Version",
                "Name",
                "vasmi setconfig dpm=enable -d all",
                "cd /home/username",
                "Dies",
                "Dies",
            ]
        );

        for table in &tables {
            let range = table.source_range();
            assert!(!range.is_empty(), "table source_range must not be 0..0");
            match table {
                PreviewBlock::Table { rows, .. } => {
                    let header = &rows[0][0].text;
                    assert!(
                        source[range.clone()].contains(header),
                        "source[{range:?}] should contain header {header:?}, got {:?}",
                        &source[range.clone()]
                    );
                }
                _ => unreachable!(),
            }
        }

        let dies_ranges: Vec<_> = tables
            .iter()
            .filter_map(|block| match block {
                PreviewBlock::Table {
                    rows, source_range, ..
                } if rows[0][0].text == "Dies" => Some(source_range.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(dies_ranges.len(), 2);
        assert!(
            dies_ranges.iter().all(|range| range.start > 0),
            "Dies tables must not be assigned offset 0, got {dies_ranges:?}"
        );
        assert!(source[dies_ranges[0].clone()].contains("3971.93"));
        assert!(source[dies_ranges[1].clone()].contains("19023.2"));
        assert!(
            source[tables[2].source_range().clone()].contains("vasmi"),
            "one-column command table should keep its authored range"
        );
    }

    #[test]
    fn preview_blocks_carry_source_ranges_for_common_blocks() {
        let source = "# Heading\n\nParagraph text.\n\n- list item\n\n```rs\nlet x = 1;\n```\n\n> quote\n\n---\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        assert!(
            blocks.iter().all(|block| !block.source_range().is_empty()),
            "every content block should expose a non-empty source_range"
        );

        let heading = blocks.iter().find_map(|block| match block {
            PreviewBlock::Heading { source_range, .. } => Some(source_range.clone()),
            _ => None,
        });
        let paragraph = blocks.iter().find_map(|block| match block {
            PreviewBlock::Paragraph { source_range, .. } => Some(source_range.clone()),
            _ => None,
        });
        let list = blocks.iter().find_map(|block| match block {
            PreviewBlock::ListItem { source_range, .. } => Some(source_range.clone()),
            _ => None,
        });
        let code = blocks.iter().find_map(|block| match block {
            PreviewBlock::CodeBlock { source_range, .. } => Some(source_range.clone()),
            _ => None,
        });
        let quote = blocks.iter().find_map(|block| match block {
            PreviewBlock::BlockQuote { source_range, .. } => Some(source_range.clone()),
            _ => None,
        });
        let rule = blocks.iter().find_map(|block| match block {
            PreviewBlock::Rule { source_range } => Some(source_range.clone()),
            _ => None,
        });

        assert_eq!(source[heading.expect("heading")].trim(), "# Heading");
        assert_eq!(
            source[paragraph.expect("paragraph")].trim(),
            "Paragraph text."
        );
        assert!(source[list.expect("list")].contains("list item"));
        assert!(source[code.expect("code")].contains("let x = 1;"));
        assert!(source[quote.expect("quote")].contains("quote"));
        assert_eq!(source[rule.expect("rule")].trim(), "---");
    }

    #[test]
    fn list_item_with_nested_fenced_code_stays_in_document_order() {
        let source = "- first item with [link](https://example.com)\n    \n    ```\n    export A=1\n    ```\n    \n- second item\n    \n    ```\n    export B=2\n    ```\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();

        let kinds = blocks
            .iter()
            .map(|block| match block {
                PreviewBlock::ListItem { .. } => "item",
                PreviewBlock::CodeBlock { .. } => "code",
                _ => "other",
            })
            .collect::<Vec<_>>();
        assert_eq!(kinds, ["item", "code", "item", "code"]);

        for pair in blocks.windows(2) {
            assert!(
                pair[0].source_range().end <= pair[1].source_range().start,
                "a list item's range must not swallow the nested block that follows it: {:?} then {:?}",
                pair[0].source_range(),
                pair[1].source_range()
            );
        }
        assert_eq!(blocks[0].plain_text(), "first item with link");
        assert_eq!(blocks[2].plain_text(), "second item");
    }

    #[test]
    fn list_nested_blocks_record_list_depth() {
        // The reported defect fixture: five spaces after the nested marker make
        // CommonMark parse the content as an indented code block inside the
        // nested item. The block stream keeps document order and the code
        // block records the two enclosing list levels so renderers indent it.
        let source = "1.  Item 1\n2. Item 2\n    1.     Sub item 1\n    2. sub item 2\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        let rendered = blocks
            .iter()
            .map(|block| match block {
                PreviewBlock::ListItem { level, index, .. } => {
                    format!("item L{level} #{}", index.unwrap_or(1))
                }
                PreviewBlock::CodeBlock {
                    code, list_depth, ..
                } => {
                    format!("code d{list_depth}: {code}")
                }
                _ => "other".to_string(),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            rendered,
            [
                "item L1 #1",
                "item L1 #2",
                "item L2 #1",
                "code d2: Sub item 1",
                "item L2 #2",
            ],
            "got {rendered:?}"
        );

        // A fence nested in a single-level list records depth 1; a top-level
        // fence records depth 0; a table nested in a list records depth 1.
        let source = "- item\n\n  ```sh\n  export A=1\n  ```\n";
        let doc = MarkdownDocument::from_text(source);
        let depth = doc
            .preview_blocks()
            .iter()
            .find_map(|block| match block {
                PreviewBlock::CodeBlock { list_depth, .. } => Some(*list_depth),
                _ => None,
            })
            .expect("nested fence");
        assert_eq!(depth, 1);

        let doc = MarkdownDocument::from_text("```\ntop\n```\n");
        let PreviewBlock::CodeBlock { list_depth, .. } = &doc.preview_blocks()[0] else {
            panic!("expected top-level code block");
        };
        assert_eq!(*list_depth, 0);

        let source = "- item\n\n  | A | B |\n  | - | - |\n  | 1 | 2 |\n";
        let doc = MarkdownDocument::from_text(source);
        let depth = doc
            .preview_blocks()
            .iter()
            .find_map(|block| match block {
                PreviewBlock::Table { list_depth, .. } => Some(*list_depth),
                _ => None,
            })
            .expect("nested table");
        assert_eq!(depth, 1);
    }

    #[test]
    fn list_item_with_nested_html_image_stays_in_document_order() {
        let source =
            "- logo\n\n  <p align=\"center\"><img src=\"x.png\" alt=\"X\"></p>\n\n- next\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        let kinds = blocks
            .iter()
            .map(|block| match block {
                PreviewBlock::ListItem { .. } => "item",
                PreviewBlock::Html { .. } => "html",
                _ => "other",
            })
            .collect::<Vec<_>>();
        assert!(
            kinds.iter().any(|kind| *kind == "html"),
            "nested HTML image should be its own Html block, got {kinds:?}"
        );
        for pair in blocks.windows(2) {
            assert!(
                pair[0].source_range().end <= pair[1].source_range().start,
                "list item must not swallow nested HTML: {:?} then {:?}",
                pair[0].source_range(),
                pair[1].source_range()
            );
        }
        assert!(
            html_preview_parts(
                match &blocks.iter().find_map(|block| match block {
                    PreviewBlock::Html { html, .. } => Some(html.as_str()),
                    _ => None,
                }) {
                    Some(html) => html,
                    None => panic!("missing html block"),
                }
            )
            .iter()
            .any(|part| matches!(part, HtmlPreviewPart::Image { url, .. } if url == "x.png")),
            "nested HTML block should render the image"
        );
    }

    #[test]
    fn blockquote_html_only_image_is_an_html_child() {
        let source = "> <p align=\"center\"><img src=\"q.png\" alt=\"Q\"></p>\n";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks();
        let PreviewBlock::BlockQuote { children, .. } = &blocks[0] else {
            panic!("expected blockquote, got {:?}", blocks[0]);
        };
        assert!(
            children.iter().any(
                |child| matches!(child, PreviewBlock::Html { html, .. } if html.contains("q.png"))
            ),
            "quote should keep HTML image as an Html child, got {children:?}"
        );
    }

    #[test]
    fn table_edit_deletes_columns_and_moves_data_rows() {
        let mut doc = MarkdownDocument::from_text(
            "| A | B | C |\n| --- | --- | --- |\n| 1 | 2 | 3 |\n| 4 | 5 | 6 |",
        );
        let cursor = doc.text().find('2').unwrap();
        doc.edit_table_at(cursor, TableEdit::DeleteColumn).unwrap();

        assert_eq!(
            doc.text(),
            "| A   | C   |\n| --- | --- |\n| 1   | 3   |\n| 4   | 6   |"
        );

        let cursor = doc.text().find('1').unwrap();
        let result = doc.edit_table_at(cursor, TableEdit::MoveRowDown).unwrap();

        assert_eq!(
            doc.text(),
            "| A   | C   |\n| --- | --- |\n| 4   | 6   |\n| 1   | 3   |"
        );
        assert_eq!(result.row, 2);
    }

    #[test]
    fn table_edit_preserves_column_alignment_markers() {
        let mut doc =
            MarkdownDocument::from_text("| A | B | C |\n| :--- | :---: | ---: |\n| 1 | 2 | 3 |");
        let cursor = doc.text().find('2').unwrap();
        doc.edit_table_at(cursor, TableEdit::Format).unwrap();

        assert_eq!(
            doc.text(),
            "| A   | B   | C   |\n| :--- | :---: | ---: |\n| 1   | 2   | 3   |"
        );

        let cursor = doc.text().find('2').unwrap();
        doc.edit_table_at(cursor, TableEdit::DeleteColumn).unwrap();
        assert_eq!(doc.text(), "| A   | C   |\n| :--- | ---: |\n| 1   | 3   |");
    }

    #[test]
    fn table_edit_handles_utf8_cursor_boundaries() {
        let mut doc = MarkdownDocument::from_text("| 名 | 值 |\n|---|---|\n| 文 | 1 |");
        let cursor_inside_utf8 = doc.text().find("文").unwrap() + 1;

        let result = doc
            .edit_table_at(cursor_inside_utf8, TableEdit::AddColumn)
            .unwrap();

        assert_eq!(
            doc.text(),
            "| 名   |     | 值   |\n| --- | --- | --- |\n| 文   |     | 1   |"
        );
        assert_eq!((result.row, result.column), (1, 1));
        assert!(doc.text().is_char_boundary(result.selected_range.start));
        assert!(doc.text().is_char_boundary(result.selected_range.end));
    }

    #[test]
    fn table_edit_returns_none_outside_tables_or_invalid_moves() {
        let mut doc = MarkdownDocument::from_text("A | B but not a table");
        assert_eq!(doc.edit_table_at(0, TableEdit::Format), None);

        let mut table = MarkdownDocument::from_text("| A | B |\n|---|---|\n| 1 | 2 |");
        let cursor = table.text().find('1').unwrap();
        assert_eq!(table.edit_table_at(cursor, TableEdit::MoveRowUp), None);
    }

    #[test]
    fn paragraph_range_tracks_current_focus_block() {
        let doc = MarkdownDocument::from_text(
            "# Title\n\nFirst paragraph.\nStill first.\n\nSecond 文本.",
        );

        let first = doc.text().find("Still").unwrap();
        assert_eq!(
            doc.paragraph_range_at(first),
            "# Title\n\n".len().."# Title\n\nFirst paragraph.\nStill first.".len()
        );

        let second_inside_utf8 = doc.text().find("文本").unwrap() + 1;
        assert_eq!(
            doc.paragraph_range_at(second_inside_utf8),
            "# Title\n\nFirst paragraph.\nStill first.\n\n".len()..doc.text().len()
        );
    }

    #[test]
    fn issue_32_paragraph_range_keeps_original_offsets_with_mixed_endings() {
        let text = "first\r\n \t\n第二段\r\n續行\n\r\nlast\r\n";
        let doc = MarkdownDocument::from_text(text);
        let start = text.find('第').unwrap();
        let end = text.find("\n\r\nlast").unwrap();
        for offset in [start, start + 1, end] {
            assert_eq!(doc.paragraph_range_at(offset), start..end);
        }
        let last = text.find("last").unwrap();
        assert_eq!(doc.paragraph_range_at(text.len()), last..last + 4);
    }

    #[test]
    fn view_mode_cycles_through_all_modes() {
        assert_eq!(ViewMode::default_mode(), ViewMode::VisualEdit);
        assert_eq!(ViewMode::default(), ViewMode::VisualEdit);
        assert_eq!(ViewMode::Edit.next(), ViewMode::VisualEdit);
        assert_eq!(ViewMode::VisualEdit.next(), ViewMode::Split);
        assert_eq!(ViewMode::Split.next(), ViewMode::Read);
        assert_eq!(ViewMode::Read.next(), ViewMode::Edit);
    }

    #[test]
    fn outline_tracks_source_offsets_and_current_heading() {
        let doc = MarkdownDocument::from_text("---\ntitle: Doc\n---\n# One\n\nText\n\n## Two");
        let outline = doc.outline();

        assert_eq!(outline[0].title, "One");
        assert_eq!(outline[0].offset, "---\ntitle: Doc\n---\n".len());
        assert_eq!(outline[1].title, "Two");
        assert_eq!(
            doc.current_heading_index(doc.text().find("Text").unwrap()),
            Some(0)
        );
        assert_eq!(
            doc.current_heading_index(doc.text().find("## Two").unwrap()),
            Some(1)
        );
    }

    #[test]
    fn merged_and_standalone_outline_paths_agree() {
        // The outline is produced two ways — folded into `derive_preview_and_outline`
        // (used when the preview parses) and via `compute_outline_only` (the
        // Edit-mode fallback). They must be byte-identical. Exercise headings
        // with front matter, inline code, styling, and an image (whose alt text
        // both paths must fold into the title) to stress the accumulation.
        let source = "---\ntitle: T\n---\n\
             # Plain heading\n\ntext\n\n\
             ## Sub `code` and **bold**\n\n\
             ### With ![alt words](img.png) image\n\nbody\n";

        // `outline()` after a preview parse returns the derive-produced outline.
        let derived = MarkdownDocument::from_text(source);
        let _ = derived.preview_blocks_shared();
        let via_derive = derived.outline();

        // A fresh document with no preview parse takes the heading-only path.
        let standalone = MarkdownDocument::from_text(source);
        let via_standalone = standalone.outline();

        assert_eq!(via_derive, via_standalone);
        // Sanity: the image alt text is part of the title on both paths.
        assert_eq!(via_derive[2].title, "With alt words image");
    }

    #[test]
    fn outline_keeps_formula_labels_and_existing_anchors() {
        let source = "# Why $\\boldsymbol{x}$ grows {#powers}\n\n\
                      ## Rate $\\alpha$ after $x$\n\n\
                      ## $\\frac{1}{2}$\n";
        let document = MarkdownDocument::from_text(source);
        let outline = document.outline();
        let (_, combined) = MarkdownDocument::derive_preview_and_outline(source);
        assert_eq!(outline, combined);
        assert_eq!(outline[0].title, "Why x grows");
        assert_eq!(outline[0].anchor, "powers");
        assert_eq!(outline[1].title, "Rate α after x");
        assert_eq!(outline[1].anchor, "rate-after");
        assert_eq!(outline[2].title, "1⁄2");
        assert_eq!(outline[2].anchor, "section");
    }

    #[test]
    fn install_derived_is_version_gated() {
        let mut doc = MarkdownDocument::from_text("# One\n");
        let stale_version = doc.version();
        let (stale_blocks, stale_headings) =
            MarkdownDocument::derive_preview_and_outline(doc.text());

        // Simulates a background parse landing after the document changed: the
        // snapshot's version no longer matches, so the install is dropped.
        doc.insert(doc.text().len(), "\n# Two\n");
        doc.install_derived(
            stale_version,
            std::sync::Arc::new(stale_blocks),
            stale_headings,
        );
        assert_eq!(doc.outline().len(), 2, "stale install must not stick");

        // A matching version is accepted, and both caches serve the installed
        // values (`preview_blocks_shared` returns the very same Arc).
        let version = doc.version();
        let (blocks, headings) = MarkdownDocument::derive_preview_and_outline(doc.text());
        let blocks = std::sync::Arc::new(blocks);
        doc.install_derived(version, blocks.clone(), headings.clone());
        assert!(std::sync::Arc::ptr_eq(
            &doc.preview_blocks_shared(),
            &blocks
        ));
        assert_eq!(doc.outline(), headings);
    }

    #[test]
    fn search_supports_case_sensitive_regex_and_utf8_ranges() {
        let doc = MarkdownDocument::from_text("Alpha\nalpha 文本\nbeta");

        let insensitive = doc.find_matches(&SearchOptions::literal("ALPHA")).unwrap();
        assert_eq!(insensitive.len(), 2);

        let sensitive = doc
            .find_matches(&SearchOptions {
                query: "ALPHA".into(),
                case_sensitive: true,
                regex: false,
            })
            .unwrap();
        assert!(sensitive.is_empty());

        let regex = doc
            .find_matches(&SearchOptions {
                query: r"a\w+".into(),
                case_sensitive: false,
                regex: true,
            })
            .unwrap();
        assert_eq!(regex[0].range, 0..5);

        let unicode = doc.find_matches(&SearchOptions::literal("文本")).unwrap();
        assert_eq!(&doc.text()[unicode[0].range.clone()], "文本");
        assert_eq!(unicode[0].line, 2);
        assert_eq!(unicode[0].column, 7);

        assert!(
            doc.find_matches(&SearchOptions {
                query: "(".into(),
                case_sensitive: false,
                regex: true,
            })
            .is_err()
        );
    }

    #[test]
    fn replace_current_and_all_matches_update_document() {
        let mut doc = MarkdownDocument::from_text("one two one");
        let options = SearchOptions::literal("one");
        let first = doc.find_matches(&options).unwrap()[0].range.clone();

        let result = doc.replace_current_match(first, &options, "ONE").unwrap();
        assert_eq!(result.replacements, 1);
        assert_eq!(doc.text(), "ONE two one");
        assert_eq!(result.selected_range, Some(0..3));

        let result = doc.replace_all_matches(&options, "1").unwrap();
        assert_eq!(result.replacements, 2);
        assert_eq!(doc.text(), "1 two 1");
    }

    #[test]
    fn regex_replace_current_preserves_match_context() {
        let mut doc = MarkdownDocument::from_text("sword sword");
        let options = SearchOptions {
            query: r"\Bword".into(),
            case_sensitive: true,
            regex: true,
        };
        let first = doc.find_matches(&options).unwrap()[0].range.clone();

        let result = doc.replace_current_match(first, &options, "term").unwrap();

        assert_eq!(result.replacements, 1);
        assert_eq!(doc.text(), "sterm sword");
        assert_eq!(result.selected_range, Some(1..5));
    }

    #[test]
    fn regex_replace_current_expands_captures_for_selected_match() {
        let mut doc = MarkdownDocument::from_text("2026-06-30 2027-07-01");
        let options = SearchOptions {
            query: r"(\d{4})-(\d{2})-(\d{2})".into(),
            case_sensitive: true,
            regex: true,
        };
        let second = doc.find_matches(&options).unwrap()[1].range.clone();

        let result = doc
            .replace_current_match(second, &options, "$2/$3/$1")
            .unwrap();

        assert_eq!(result.replacements, 1);
        assert_eq!(doc.text(), "2026-06-30 07/01/2027");
        assert_eq!(result.selected_range, Some(11..21));
    }

    #[test]
    fn regex_replace_all_supports_captures() {
        let mut doc = MarkdownDocument::from_text("2026-06-30");
        let result = doc
            .replace_all_matches(
                &SearchOptions {
                    query: r"(\d{4})-(\d{2})-(\d{2})".into(),
                    case_sensitive: true,
                    regex: true,
                },
                "$2/$3/$1",
            )
            .unwrap();

        assert_eq!(result.replacements, 1);
        assert_eq!(doc.text(), "06/30/2026");
    }

    #[test]
    fn autosave_writes_existing_file_and_recovery_copy() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("note.md");
        let recovery_dir = dir.path().join("recovery");

        let mut saved = MarkdownDocument::from_text("old");
        saved.save_as(&file_path).unwrap();
        let undo_snapshot = saved.clone();
        saved.set_text("new");
        let outcome = saved.autosave(&recovery_dir).unwrap();
        assert_eq!(outcome, AutosaveOutcome::SavedFile(file_path.clone()));
        assert_eq!(fs::read_to_string(&file_path).unwrap(), "new");
        assert!(!saved.is_dirty());

        let mut restored = undo_snapshot;
        // Mirror the undo path: the live document's post-save identity is
        // transplanted onto the restored snapshot before the recompute.
        restored.record_disk_identity(saved.disk_identity().cloned().unwrap(), false);
        restored.refresh_dirty_against_known_disk();
        assert!(restored.is_dirty());

        let mut unsaved = MarkdownDocument::new();
        unsaved.set_text("# Draft");
        let outcome = unsaved.autosave(&recovery_dir).unwrap();
        let AutosaveOutcome::SavedRecovery(recovery_path) = outcome else {
            panic!("expected recovery save");
        };
        assert!(unsaved.is_dirty());

        let recovered = load_recovery_file(&recovery_path).unwrap();
        assert_eq!(recovered.text, "# Draft");
        assert_eq!(recovered.original_path, None);
        assert_eq!(
            list_recovery_files(&recovery_dir).unwrap(),
            vec![recovery_path.clone()]
        );
        delete_recovery_file(recovery_path).unwrap();
        assert!(list_recovery_files(&recovery_dir).unwrap().is_empty());
    }

    #[test]
    fn check_path_state_classifies_destination_freshness() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("checked.md");
        fs::write(&path, "one").unwrap();
        let (text, identity) = read_document_source(&path).unwrap();
        assert_eq!(text, "one");

        // Untouched destination matches (by metadata, or by digest when the
        // filesystem's timestamp granularity blurred the rewrite).
        assert!(matches!(
            check_path_state(&path, Some(&identity), true),
            ExternalCheckOutcome::Unchanged { .. }
        ));

        // Changed content reports Modified and carries the reload payload
        // when asked for one. (Different length on purpose: the cheap
        // len+mtime identity cannot see a same-length rewrite that lands in
        // the same filesystem timestamp tick — same granularity the old
        // `check_disk_state` had.)
        fs::write(&path, "two two").unwrap();
        match check_path_state(&path, Some(&identity), true) {
            ExternalCheckOutcome::Modified {
                reload: Some(Ok((reloaded, current))),
            } => {
                assert_eq!(reloaded, "two two");
                assert_ne!(current.digest, identity.digest);
            }
            other => panic!("expected Modified with reload, got {other:?}"),
        }
        assert!(matches!(
            check_path_state(&path, Some(&identity), false),
            ExternalCheckOutcome::Modified { reload: None }
        ));

        // No known identity means the caller cannot prove freshness.
        assert!(matches!(
            check_path_state(&path, None, false),
            ExternalCheckOutcome::Modified { reload: None }
        ));

        fs::remove_file(&path).unwrap();
        assert!(matches!(
            check_path_state(&path, Some(&identity), true),
            ExternalCheckOutcome::Missing
        ));
    }

    #[test]
    fn checked_external_move_preserves_instance_and_rejects_a_stale_version() {
        let dir = tempfile::tempdir().unwrap();
        let old_path = dir.path().join("old.md");
        let new_path = dir.path().join("new.md");
        fs::write(&old_path, "before").unwrap();
        let mut document = MarkdownDocument::open(&old_path).unwrap();
        let instance = document.instance_id();
        let version = document.version();
        fs::rename(&old_path, &new_path).unwrap();
        fs::write(&new_path, "after").unwrap();
        let (text, identity) = read_document_source(&new_path).unwrap();

        document
            .apply_external_move_checked(
                instance,
                version,
                new_path.clone(),
                text,
                identity.clone(),
            )
            .unwrap();
        assert_eq!(document.instance_id(), instance);
        assert_eq!(document.path(), Some(new_path.as_path()));
        assert_eq!(document.text(), "after");
        assert_eq!(document.disk_identity(), Some(&identity));
        assert!(!document.is_dirty());

        assert!(
            document
                .apply_external_move_checked(instance, version, old_path, "stale".into(), identity,)
                .is_err()
        );
        assert_eq!(document.path(), Some(new_path.as_path()));
        assert_eq!(document.text(), "after");
    }

    #[test]
    fn save_text_snapshot_saves_fresh_and_refuses_diverged_destinations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snapshot.md");
        fs::write(&path, "one").unwrap();
        let (_, identity) = read_document_source(&path).unwrap();

        let saved_identity = save_text_snapshot(&path, Some(&identity), "two").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        assert!(matches!(
            check_path_state(&path, Some(&saved_identity), false),
            ExternalCheckOutcome::Unchanged { .. }
        ));

        // Externally modified since our identity: refuse and leave the
        // foreign bytes untouched (same contract as `MarkdownDocument::save`).
        fs::write(&path, "external").unwrap();
        let err = save_text_snapshot(&path, Some(&saved_identity), "three").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), "external");

        fs::remove_file(&path).unwrap();
        let err = save_text_snapshot(&path, Some(&saved_identity), "three").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert!(!path.exists());
    }

    #[test]
    fn issue_29_older_autosave_cannot_replace_a_successful_manual_save() {
        use std::{sync::mpsc, thread, time::Duration};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("overlap.md");
        fs::write(&path, "baseline source").unwrap();
        let mut doc = MarkdownDocument::open(&path).unwrap();
        let known = doc.disk_identity().cloned();
        doc.set_text("newer manual");

        thread::scope(|scope| {
            let (checked_tx, checked_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            let autosave = scope.spawn(|| {
                save_text_snapshot_before_commit(&path, known.as_ref(), "old", move || {
                    checked_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                })
            });
            checked_rx.recv().unwrap();

            let (finished_tx, finished_rx) = mpsc::channel();
            let manual = scope.spawn(move || {
                let result = doc.save();
                finished_tx.send(()).unwrap();
                (doc, result)
            });
            // If the writers are serialized, the explicit save cannot complete
            // while the older writer owns the destination. Release it either way.
            let _ = finished_rx.recv_timeout(Duration::from_secs(2));
            release_tx.send(()).unwrap();
            let auto_result = autosave.join().unwrap();
            let (doc, manual_result) = manual.join().unwrap();
            let disk = fs::read_to_string(&path).unwrap();
            match manual_result {
                Ok(()) => {
                    assert_eq!(disk, "newer manual");
                    assert!(!doc.is_dirty());
                }
                Err(err) => {
                    assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
                    assert!(doc.is_dirty());
                    assert!(auto_result.is_ok());
                    assert_eq!(disk, "old");
                }
            }
        });
    }

    #[test]
    fn additional_inline_commands_wrap_source_and_select_the_payload() {
        for (action, open, close) in [
            (MarkdownFormat::Underline, "<u>", "</u>"),
            (MarkdownFormat::Strikethrough, "~~", "~~"),
            (MarkdownFormat::InlineMath, "$", "$"),
            (MarkdownFormat::Superscript, "<sup>", "</sup>"),
            (MarkdownFormat::Subscript, "<sub>", "</sub>"),
        ] {
            let mut document = MarkdownDocument::from_text("a 世界 b");
            let selected = 2..2 + "世界".len();
            let payload = document.apply_markdown_format(selected, action);
            assert_eq!(document.text(), format!("a {open}世界{close} b"));
            assert_eq!(&document.text()[payload.clone()], "世界");
            let restored = document.apply_markdown_format(payload, action);
            assert_eq!(document.text(), "a 世界 b");
            assert_eq!(&document.text()[restored], "世界");
        }
        let mut document = MarkdownDocument::from_text("甲\n乙");
        let range = 0..document.text().len();
        document.apply_markdown_format(range, MarkdownFormat::InlineMath);
        assert_eq!(document.text(), "甲\n乙");
        let end = document.text().len();
        let selected = document.apply_markdown_format(end..end, MarkdownFormat::InlineMath);
        assert_eq!(&document.text()[selected], "x");
    }

    #[test]
    fn clearing_inline_styles_keeps_structural_and_semantic_markup() {
        let source = "# **outer _内层_** <u>under</u> ~~strike~~ <sup>2</sup> H~2~O ==point== \x60*literal*\x60 [link](https://example.com) $x^2$ ![pic](img.png)\r\n\r\n\x60\x60\x60text\r\n**raw**\r\n\x60\x60\x60";
        let expected = "# outer 内层 under strike 2 H2O point \\*literal\\* [link](https://example.com) $x^2$ ![pic](img.png)\r\n\r\n\x60\x60\x60text\r\n**raw**\r\n\x60\x60\x60";
        let mut document = MarkdownDocument::from_text(source);
        let selection =
            document.apply_markdown_format(0..source.len(), MarkdownFormat::ClearFormatting);
        assert_eq!(document.text(), expected);
        assert_eq!(selection, 0..expected.len());

        let mut document = MarkdownDocument::from_text("**甲乙** _later_");
        let caret = " **甲".len() - 1;
        let selection =
            document.apply_markdown_format(caret..caret, MarkdownFormat::ClearFormatting);
        assert_eq!(document.text(), "甲乙 _later_");
        assert_eq!(selection, "甲".len().."甲".len());
    }

    #[test]
    fn preferences_parse_save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let preferences = AppPreferences {
            theme: "Ink".to_string(),
            custom_theme: Some("Midnight".to_string()),
            follow_system_appearance: true,
            system_light_theme: "GitHub Light".to_string(),
            system_dark_theme: "Tokyo Night".to_string(),
            focus_mode: true,
            typewriter_mode: true,
            code_line_numbers: false,
            visual_source_lines: false,
            read_outline_follows_scroll: false,
            code_theme: CodeTheme::Light,
            code_long_line_wrap: false,
            visual_code_folding: true,
            code_font_size: Some(16),
            preview_adaptive_width: true,
            reading_measure: Some(44),
            editor_font_size: 18,
            rendered_font_size: 20,
            paragraph_spacing: 16,
            line_spacing: 150,
            editor_font_family: Some("Cascadia Code".to_string()),
            rendered_font_family: Some("Georgia".to_string()),
            code_font_family: None,
            heading_menu_max_level: EXTENDED_HEADING_MENU_MAX_LEVEL,
            compact_interface: false,
            compact_translucency: false,
            interface_zoom: 125,
            sync_scroll: true,
            show_hidden_files: true,
            show_code_files: true,
            stable_visual_inline: true,
            selection_toolbar_enabled: true,
            punctuation_adjacent_bold: false,
            block_handle_menu: false,
            slash_commands_enabled: false,
            open_in_current_tab: false,
            single_instance: true,
            markdown_auto_pair: false,
            sidebar_visible: Some(false),
            sidebar_tab: SidebarTab::Outline,
            outline_position: OutlinePosition::Right,
            outline_visible: true,
            language: "zh".to_string(),
            startup: StartupBehavior::Blank,
            check_for_updates_on_startup: true,
            automatically_download_updates: false,
            last_update_check: Some("2026-07-27T10:30:00Z".to_string()),
            auto_save: AutoSavePreferences {
                enabled: false,
                silent_save: false,
                delay_secs: 30,
            },
            code_blocks: CodeBlockFormatPreferences::default(),
            git: GitPreferences {
                executable: Some("C:/Tools/Git/bin/git.exe".to_string()),
                background_check: true,
            },
            export: ExportPreferences {
                pdf_engine: "tectonic".to_string(),
                ..ExportPreferences::default()
            },
            images: ImagePreferences::default(),
            ai: markion_ai::AiPreferences::default(),
            shortcut_overrides: std::collections::BTreeMap::new(),
        };

        save_app_preferences(&path, &preferences).unwrap();
        assert_eq!(load_app_preferences(&path).unwrap(), preferences);

        // The on-disk format is TOML with [auto_save] and [export] tables.
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("theme = \"Ink\""));
        assert!(written.contains("follow_system_appearance = true"));
        assert!(written.contains("system_light_theme = \"GitHub Light\""));
        assert!(written.contains("system_dark_theme = \"Tokyo Night\""));
        assert!(written.contains("preview_adaptive_width = true"));
        assert!(written.contains("editor_font_size = 18"));
        assert!(written.contains("rendered_font_size = 20"));
        assert!(written.contains("paragraph_spacing = 16"));
        assert!(written.contains("line_spacing = 150"));
        assert!(written.contains("[git]"));
        assert!(written.contains("background_check = true"));
        assert!(written.contains("heading_menu_max_level = 6"));
        assert!(written.contains("compact_interface = false"));
        assert!(written.contains("compact_translucency = false"));
        assert!(written.contains("sync_scroll = true"));
        assert!(written.contains("show_syntax_markers = false"));
        assert!(written.contains("markdown_auto_pair = false"));
        assert!(written.contains("[auto_save]"));
        assert!(written.contains("silent_save = false"));
        assert!(written.contains("delay_secs = 30"));
        assert!(written.contains("[export]"));
        assert!(written.contains("pdf_engine = \"tectonic\""));

        // Partial TOML files take defaults for missing fields.
        let parsed =
            parse_app_preferences("theme = \"Forest\"\n\n[auto_save]\ndelay_secs = 9\n").unwrap();
        assert_eq!(parsed.theme, "Forest");
        assert_eq!(parsed.custom_theme, None);
        assert_eq!(parsed.language, "en");
        assert!(!parsed.preview_adaptive_width);
        assert!(parsed.compact_interface);
        assert!(parsed.compact_translucency);
        assert!(parsed.punctuation_adjacent_bold);
        assert!(parsed.markdown_auto_pair);
        assert_eq!(parsed.editor_font_size, DEFAULT_EDITOR_FONT_SIZE);
        assert_eq!(parsed.rendered_font_size, DEFAULT_RENDERED_FONT_SIZE);
        assert_eq!(parsed.paragraph_spacing, DEFAULT_PARAGRAPH_SPACING);
        assert!(parsed.auto_save.enabled);
        assert!(parsed.auto_save.silent_save);
        assert_eq!(parsed.auto_save.delay_secs, 9);

        // An empty file is all defaults; unknown sidebar tabs fall back to
        // Files.
        assert_eq!(
            parse_app_preferences("").unwrap(),
            AppPreferences::default()
        );
        let parsed_unknown = parse_app_preferences("sidebar_tab = \"bogus\"").unwrap();
        assert_eq!(parsed_unknown.sidebar_tab, SidebarTab::Files);
        let parsed_invalid_adaptive_width =
            parse_app_preferences("preview_adaptive_width = \"wide\"").unwrap();
        assert!(!parsed_invalid_adaptive_width.preview_adaptive_width);

        let parsed_extended = parse_app_preferences("heading_menu_max_level = 6").unwrap();
        assert_eq!(
            parsed_extended.heading_menu_max_level,
            EXTENDED_HEADING_MENU_MAX_LEVEL
        );
        let parsed_invalid_heading_depth =
            parse_app_preferences("heading_menu_max_level = 4").unwrap();
        assert_eq!(
            parsed_invalid_heading_depth.heading_menu_max_level,
            DEFAULT_HEADING_MENU_MAX_LEVEL
        );

        // No config file and no legacy sibling → defaults.
        let empty_dir = tempfile::tempdir().unwrap();
        assert_eq!(
            load_app_preferences(empty_dir.path().join("config.toml")).unwrap(),
            AppPreferences::default()
        );
    }

    #[test]
    fn legacy_preferences_migrate_to_toml_once() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.toml");
        fs::write(
            dir.path().join("preferences.conf"),
            "# comment\ntheme=Forest\ncustom_theme=\nfocus_mode=on\ntypewriter_mode=no\ncode_line_numbers=1\nsidebar_visible=off\nsidebar_tab=outline\nlanguage=zh\nunknown=ignored",
        )
        .unwrap();

        let migrated = load_app_preferences(&config_path).unwrap();
        assert_eq!(migrated.theme, "Forest");
        assert_eq!(migrated.custom_theme, None);
        assert!(migrated.focus_mode);
        assert!(!migrated.typewriter_mode);
        assert!(migrated.code_line_numbers);
        assert_eq!(migrated.sidebar_visible, Some(false));
        assert_eq!(migrated.sidebar_tab, SidebarTab::Outline);
        assert_eq!(migrated.language, "zh");
        // Legacy files predate auto-save configurability → defaults.
        assert_eq!(migrated.auto_save, AutoSavePreferences::default());

        // The migration wrote config.toml; later loads read it and ignore
        // the legacy file even if it changes.
        assert!(config_path.exists());
        fs::write(dir.path().join("preferences.conf"), "theme=Rose").unwrap();
        assert_eq!(load_app_preferences(&config_path).unwrap().theme, "Forest");
    }

    #[test]
    fn preferences_report_invalid_values() {
        // Invalid TOML.
        let err = parse_app_preferences("theme = ").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        // The legacy migration reader keeps its strict error reporting.
        let err = parse_legacy_app_preferences("focus_mode=maybe").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        let err = parse_legacy_app_preferences("not a pair").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn theme_definition_parse_save_and_list_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let theme = parse_theme_definition(
            "name = \"Midnight\"\nis_dark = true\n[colors]\napp_bg = \"#10131a\"\npanel_bg = \"#171b24\"\nsurface_bg = \"#0f1720\"\ntext = \"#e5edf5\"\nmuted = \"#91a4b7\"\nborder = \"#2b3544\"\nactive_bg = \"#23304a\"\nactive_text = \"#9ec5ff\"",
        )
        .unwrap();

        assert_eq!(theme.name, "Midnight");
        assert!(theme.is_dark);
        assert_eq!(theme.colors.app_bg, 0x10131a);
        assert_eq!(theme.colors.active_text, 0x9ec5ff);

        let path = dir.path().join("midnight.toml");
        save_theme_definition(&path, &theme).unwrap();
        assert_eq!(load_theme_definition(&path).unwrap(), theme);
        assert_eq!(list_theme_definitions(dir.path()).unwrap(), vec![theme]);
    }

    #[test]
    fn theme_definition_reports_invalid_values() {
        // Missing required `name`.
        let err = parse_theme_definition("[colors]\napp_bg = \"#ffffff\"").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        // Malformed color value.
        let err = parse_theme_definition("name = \"Bad\"\n[colors]\ntext = \"blue\"").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn theme_fonts_round_trip_and_partial_tables() {
        // Full [fonts] table round-trips through save/load.
        let theme = parse_theme_definition(
            "name = \"Typewriter\"\n[fonts]\neditor = \"Cascadia Code\"\nrendered = \"Georgia\"\ncode = \"JetBrains Mono\"",
        )
        .unwrap();
        assert_eq!(theme.fonts.editor.as_deref(), Some("Cascadia Code"));
        assert_eq!(theme.fonts.rendered.as_deref(), Some("Georgia"));
        assert_eq!(theme.fonts.code.as_deref(), Some("JetBrains Mono"));

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("typewriter.toml");
        save_theme_definition(&path, &theme).unwrap();
        assert_eq!(load_theme_definition(&path).unwrap(), theme);

        // Partial table: only one key; empty values count as absent.
        let partial =
            parse_theme_definition("name = \"P\"\n[fonts]\nrendered = \"Georgia\"\ncode = \"  \"")
                .unwrap();
        assert_eq!(partial.fonts.rendered.as_deref(), Some("Georgia"));
        assert!(partial.fonts.editor.is_none());
        assert!(partial.fonts.code.is_none());

        // No [fonts] table at all: theme loads exactly as before.
        let without = parse_theme_definition("name = \"Bare\"").unwrap();
        assert_eq!(without.fonts, crate::model::ThemeFonts::default());
    }

    #[test]
    fn font_family_resolution_prefers_preference_over_theme_over_default() {
        use crate::model::resolve_font_family;

        // Preference wins over theme.
        assert_eq!(
            resolve_font_family(Some("Cascadia"), Some("Georgia"), ".SystemUIFont"),
            "Cascadia"
        );
        // Theme applies when the preference is unset.
        assert_eq!(
            resolve_font_family(None, Some("Georgia"), ".SystemUIFont"),
            "Georgia"
        );
        // Default applies when both are unset.
        assert_eq!(
            resolve_font_family(None, None, ".SystemUIFont"),
            ".SystemUIFont"
        );
        // Empty/whitespace values count as unset at every level.
        assert_eq!(
            resolve_font_family(Some("   "), Some("  "), "JetBrains Mono"),
            "JetBrains Mono"
        );
        assert_eq!(
            resolve_font_family(Some("  "), Some("Georgia"), ".SystemUIFont"),
            "Georgia"
        );
        // Values pass through verbatim after trimming, including the magic
        // system-font name.
        assert_eq!(
            resolve_font_family(Some(".SystemUIFont"), None, "JetBrains Mono"),
            ".SystemUIFont"
        );
    }

    #[test]
    fn partial_toml_theme_loads_with_fallback_palette() {
        // Only two colors set; the rest take the default palette.
        let theme = parse_theme_definition(
            "name = \"Sparse\"\nis_dark = true\n[colors]\napp_bg = \"#10131a\"\ntext = \"#e5edf5\"",
        )
        .unwrap();
        assert_eq!(theme.name, "Sparse");
        assert_eq!(theme.colors.app_bg, 0x10131a);
        assert_eq!(theme.colors.text, 0xe5edf5);
        // Unset keys fall back to the historical default palette.
        assert_eq!(theme.colors.panel_bg, 0xffffff);
        assert_eq!(theme.colors.border, 0xdbe4ee);
    }

    #[test]
    fn legacy_theme_migrates_to_toml_once() {
        let dir = tempfile::tempdir().unwrap();
        let legacy_text = "name=Midnight\nis_dark=true\napp_bg=#10131a\npanel_bg=#171b24\nsurface_bg=#0f1720\ntext=#e5edf5\nmuted=#91a4b7\nborder=#2b3544\nactive_bg=#23304a\nactive_text=#9ec5ff";
        let legacy_path = dir.path().join("midnight.theme");
        fs::write(&legacy_path, legacy_text).unwrap();

        // No `.toml` exists yet — `list_theme_definitions` migrates and lists.
        let themes = list_theme_definitions(dir.path()).unwrap();
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].name, "Midnight");
        assert_eq!(themes[0].colors.app_bg, 0x10131a);
        assert_eq!(themes[0].colors.active_text, 0x9ec5ff);

        // The `.toml` was written beside the legacy file.
        let toml_path = dir.path().join("midnight.toml");
        assert!(toml_path.exists());
        // The legacy `.theme` is left in place.
        assert!(legacy_path.exists());

        // Rewrite the legacy file — on the next load the `.toml` wins and the
        // legacy change is ignored (migration is idempotent / one-shot).
        fs::write(&legacy_path, "name=Changed\nis_dark=false\n").unwrap();
        let themes_again = list_theme_definitions(dir.path()).unwrap();
        assert_eq!(themes_again.len(), 1);
        assert_eq!(themes_again[0].name, "Midnight");
    }

    #[test]
    fn yaml_front_matter_is_hidden_from_preview_and_used_in_html() {
        let doc = MarkdownDocument::from_text(
            "---\ntitle: My Doc\nauthor: Me\ndate: 2026-06-30\n---\n# Body\n\nText",
        );

        let metadata = doc.front_matter().unwrap().unwrap();
        assert_eq!(metadata.title.as_deref(), Some("My Doc"));
        assert_eq!(metadata.author.as_deref(), Some("Me"));
        assert_eq!(metadata.date.as_deref(), Some("2026-06-30"));

        assert!(matches!(
            doc.preview_blocks().first(),
            Some(PreviewBlock::Heading {
                level: 1,
                text,
                ..
            }) if text.text == "Body"
        ));

        let html = doc.render_html_document();
        assert!(html.contains("<title>My Doc</title>"));
        assert!(html.contains(r#"<meta name="author" content="Me">"#));
        assert!(!html.contains("title: My Doc"));
    }

    #[test]
    fn invalid_yaml_front_matter_returns_error() {
        let doc = MarkdownDocument::from_text("---\ntitle: [oops\n---\n# Body");

        assert!(doc.front_matter().is_err());
    }

    #[test]
    fn plain_html_export_omits_default_css() {
        let doc = MarkdownDocument::from_text("# Plain");
        let html = doc.render_plain_html_document();

        assert!(html.contains("<h1>Plain</h1>"));
        assert!(!html.contains("<style>"));
    }

    #[test]
    fn highlights_code_keywords_strings_numbers_and_comments() {
        let lines = highlight_code(
            r#"fn main() { let answer = "42"; let n = 7; // ok }"#,
            Some("rust"),
        );
        let spans = &lines[0];

        assert!(
            spans
                .iter()
                .any(|span| span.text == "fn" && span.kind == HighlightKind::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|span| span.text == "let" && span.kind == HighlightKind::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|span| span.text == r#""42""# && span.kind == HighlightKind::String)
        );
        assert!(
            spans
                .iter()
                .any(|span| span.text == "7" && span.kind == HighlightKind::Number)
        );
        assert!(
            spans
                .iter()
                .any(|span| span.text == "// ok }" && span.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn highlighter_advertises_more_than_fifty_languages() {
        let languages = supported_highlight_languages();

        assert!(languages.len() >= 50);
        assert!(languages.contains(&"rust"));
        assert!(languages.contains(&"typescript"));
        assert!(languages.contains(&"python"));
        assert!(languages.contains(&"sql"));
    }

    #[test]
    fn highlighter_normalizes_language_aliases_and_common_syntax() {
        let typescript = highlight_code("export type User = string", Some("ts"));
        assert!(
            typescript[0]
                .iter()
                .any(|span| span.text == "export" && span.kind == HighlightKind::Keyword)
        );
        assert!(
            typescript[0]
                .iter()
                .any(|span| span.text == "string" && span.kind == HighlightKind::Type)
        );

        let sql = highlight_code("SELECT name FROM users -- comment", Some("sql"));
        assert!(
            sql[0]
                .iter()
                .any(|span| span.text == "SELECT" && span.kind == HighlightKind::Keyword)
        );
        assert!(
            sql[0]
                .iter()
                .any(|span| span.text == "-- comment" && span.kind == HighlightKind::Comment)
        );

        let shell = highlight_code("echo ok # comment", Some("sh"));
        assert!(
            shell[0]
                .iter()
                .any(|span| span.text == "# comment" && span.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn highlights_multiline_constructs_across_lines() {
        // The syntect path keeps parser state across lines, so a block
        // comment stays a comment on its middle lines (the legacy line-local
        // lexer could not do this).
        let lines = highlight_code("/* first\nmiddle line\n*/\nlet x = 1;", Some("rust"));

        assert_eq!(lines.len(), 4);
        assert!(
            lines[1]
                .iter()
                .all(|span| span.kind == HighlightKind::Comment)
        );
        assert!(
            lines[3]
                .iter()
                .any(|span| span.text == "let" && span.kind == HighlightKind::Keyword)
        );
    }

    #[test]
    fn highlight_keeps_empty_line_contract_on_syntect_path() {
        let lines = highlight_code("fn a() {}\n\nfn b() {}", Some("rust"));

        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[1],
            vec![HighlightedSpan {
                text: String::new(),
                kind: HighlightKind::Plain,
            }]
        );
    }

    #[test]
    fn extended_set_language_uses_syntect_path() {
        // TypeScript is absent from syntect's bundled defaults and only
        // arrives with the two-face extended set; a block comment keeping its
        // color across lines proves the grammar path (the legacy lexer is
        // line-local and cannot do this).
        let lines = highlight_code("/* first\nmiddle\n*/", Some("typescript"));
        assert_eq!(lines.len(), 3);
        assert!(
            lines[1]
                .iter()
                .all(|span| span.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn registry_uncovered_language_falls_back_to_legacy_lexer() {
        // "wasm" is advertised but not covered even by the extended grammar
        // set, so the hand-written lexer must keep coloring it.
        let lines = highlight_code("const answer = 42; // ok", Some("wasm"));

        assert!(
            lines[0]
                .iter()
                .any(|span| span.text == "const" && span.kind == HighlightKind::Keyword)
        );
        assert!(
            lines[0]
                .iter()
                .any(|span| span.text == "42" && span.kind == HighlightKind::Number)
        );
        assert!(
            lines[0]
                .iter()
                .any(|span| span.text == "// ok" && span.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn math_is_parsed_for_preview_and_html_export() {
        let doc = MarkdownDocument::from_text("Inline $a+b$.\n\n$$\n\\frac{1}{2}\n$$");
        let blocks = doc.preview_blocks();

        assert!(matches!(
            &blocks[0],
            PreviewBlock::Paragraph { text, .. } if text.text == "Inline $a+b$."
        ));
        assert_eq!(
            doc.math_expressions(),
            vec![
                MathExpression {
                    latex: "a+b".into(),
                    display: false,
                    error: None,
                },
                MathExpression {
                    latex: "\\frac{1}{2}".into(),
                    display: true,
                    error: None,
                }
            ]
        );
        assert!(blocks.iter().any(|block| {
            matches!(
                block,
                PreviewBlock::MathBlock { latex, error, .. }
                    if latex.contains("\\frac{1}{2}") && error.is_none()
            )
        }));

        let html = doc.render_html_fragment();
        assert!(html.contains("math math-inline"));
        assert!(html.contains("math math-display"));
        assert!(html.contains("data-latex=\"a+b\""));
        assert!(html.contains("data-style=\"text\""));
        assert!(html.contains("data-valid=\"true\""));
        assert_eq!(html.matches("<svg aria-hidden=\"true\"").count(), 2);
        assert!(!html.contains("<text"));
    }

    #[test]
    fn invalid_math_block_reports_preview_error() {
        let doc = MarkdownDocument::from_text("$$\n\\begin{matrix} x\n$$");
        let blocks = doc.preview_blocks();

        assert!(blocks.iter().any(|block| {
            matches!(
                block,
                PreviewBlock::MathBlock { error: Some(error), .. }
                    if error.contains("environment")
            )
        }));

        let html = doc.render_html_fragment();
        assert!(html.contains("math-error"));
        assert!(html.contains("data-valid=\"false\""));
        assert!(html.contains("\\begin{matrix} x"));
        assert!(!html.contains("<svg"));
    }

    #[test]
    fn html_math_export_is_static_safe_source_faithful_and_shared_by_both_modes() {
        let source = "Inline $a^2+b^2=c^2$ and x^2^ outside.\n\n```MaTh linenos\n\\begin{matrix}a&b\\\\c&d\\end{matrix}\n```";
        let doc = MarkdownDocument::from_text(source);
        let fragment = doc.render_html_fragment();
        let styled = doc.render_html_document();
        let plain = doc.render_plain_html_document();

        for html in [&fragment, &styled, &plain] {
            assert!(html.contains("data-latex=\"a^2+b^2=c^2\""));
            assert!(html.contains("data-style=\"text\" data-valid=\"true\""));
            assert!(html.contains("data-style=\"display\" data-valid=\"true\""));
            assert!(html.contains("aria-label=\"$a^2+b^2=c^2$\""));
            assert!(html.contains("```MaTh linenos"));
            assert!(html.contains("<svg aria-hidden=\"true\""));
            let lower = html.to_ascii_lowercase();
            assert!(!lower.contains("<script"));
            assert!(!lower.contains("javascript:"));
            assert!(!lower.contains(" onload="));
            assert!(!lower.contains("https://cdn"));
        }
        assert!(fragment.contains("x<sup>2</sup>"));
        assert!(styled.contains("<style>"));
        assert!(!plain.contains("<style>"));
    }

    #[test]
    fn formula_heavy_semantic_derivation_stays_cached_and_renderer_free() {
        use std::time::Instant;

        let source = (0..500)
            .map(|index| format!("row {index}: $x_{index}^2+y_{index}^2$\n\n"))
            .collect::<String>();
        let doc = MarkdownDocument::from_text(source);
        let version = doc.version();
        let started = Instant::now();
        let preview = doc.preview_blocks_shared();
        let visual = doc.visual_blocks_shared();
        let cold = started.elapsed();
        let preview_again = doc.preview_blocks_shared();
        let visual_again = doc.visual_blocks_shared();

        assert_eq!(doc.version(), version);
        assert!(std::sync::Arc::ptr_eq(&preview, &preview_again));
        assert!(std::sync::Arc::ptr_eq(&visual, &visual_again));
        assert_eq!(preview.len(), 500);
        assert!(preview.iter().all(|block| matches!(
            block,
            PreviewBlock::Paragraph { text, .. }
                if text.spans.iter().any(|span| span.math.is_some())
        )));
        assert!(
            cold.as_secs_f32() < 5.0,
            "semantic derivation took {cold:?}"
        );
        eprintln!(
            "500-formula semantic derivation: {cold:?}; cached preview/visual reads reuse Arc"
        );
    }

    #[test]
    fn inline_math_retains_semantic_style_delimiter_and_utf8_source_range() {
        let source = "速度 $E=mc^2$ 和 **$\\frac{a}{b}$**.";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.preview_blocks_shared();
        let PreviewBlock::Paragraph { text, .. } = &blocks[0] else {
            panic!("expected paragraph");
        };
        let math = text
            .spans
            .iter()
            .filter_map(|span| span.math.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(math.len(), 2);
        assert_eq!(math[0].latex, "E=mc^2");
        assert_eq!(math[0].style, MathLayoutStyle::Text);
        assert_eq!(math[0].delimiter, MathDelimiter::InlineDollar);
        assert_eq!(&source[math[0].source_range.clone()], math[0].authored);
        assert_eq!(math[1].latex, "\\frac{a}{b}");
        assert_eq!(&source[math[1].source_range.clone()], math[1].authored);
        assert!(std::sync::Arc::ptr_eq(
            &blocks,
            &doc.preview_blocks_shared()
        ));
    }

    #[test]
    fn math_validation_ignores_escaped_braces_but_rejects_real_imbalance() {
        assert!(validate_latex(r"\left\{x\right.").is_ok());
        assert!(validate_latex(r"\left\lbrace x\right.").is_ok());
        assert!(validate_latex(r"x\}").is_ok());
        assert!(validate_latex(r"x^{2").is_err());
        assert!(validate_latex(r"x}").is_err());
    }

    #[test]
    fn display_math_inside_prose_remains_a_display_style_atom() {
        let source = "before $$\\sum_i x_i$$ after";
        let doc = MarkdownDocument::from_text(source);
        let PreviewBlock::Paragraph { text, .. } = &doc.preview_blocks()[0] else {
            panic!("expected paragraph");
        };
        let math = text
            .spans
            .iter()
            .find_map(|span| span.math.as_ref())
            .expect("display math atom");
        assert_eq!(math.style, MathLayoutStyle::Display);
        assert_eq!(math.delimiter, MathDelimiter::DisplayDollar);
        assert_eq!(&source[math.source_range.clone()], "$$\\sum_i x_i$$");
    }

    #[test]
    fn fenced_math_dispatches_without_losing_the_authored_fence() {
        let source = "```MaTh linenos\n\\begin{matrix}a&b\\\\c&d\\end{matrix}\n```";
        let doc = MarkdownDocument::from_text(source);
        let block = doc
            .preview_blocks()
            .into_iter()
            .find(|block| matches!(block, PreviewBlock::MathBlock { .. }))
            .expect("fenced math block");
        let PreviewBlock::MathBlock {
            latex,
            delimiter,
            source_range,
            error,
            ..
        } = block
        else {
            unreachable!()
        };
        assert_eq!(delimiter, MathDelimiter::Fenced);
        assert!(latex.contains("\\begin{matrix}"));
        assert!(error.is_none(), "{error:?}");
        assert_eq!(&source[source_range], source);
        assert!(
            doc.visual_blocks()
                .iter()
                .any(|block| matches!(block.editor, Some(VisualBlockEditor::Math { .. })))
        );
    }

    #[test]
    fn malformed_dollar_source_stays_conservative_plain_text() {
        let source = "before $\\frac{a}{b after";
        let doc = MarkdownDocument::from_text(source);
        let PreviewBlock::Paragraph { text, .. } = &doc.preview_blocks()[0] else {
            panic!("expected paragraph");
        };
        assert!(text.spans.iter().all(|span| span.math.is_none()));
        assert!(text.text.contains("$\\frac{a}{b"));
    }

    #[test]
    fn math_renderer_degrades_common_latex_to_readable_text() {
        let rendered = render_math("\\alpha + \\beta \\leq \\frac{x}{2}", false);

        assert_eq!(rendered.text, "α + β ≤ x⁄2");
        assert_eq!(rendered.error, None);

        let invalid = render_math("\\frac{1}{2", true);
        assert!(invalid.error.unwrap().contains("unclosed brace"));
    }

    #[test]
    fn file_tree_scans_markdown_files_and_supports_basic_operations() {
        let dir = tempfile::tempdir().unwrap();
        let notes = dir.path().join("notes");
        fs::create_dir(&notes).unwrap();
        fs::write(dir.path().join("root.md"), "# Root").unwrap();
        fs::write(notes.join("child.markdown"), "# Child").unwrap();
        // Plain-text and supported-image siblings are collected.
        fs::write(notes.join("scratch.txt"), "plain").unwrap();
        fs::write(notes.join("trace.log"), "trace").unwrap();
        fs::write(notes.join("logo.png"), "png-bytes").unwrap();
        fs::create_dir(dir.path().join("target")).unwrap();
        fs::write(dir.path().join("target").join("skip.md"), "# Skip").unwrap();

        let mut tree = FileTree::scan(dir.path()).unwrap();
        assert!(
            tree.entries.iter().any(|entry| entry.name == "root.md"
                && entry.file_kind == Some(FileTreeFileKind::Markdown))
        );
        assert!(
            tree.entries
                .iter()
                .any(|entry| entry.name == "child.markdown" && entry.depth == 1)
        );
        // Plain-text files appear and are classified as Text.
        assert!(
            tree.entries.iter().any(|entry| entry.name == "scratch.txt"
                && entry.file_kind == Some(FileTreeFileKind::Text))
        );
        assert!(
            tree.entries.iter().any(|entry| entry.name == "trace.log"
                && entry.file_kind == Some(FileTreeFileKind::Text))
        );
        assert!(
            tree.entries.iter().any(|entry| entry.name == "logo.png"
                && entry.file_kind == Some(FileTreeFileKind::Image))
        );
        assert!(!tree.entries.iter().any(|entry| entry.name == "skip.md"));

        let draft = tree.create_file(&notes, "draft.md").unwrap();
        assert!(draft.exists());
        let renamed = tree.rename(&draft, "renamed.md").unwrap();
        assert!(renamed.exists());
        let folder = tree.create_directory(dir.path(), "archive").unwrap();
        assert!(folder.is_dir());
        fs::write(notes.join("existing.md"), "keep").unwrap();
        assert!(tree.create_file(&notes, "existing.md").is_err());
        assert_eq!(
            fs::read_to_string(notes.join("existing.md")).unwrap(),
            "keep"
        );
        assert!(tree.create_file(&notes, "../escape.md").is_err());
        assert!(tree.create_directory(&notes, "nested/archive").is_err());
        assert!(tree.rename(&folder, "../escape").is_err());
        tree.delete(&renamed).unwrap();
        tree.delete(&folder).unwrap();
        assert!(!renamed.exists());
        assert!(!folder.exists());
    }

    /// A curated plain-text file listed in the tree opens through the same model
    /// path as Markdown (`MarkdownDocument::open` reads raw UTF-8 bytes and does
    /// not gate by extension), so clicking a `.txt`/`.csv` row opens it without
    /// rejection. The GPUI click→tab flow itself needs a window harness the
    /// codebase does not have, so the open path is verified here at the model
    /// level (mirroring how `drop_filter_opens_only_real_markdown_files` covers
    /// the drop predicate).
    #[test]
    fn markdown_document_opens_plain_text_files_as_utf8() {
        let dir = tempfile::tempdir().unwrap();
        let txt = dir.path().join("notes.txt");
        let csv = dir.path().join("data.csv");
        fs::write(&txt, "hello plain text").unwrap();
        fs::write(&csv, "a,b\n1,2").unwrap();

        let txt_doc = MarkdownDocument::open(&txt).expect("plain-text file opens");
        assert_eq!(txt_doc.text(), "hello plain text");
        assert_eq!(txt_doc.path(), Some(txt.as_path()));

        let csv_doc = MarkdownDocument::open(&csv).expect("csv file opens");
        assert_eq!(csv_doc.text(), "a,b\n1,2");
    }

    #[test]
    fn file_tree_filters_uniquely_names_and_moves_entries() {
        let dir = tempfile::tempdir().unwrap();
        let notes = dir.path().join("notes");
        let archive = dir.path().join("archive");
        fs::create_dir(&notes).unwrap();
        fs::create_dir(&archive).unwrap();
        fs::write(notes.join("daily.md"), "# Daily").unwrap();
        fs::write(notes.join("untitled.md"), "# Existing").unwrap();

        let mut tree = FileTree::scan(dir.path()).unwrap();
        let matches = tree.filtered_entries("daily");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].name, "daily.md");

        let created = tree.create_unique_file(&notes, "untitled.md").unwrap();
        assert_eq!(
            created.file_name().and_then(|name| name.to_str()),
            Some("untitled 1.md")
        );
        assert!(created.exists());

        let folder = tree
            .create_unique_directory(dir.path(), "New:Folder?")
            .unwrap();
        assert_eq!(
            folder.file_name().and_then(|name| name.to_str()),
            Some("New-Folder-")
        );

        let renamed = tree.rename_unique(&created, "daily.md").unwrap();
        assert_eq!(
            renamed.file_name().and_then(|name| name.to_str()),
            Some("daily 1.md")
        );

        let moved = tree.move_entry(&renamed, &archive).unwrap();
        assert_eq!(
            moved
                .parent()
                .and_then(Path::file_name)
                .and_then(|name| name.to_str()),
            Some("archive")
        );
        assert!(moved.exists());
        assert!(!renamed.exists());
    }

    #[test]
    fn latex_export_includes_metadata_blocks_math_code_and_tables() {
        let doc = MarkdownDocument::from_text(
            "---\ntitle: Export Doc\nauthor: Writer\ndate: 2026-06-30\n---\n# Intro\n\nInline $a+b$.\n\n```rust\nfn main() {}\n```\n\n$$\nx^2\n$$\n\n| A | B |\n|---|---|\n| 1 | 2 |",
        );
        let latex = doc.render_latex_document();

        assert!(latex.contains("\\title{Export Doc}"));
        assert!(latex.contains("\\author{Writer}"));
        assert!(latex.contains("\\date{2026-06-30}"));
        assert!(latex.contains("\\section{Intro}"));
        assert!(latex.contains("Inline $a+b$."));
        assert!(latex.contains("\\begin{lstlisting}\n"));
        assert!(latex.contains("fn main() {}"));
        assert!(latex.contains("\\[\nx^2\n\\]"));
        assert!(latex.contains("\\begin{longtable}{ll}"));
        assert!(latex.contains("A & B"));
    }

    #[test]
    fn issue_46_latex_export_keeps_heading_and_table_inline_styles() {
        let doc = MarkdownDocument::from_text(
            "# Orchard **Copper** *Amber* `gather`\n\n| Material | Tone | Action |\n| :--- | :---: | ---: |\n| **Willow** | *Violet* | `measure` |\n",
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("styled.tex");
        assert_eq!(
            doc.export_to(&path, ExportFormat::Latex).unwrap(),
            ExportBackend::BuiltIn
        );
        let latex = fs::read_to_string(path).unwrap();
        assert!(
            latex.contains("\\section{Orchard \\textbf{Copper} \\textit{Amber} \\texttt{gather}}")
        );
        assert!(latex.contains("\\textbf{Willow} & \\textit{Violet} & \\texttt{measure}"));
        assert!(latex.contains("\\begin{longtable}{lcr}"));
    }

    #[test]
    fn issue_51_latex_export_preserves_list_nesting_and_starts() {
        let nested = MarkdownDocument::from_text(
            "- Orchard **route**\n  - East gate\n  - South bench\n- River route\n  1. Stone **bridge**\n  2. [ ] Inspect *path*\n\n> - Quoted parent\n>   - Quoted child\n",
        );
        let dir = tempfile::tempdir().unwrap();
        let nested_path = dir.path().join("nested.tex");
        nested.export_to(&nested_path, ExportFormat::Latex).unwrap();
        let latex = fs::read_to_string(nested_path).unwrap();
        assert!(
            latex.contains(concat!(
                "\\begin{itemize}\n",
                "\\item Orchard \\textbf{route}\n",
                "\\begin{itemize}\n",
                "\\item East gate\n",
                "\\item South bench\n",
                "\\end{itemize}\n",
                "\\item River route\n",
                "\\begin{enumerate}\n",
                "\\item[1.] Stone \\textbf{bridge}\n",
                "\\item[2.] $\\square$ Inspect \\textit{path}\n",
                "\\end{enumerate}\n",
                "\\end{itemize}\n",
            )),
            "{latex}"
        );
        assert!(
            latex.contains(concat!(
                "\\item Quoted parent\n",
                "\\begin{itemize}\n",
                "\\item Quoted child\n",
                "\\end{itemize}\n",
                "\\end{itemize}\n",
            )),
            "{latex}"
        );

        let starts = MarkdownDocument::from_text(
            "6. Inspect roof\n7. Check gutters\n\nSome text.\n\n12. Sweep courtyard\n13. Store broom\n",
        );
        let starts_path = dir.path().join("starts.tex");
        starts.export_to(&starts_path, ExportFormat::Latex).unwrap();
        let latex = fs::read_to_string(starts_path).unwrap();
        assert_eq!(latex.matches("\\begin{enumerate}").count(), 2, "{latex}");
        for expected in [
            "\\item[6.] Inspect roof",
            "\\item[7.] Check gutters",
            "\\item[12.] Sweep courtyard",
            "\\item[13.] Store broom",
        ] {
            assert!(latex.contains(expected), "missing {expected:?} in {latex}");
        }
    }

    #[test]
    fn issue_66_bare_link_query_parameters_survive_html_exports() {
        for (url, href) in [
            (
                "https://example.test/meet?day=sat&room=4",
                "https://example.test/meet?day=sat&amp;room=4",
            ),
            (
                "www.example.test/tasks?status=open&sort=recent&limit=10",
                "https://www.example.test/tasks?status=open&amp;sort=recent&amp;limit=10",
            ),
        ] {
            let doc = MarkdownDocument::from_text(format!("See {url}"));
            let expected = format!("<a href=\"{href}\">");
            assert!(doc.render_html_fragment().contains(&expected));

            let dir = tempfile::tempdir().unwrap();
            for format in [ExportFormat::Html, ExportFormat::PlainHtml] {
                let path = dir.path().join(match format {
                    ExportFormat::Html => "styled.html",
                    _ => "plain.html",
                });
                doc.export_to(&path, format).unwrap();
                let html = fs::read_to_string(path).unwrap();
                assert!(html.contains(&expected), "{html}");
                assert!(!html.contains("amp;amp;"), "{html}");
            }
        }
    }

    #[test]
    fn issue_94_literal_dollar_pairs_stay_text_in_latex_export() {
        let doc = MarkdownDocument::from_text(
            "First paragraph survives.\n\nPrices are \\$5 and \\$8 today.\n\nCompare \\$5 with 25% off and \\$8 today.\n\nLast paragraph survives.\n\nInline $x+2$.",
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prices.tex");
        doc.export_to(&path, ExportFormat::Latex).unwrap();
        let latex = fs::read_to_string(path).unwrap();
        assert!(latex.contains("Prices are \\$5 and \\$8 today."));
        assert!(latex.contains("Compare \\$5 with 25\\% off and \\$8 today."));
        assert!(!latex.contains("Prices are $5 and $8 today."));
        assert!(latex.contains("Inline $x+2$."));

        let entities = MarkdownDocument::from_text("Prices are &#36;5 and &#36;8 today.");
        assert!(
            entities
                .render_latex_document()
                .contains("Prices are \\$5 and \\$8 today.")
        );
    }

    #[test]
    fn inline_math_survives_extended_superscript_extension() {
        let doc = MarkdownDocument::from_text("Inline $a^2+b^2=c^2$ and x^2^ outside.");
        let html = doc.render_html_fragment();

        // The math payload must reach the annotator untouched...
        assert!(html.contains("data-latex=\"a^2+b^2=c^2\""));
        assert!(!html.contains("data-latex=\"a<sup>"));
        // ...while extended superscript still applies outside math.
        assert!(html.contains("x<sup>2</sup>"));
    }

    #[test]
    fn latex_export_preserves_inline_styles_alignment_and_task_lists() {
        let doc = MarkdownDocument::from_text(
            "Text **bold** *it* ~~gone~~ ==mark== x^2^ H~2~O `code` [link](https://e.com/p).\n\n| L | C | R |\n|:--|:-:|--:|\n| a | b | c |\n\n- [x] done\n- [ ] open\n\n```python\nprint(1)\n```\n",
        );
        let latex = doc.render_latex_document();

        assert!(latex.contains("\\textbf{bold}"));
        assert!(latex.contains("\\textit{it}"));
        assert!(latex.contains("\\sout{gone}"));
        assert!(latex.contains("\\hl{mark}"));
        assert!(latex.contains("\\textsuperscript{2}"));
        assert!(latex.contains("\\textsubscript{2}"));
        assert!(latex.contains("\\texttt{code}"));
        assert!(latex.contains("\\href{https://e.com/p}{link}"));
        assert!(latex.contains("\\begin{longtable}{lcr}"));
        // Consecutive task items share one environment, with checkbox symbols.
        assert_eq!(latex.matches("\\begin{itemize}").count(), 1);
        assert!(latex.contains("\\item $\\boxtimes$ done"));
        assert!(latex.contains("\\item $\\square$ open"));
        // listings-known language is named; the preamble carries the packages.
        assert!(latex.contains("\\begin{lstlisting}[language=Python]"));
        assert!(latex.contains("\\usepackage[normalem]{ulem}"));
        assert!(latex.contains("\\usepackage{listings}"));
    }

    // ── Supplementary tests: find_next_match / find_previous_match ──

    #[test]
    fn find_next_match_with_wrap_around() {
        let doc = MarkdownDocument::from_text("aaa bbb aaa bbb");
        let opts = SearchOptions::literal("aaa");

        // cursor at 0 → first match at 0
        let m = doc.find_next_match(&opts, 0, false).unwrap().unwrap();
        assert_eq!(m.range, 0..3);

        // cursor after first match → second match at 8
        let m = doc.find_next_match(&opts, 4, false).unwrap().unwrap();
        assert_eq!(m.range, 8..11);

        // cursor past last match, no wrap → None
        assert!(doc.find_next_match(&opts, 12, false).unwrap().is_none());

        // cursor past last match, wrap → back to first match
        let m = doc.find_next_match(&opts, 12, true).unwrap().unwrap();
        assert_eq!(m.range, 0..3);
    }

    #[test]
    fn find_previous_match_with_wrap_around() {
        let doc = MarkdownDocument::from_text("aaa bbb aaa bbb");
        let opts = SearchOptions::literal("aaa");

        // before=15 (end of text) → last match at 8
        let m = doc.find_previous_match(&opts, 15, false).unwrap().unwrap();
        assert_eq!(m.range, 8..11);

        // before=7 → first match at 0
        let m = doc.find_previous_match(&opts, 7, false).unwrap().unwrap();
        assert_eq!(m.range, 0..3);

        // before=0, no wrap → None
        assert!(doc.find_previous_match(&opts, 0, false).unwrap().is_none());

        // before=0, wrap → last match
        let m = doc.find_previous_match(&opts, 0, true).unwrap().unwrap();
        assert_eq!(m.range, 8..11);
    }

    #[test]
    fn find_next_and_previous_with_no_matches() {
        let doc = MarkdownDocument::from_text("hello world");
        let opts = SearchOptions::literal("xyz");

        assert!(doc.find_next_match(&opts, 0, true).unwrap().is_none());
        assert!(doc.find_previous_match(&opts, 11, true).unwrap().is_none());
    }

    // ── validate_latex ──

    #[test]
    fn validate_latex_accepts_valid_formula() {
        assert!(validate_latex("E = mc^{2}").is_ok());
        assert!(validate_latex("\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}").is_ok());
    }

    #[test]
    fn validate_latex_rejects_empty() {
        assert!(validate_latex("").is_err());
        assert!(validate_latex("   ").is_err());
    }

    #[test]
    fn validate_latex_detects_unmatched_braces() {
        // extra closing brace
        let err = validate_latex("a}b").unwrap_err();
        assert!(err.contains("unmatched closing brace"));

        // unclosed opening brace
        let err = validate_latex("{a + b").unwrap_err();
        assert!(err.contains("unclosed brace"));
    }

    #[test]
    fn validate_latex_detects_mismatched_environments() {
        // 2 \begin{ but only 1 \end{ → count mismatch
        let err = validate_latex("\\begin{matrix} \\begin{matrix} a \\end{matrix}").unwrap_err();
        assert!(err.contains("mismatched"));
    }

    // ── MarkdownDocument::open / save / recovered ──

    #[test]
    fn open_reads_file_from_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.md");
        fs::write(&path, "# Opened").unwrap();

        let doc = MarkdownDocument::open(&path).unwrap();
        assert_eq!(doc.text(), "# Opened");
        assert_eq!(doc.path(), Some(path.as_path()));
        assert!(!doc.is_dirty());
    }

    #[test]
    fn open_returns_error_for_missing_file() {
        let result = MarkdownDocument::open("/nonexistent/path/to/file.md");
        assert!(result.is_err());
    }

    #[test]
    fn save_writes_to_existing_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("save_test.md");

        let mut doc = MarkdownDocument::from_text("initial");
        doc.save_as(&path).unwrap();
        doc.set_text("modified");
        doc.save().unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "modified");
        assert!(!doc.is_dirty());
    }

    #[test]
    fn save_refuses_external_changes_and_force_save_is_explicit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("conflict.md");
        fs::write(&path, "disk v1").unwrap();
        let mut document = MarkdownDocument::open(&path).unwrap();
        document.set_text("local edits");
        atomic_write(&path, b"external v2").unwrap();

        let err = document.save().unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), "external v2");
        assert!(document.is_dirty());

        document.force_save().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "local edits");
        assert!(!document.is_dirty());
    }

    #[test]
    fn identical_external_rewrite_is_not_a_false_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("touch.md");
        fs::write(&path, "same bytes").unwrap();
        let mut document = MarkdownDocument::open(&path).unwrap();
        atomic_write(&path, b"same bytes").unwrap();
        document.set_text("next bytes");
        document.save().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "next bytes");
    }

    #[test]
    fn missing_destination_is_a_conflict_until_explicit_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing.md");
        fs::write(&path, "saved").unwrap();
        let mut document = MarkdownDocument::open(&path).unwrap();
        document.set_text("local");
        fs::remove_file(&path).unwrap();
        assert_eq!(document.check_disk_state().unwrap(), DiskState::Missing);
        assert_eq!(
            document.save().unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(!path.exists());
        document.force_save().unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "local");
    }

    #[test]
    fn recovered_document_cannot_replace_diverged_disk_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("recovered.md");
        fs::write(&path, "disk before crash").unwrap();
        let baseline = MarkdownDocument::open(&path).unwrap();
        let identity = baseline.disk_identity().cloned();

        atomic_write(&path, b"newer external content").unwrap();
        let mut recovered = MarkdownDocument::recovered_with_identity(
            "unsaved recovered edits",
            Some(path.clone()),
            identity,
        );

        let err = recovered.save().unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(path).unwrap(), "newer external content");
        assert!(recovered.is_dirty());
    }

    #[test]
    fn save_errors_when_no_path_set() {
        let mut doc = MarkdownDocument::from_text("no path");
        let err = doc.save().unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn recovered_constructor_marks_dirty() {
        let doc = MarkdownDocument::recovered("# Recovered", None);
        assert_eq!(doc.text(), "# Recovered");
        assert!(doc.is_dirty());
        assert!(doc.path().is_none());

        let with_path = MarkdownDocument::recovered("text", Some(PathBuf::from("/tmp/old.md")));
        assert_eq!(with_path.path(), Some(Path::new("/tmp/old.md")));
        assert!(with_path.is_dirty());
    }

    // ── export_to: Markdown, PlainHtml, Latex ──

    #[test]
    fn export_to_markdown_writes_raw_text() {
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("original.md");
        fs::write(&original, "# Hello\n\nbody text").unwrap();
        let mut doc = MarkdownDocument::open(&original).unwrap();
        let end = doc.text().len();
        doc.replace_range(end..end, " café");
        assert!(doc.is_dirty());
        let path = dir.path().join("out.md");
        doc.export_to(&path, ExportFormat::Markdown).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "# Hello\n\nbody text café"
        );
        assert_eq!(doc.path(), Some(original.as_path()));
        assert!(doc.is_dirty());
        assert_eq!(
            fs::read_to_string(original).unwrap(),
            "# Hello\n\nbody text"
        );
    }

    #[test]
    fn html_selection_resolves_original_reference_definitions() {
        let doc = MarkdownDocument::from_text(
            "[Guide][g]\n\nOther paragraph.\n\n[g]: guide.md\n[unused]: https://example.com",
        );
        let html = doc.render_html_fragment_from_selection("[Guide][g]");
        assert!(html.contains("<a href=\"guide.md\">Guide</a>"));
        assert!(!html.contains("Other paragraph"));
        assert!(!html.contains("unused"));
    }

    #[test]
    fn export_to_plain_html_omits_css() {
        let dir = tempfile::tempdir().unwrap();
        let doc = MarkdownDocument::from_text("# Plain");
        let path = dir.path().join("out.html");
        doc.export_to(&path, ExportFormat::PlainHtml).unwrap();
        let html = fs::read_to_string(&path).unwrap();
        assert!(html.contains("<h1>Plain</h1>"));
        assert!(!html.contains("<style>"));
    }

    #[test]
    fn export_to_latex_produces_valid_document() {
        let dir = tempfile::tempdir().unwrap();
        let doc = MarkdownDocument::from_text("---\ntitle: Test\n---\n# Intro\n\nParagraph.");
        let path = dir.path().join("out.tex");
        doc.export_to(&path, ExportFormat::Latex).unwrap();
        let tex = fs::read_to_string(&path).unwrap();
        assert!(tex.contains("\\documentclass"));
        assert!(tex.contains("\\title{Test}"));
        assert!(tex.contains("\\section{Intro}"));
    }

    // ── Empty search query ──

    #[test]
    fn find_matches_returns_empty_for_empty_query() {
        let doc = MarkdownDocument::from_text("some text");
        let opts = SearchOptions::literal("");
        assert!(doc.find_matches(&opts).unwrap().is_empty());
    }

    #[test]
    fn replace_all_returns_zero_for_empty_query() {
        let mut doc = MarkdownDocument::from_text("some text");
        let opts = SearchOptions::literal("");
        let result = doc.replace_all_matches(&opts, "replacement").unwrap();
        assert_eq!(result.replacements, 0);
    }

    // ── Front matter edge cases ──

    #[test]
    fn front_matter_returns_none_for_plain_document() {
        let doc = MarkdownDocument::from_text("# Just a heading\n\nNo front matter here.");
        assert!(doc.front_matter().unwrap().is_none());
    }

    #[test]
    fn front_matter_with_dotdotdot_closing_delimiter() {
        let doc = MarkdownDocument::from_text("---\ntitle: Dots\n...\n# Body");
        let fm = doc.front_matter().unwrap().unwrap();
        assert_eq!(fm.title.as_deref(), Some("Dots"));
    }

    #[test]
    fn front_matter_with_windows_line_endings() {
        let doc = MarkdownDocument::from_text("---\r\ntitle: CRLF\r\nauthor: Win\r\n---\r\n# Body");
        let fm = doc.front_matter().unwrap().unwrap();
        assert_eq!(fm.title.as_deref(), Some("CRLF"));
        assert_eq!(fm.author.as_deref(), Some("Win"));
    }

    // ── Code highlighting edge cases ──

    #[test]
    fn highlight_code_with_empty_input() {
        let lines = highlight_code("", Some("rust"));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0][0].text, "");
    }

    #[test]
    fn list_fence_without_language_keeps_plain_spans() {
        let code = "XDG_DESKTOP_DIR=\"$HOME/Desktop\"\r\n\r\n  COUNT=42\r\n";
        for language in [None, Some(""), Some("  \t")] {
            let lines = highlight_code(code, language);
            assert_eq!(lines.len(), 3);
            for (spans, line) in lines.iter().zip(code.lines()) {
                assert_eq!(spans.len(), 1);
                assert_eq!(spans[0].text, line);
                assert_eq!(spans[0].kind, HighlightKind::Plain);
            }
        }
        assert!(
            highlight_code("echo \"en_US\"", Some("bash"))
                .iter()
                .flatten()
                .any(|span| span.kind != HighlightKind::Plain)
        );
    }

    // ── title_from_path ──

    #[test]
    fn title_from_path_extracts_filename() {
        assert_eq!(
            title_from_path(Some(Path::new("/tmp/notes.md"))).as_ref(),
            "notes.md"
        );
        assert_eq!(title_from_path(None).as_ref(), "Untitled.md");
    }

    // ── Recovery file error paths ──

    #[test]
    fn load_recovery_file_rejects_bad_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.md");
        fs::write(&path, "wrong-header\n---\nbody").unwrap();

        let err = load_recovery_file(&path).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn list_recovery_files_returns_empty_for_nonexistent_dir() {
        let files = list_recovery_files("/nonexistent/recovery/dir").unwrap();
        assert!(files.is_empty());
    }

    #[test]
    fn delete_recovery_file_handles_missing_file() {
        // Should not panic on non-existent file
        let _ = delete_recovery_file(PathBuf::from("/nonexistent/file.md"));
    }

    // ── Document stats ──

    #[test]
    fn stats_counts_words_lines_and_headings() {
        let doc = MarkdownDocument::from_text("# Title\n\nTwo words here.\n\n## Second heading");
        let stats = doc.stats();
        assert_eq!(stats.headings, 2);
        assert_eq!(stats.lines, 5);
        assert!(stats.words >= 5); // "Title", "Two", "words", "here.", "Second", "heading"
    }

    #[test]
    fn derived_cache_invalidates_after_edit() {
        // Guards the version-gated cache: a mutation must drop the cached
        // preview_blocks/outline/stats so the next read reflects the new text.
        let mut doc = MarkdownDocument::from_text("# One\n\nbody");
        assert_eq!(doc.outline().len(), 1);
        assert_eq!(doc.stats().headings, 1);

        doc.set_text("# One\n# Two\n\nbody");
        assert_eq!(doc.outline().len(), 2, "outline cache must refresh on edit");
        assert_eq!(doc.stats().headings, 2, "stats cache must refresh on edit");

        // A small in-place edit via replace_range must also invalidate.
        doc.replace_range(0..12, ""); // drop both "# One\n# Two\n" heading lines
        let blocks = doc.preview_blocks();
        assert!(
            !blocks
                .iter()
                .any(|b| matches!(b, PreviewBlock::Heading { .. })),
            "preview_blocks cache must refresh on edit"
        );
    }

    #[test]
    fn derived_cache_is_reused_between_reads() {
        // Sanity: repeated reads with no edit return consistent results
        // (the cache path, not a fresh parse, is exercised on the 2nd call).
        let doc = MarkdownDocument::from_text("# Title\n\n## Sub");
        let first = doc.outline();
        let second = doc.outline();
        assert_eq!(first, second);
        assert_eq!(doc.stats(), doc.stats());
    }

    #[test]
    fn basic_stats_counts_bytes_chars_words_and_lines() {
        let doc = MarkdownDocument::from_text("# Title\n\nTwo words here.\n\n## Second heading");
        let stats = doc.basic_stats();
        assert_eq!(stats.bytes, doc.text().len());
        assert_eq!(stats.chars, doc.text().chars().count());
        // "#", "Title", "Two", "words", "here.", "##", "Second", "heading"
        assert_eq!(stats.words, 8);
        assert_eq!(stats.lines, 5);
        // The full stats must agree on the shared fields.
        let full = doc.stats();
        assert_eq!(
            (
                full.bytes,
                full.chars,
                full.words,
                full.lines,
                full.headings
            ),
            (stats.bytes, stats.chars, stats.words, stats.lines, 2)
        );
    }

    #[test]
    fn basic_stats_never_populates_outline_or_stats_caches() {
        // The whole point of basic_stats: the status bar must not trigger the
        // heading parse in Edit mode, where the outline cache is otherwise
        // cold (the preview derive is skipped there).
        let doc = MarkdownDocument::from_text("# Title\n\nbody");
        let _ = doc.basic_stats();
        let breakdown = doc.memory_breakdown();
        assert!(
            breakdown.site("basic_stats").unwrap().populated,
            "basic_stats read populates its own cache"
        );
        assert!(
            !breakdown.site("stats").unwrap().populated,
            "basic_stats must not populate the heading-carrying stats cache"
        );
        assert!(
            !breakdown.site("outline").unwrap().populated,
            "basic_stats must not trigger the outline parse"
        );
    }

    #[test]
    fn range_edit_keeps_basic_stats_warm_without_changing_markdown() {
        let mut doc = MarkdownDocument::from_text("# 日本語\r\n\r\n本文 **太字**\n");
        let _ = doc.basic_stats();
        let _ = doc.line_count();
        let start = doc.text().find("本文").unwrap();
        doc.replace_range(start..start + "本文".len(), "日本語入力");
        {
            let cached = doc.cached_basic_stats.borrow();
            let cached = cached.as_ref().expect("range edits keep statistics warm");
            assert_eq!(cached.version, doc.version());
            assert_eq!(cached.value.chars, doc.text().chars().count());
            assert_eq!(cached.value.words, doc.text().split_whitespace().count());
            assert_eq!(cached.value.lines, doc.text().lines().count().max(1));
        }
        assert_eq!(doc.text(), "# 日本語\r\n\r\n日本語入力 **太字**\n");
        assert_eq!(doc.cached_line_count.get(), Some((doc.version(), 4)));
        doc.replace_range(0..0, "追加\n");
        assert_eq!(doc.cached_line_count.get(), Some((doc.version(), 5)));
        doc.set_text("全文置換\n");
        assert!(doc.cached_basic_stats.borrow().is_none());
        assert!(doc.cached_line_count.get().is_none());
        assert_eq!(doc.line_count(), 2);
    }

    #[test]
    fn caret_coordinates_match_a_full_scan_across_edits_and_invalid_offsets() {
        fn check(doc: &MarkdownDocument) {
            for offset in (0..=doc.text().len() + 2).rev().chain([usize::MAX]) {
                assert_eq!(
                    doc.line_column_at(offset),
                    crate::text_util::line_column_at(doc.text(), offset),
                    "at {offset}"
                );
            }
        }
        let mut doc = MarkdownDocument::from_text("A\r\n中文😀\nB\r\n");
        check(&doc);
        doc.replace_range(0..3, "💡\nΔ\n");
        check(&doc);
        doc.insert(doc.text().len(), "尾");
        check(&doc);
        doc.set_text("x\n\n");
        check(&doc);
        doc.set_text("");
        check(&doc);
    }

    #[test]
    fn basic_stats_cache_is_version_gated() {
        let mut doc = MarkdownDocument::from_text("one two");
        let first = doc.basic_stats();
        assert_eq!(
            doc.basic_stats(),
            first,
            "repeat read within a version reuses"
        );
        assert!(
            doc.memory_breakdown()
                .site("basic_stats")
                .unwrap()
                .populated
        );

        doc.replace_range(7..7, " three");
        let second = doc.basic_stats();
        assert_eq!(second.words, 3, "mutation must invalidate the cache");
        assert_ne!(second, first);

        // Dormancy eviction drops the cache without a version bump; the next
        // read recomputes the same values for the unchanged text.
        doc.evict_derived_caches();
        assert!(
            !doc.memory_breakdown()
                .site("basic_stats")
                .unwrap()
                .populated
        );
        assert_eq!(doc.basic_stats(), second);
    }

    #[test]
    fn direct_code_edit_is_utf8_exact_and_preserves_authored_fences() {
        let mut doc = MarkdownDocument::from_text("~~~~  rust extra\nlet 名称 = 1;\n~~~~");
        let block = doc
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.editor, Some(VisualBlockEditor::Code { .. })))
            .expect("direct code block");
        let VisualBlockEditor::Code { payload, .. } = block.editor.clone().unwrap() else {
            unreachable!()
        };
        let name_start = doc.text()[payload.source_range.clone()]
            .find("名称")
            .unwrap()
            + payload.source_range.start;
        let edit = doc
            .direct_visual_block_edit(name_start..name_start + "名称".len(), "emoji_😀")
            .expect("validated direct edit");
        assert!(doc.validate_visual_block_edit(&edit));
        assert_eq!(edit.range, name_start..name_start + "名称".len());
        assert_eq!(
            edit.inserted_range_after,
            name_start..name_start + "emoji_😀".len()
        );
        doc.replace_range(edit.range, &edit.replacement);
        assert_eq!(doc.text(), "~~~~  rust extra\nlet emoji_😀 = 1;\n~~~~");
    }

    #[test]
    fn issue_101_code_payload_preserves_closing_fence_separator() {
        let source = "Before.\n\n```python\nprint(1)\n```\n\nAfter.\n";
        let document = MarkdownDocument::from_text(source);
        let blocks = document.visual_blocks_shared();
        let payload = blocks
            .iter()
            .find_map(|block| match block.editor.as_ref()? {
                VisualBlockEditor::Code { payload, .. } => Some(payload),
                _ => None,
            })
            .unwrap();
        assert_eq!(&source[payload.source_range.clone()], "print(1)");
        let cursor = payload.source_range.end;
        assert!(
            document
                .direct_visual_block_edit(cursor..cursor + 1, "")
                .is_none()
        );
        assert!(
            document
                .visual_editor_edge_target(cursor, true)
                .is_some_and(|target| target != cursor)
        );

        for (empty_source, expected) in [
            (
                "```python\n```\n\nAfter.\n",
                "```python\npass\n```\n\nAfter.\n",
            ),
            (
                "```python\r\n```\r\n\r\nAfter.\r\n",
                "```python\r\npass\r\n```\r\n\r\nAfter.\r\n",
            ),
        ] {
            let mut empty = MarkdownDocument::from_text(empty_source);
            let field = empty
                .visual_blocks_shared()
                .iter()
                .find_map(|block| match block.editor.as_ref()? {
                    VisualBlockEditor::Code { payload, .. } => Some(payload.clone()),
                    _ => None,
                })
                .unwrap();
            let cursor = field.source_range.start;
            let edit = empty
                .direct_visual_block_edit(cursor..cursor, "pass")
                .unwrap();
            assert!(empty.validate_visual_block_edit(&edit));
            empty.replace_range(edit.range, &edit.replacement);
            assert_eq!(empty.text(), expected);
            assert_eq!(edit.selection_after, cursor + 4..cursor + 4);
        }

        let blank_source = "```\nprint(1)\n\n```\n\nAfter.\n";
        let mut blank = MarkdownDocument::from_text(blank_source);
        let cursor = blank_source.find("print(1)").unwrap() + "print(1)".len();
        let edit = blank
            .direct_visual_block_edit(cursor..cursor + 1, "")
            .expect("an authored blank code line remains editable");
        blank.replace_range(edit.range, &edit.replacement);
        assert_eq!(blank.text(), "```\nprint(1)\n```\n\nAfter.\n");
    }

    #[test]
    fn direct_table_edit_patches_only_cell_preserves_alignment_and_restores_logical_cell() {
        let source = "before\n\n| A | B |\n| :--- | ---: |\n| x | y |\n\nafter";
        let mut doc = MarkdownDocument::from_text(source);
        let block = doc
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.editor, Some(VisualBlockEditor::Table { .. })))
            .expect("direct table");
        let VisualBlockEditor::Table { cells } = block.editor.clone().unwrap() else {
            unreachable!()
        };
        let cell = cells
            .iter()
            .find(|cell| cell.row == 1 && cell.column == 0)
            .unwrap();
        let edit = doc
            .direct_visual_block_edit(cell.field.source_range.clone(), "宽字符|值")
            .expect("table edit");
        assert_eq!(edit.range, cell.field.source_range);
        assert_eq!(edit.replacement.matches('\n').count(), 0);
        assert!(edit.replacement.contains("宽字符\\|值"));
        assert!(doc.validate_visual_block_edit(&edit));

        doc.replace_range(edit.range, &edit.replacement);
        let field = doc
            .visual_editor_field_at(&edit.selection_after)
            .expect("selection remains in a direct field");
        assert_eq!(
            field.kind,
            VisualEditorFieldKind::TableCell { row: 1, column: 0 }
        );
        let table = doc
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.kind, VisualBlockKind::Table { .. }))
            .unwrap();
        let VisualBlockKind::Table { alignments, .. } = table.kind.clone() else {
            unreachable!()
        };
        assert_eq!(
            alignments,
            vec![TableAlignment::Left, TableAlignment::Right]
        );
        assert!(doc.text().starts_with("before\n\n"));
        assert!(doc.text().ends_with("\n\nafter"));
    }

    #[test]
    fn issue_30_direct_edit_and_format_agree_on_escaped_gfm_pipes() {
        for count in 1..=4 {
            let cell = format!("ORBIT_17{}|MAPLE_46", "\\".repeat(count));
            for cell in [cell.clone(), format!("`{cell}`")] {
                let source = format!(
                    "BEFORE_31\n\n| Label | Status |\n| :--- | ---: |\n| {cell} | SABLE_82 |\n\nAFTER_64\n"
                );
                let mut doc = MarkdownDocument::from_text(&source);
                let blocks = doc.visual_blocks_shared();
                let Some(VisualBlockEditor::Table { cells }) = blocks.iter().find_map(|block| {
                    block
                        .editor
                        .as_ref()
                        .filter(|editor| matches!(editor, VisualBlockEditor::Table { .. }))
                }) else {
                    panic!("expected editable GFM table for {source:?}");
                };
                assert_eq!(cells.len(), 4, "unexpected cell for {source:?}");
                let target = &cells[3].field.source_range;
                assert_eq!(&source[target.clone()], "SABLE_82");
                let original_html = doc.render_html_fragment();
                assert!(original_html.contains("SABLE_82"));
                let edit = doc
                    .direct_visual_block_edit(target.clone(), "CEDAR_93")
                    .unwrap();
                assert_eq!(edit.range, *target);
                assert!(doc.validate_visual_block_edit(&edit));
                doc.replace_range(edit.range, &edit.replacement);
                assert_eq!(doc.text(), source.replace("SABLE_82", "CEDAR_93"));

                let formatted = doc.edit_table_at(target.start, TableEdit::Format).unwrap();
                assert_eq!((formatted.row, formatted.column), (1, 1));
                assert_eq!(&doc.text()[formatted.selected_range], "CEDAR_93");
                assert!(doc.text().contains(&cell), "source escapes changed");
                assert_eq!(
                    doc.render_html_fragment(),
                    original_html.replace("SABLE_82", "CEDAR_93")
                );
            }
        }
    }

    #[test]
    fn advanced_table_input_preserves_width_comment_crlf_and_materializes_ragged_cells() {
        for source in [
            "<!-- markion-cols:30,70 -->\r\n| A | B |\r\n| --- | --- |\r\n| x | y |",
            "| A | B |\r\n| --- | --- |\r\n| x |",
            "| A |\n| --- |\n| x |",
        ] {
            let mut document = MarkdownDocument::from_text(source);
            let blocks = document.visual_blocks_shared();
            let block = blocks
                .iter()
                .find(|block| matches!(block.kind, VisualBlockKind::Table { .. }))
                .unwrap();
            let Some(VisualBlockEditor::Table { cells }) = block.editor.as_ref() else {
                panic!("direct table for {source}");
            };
            let field = &cells.last().unwrap().field;
            let edit = document
                .direct_visual_block_edit(field.source_range.clone(), "中文|值")
                .unwrap();
            assert!(document.validate_visual_block_edit(&edit));
            document.replace_range(edit.range, &edit.replacement);
            assert_eq!(&document.text()[edit.inserted_range_after], "中文\\|值");
            if source.starts_with("<!--") {
                assert!(document.text().starts_with(source.lines().next().unwrap()));
            }
            if source.contains("\r\n") {
                assert!(!document.text().replace("\r\n", "").contains('\n'));
            }
            assert!(
                document
                    .visual_editor_field_at(&edit.selection_after)
                    .is_some()
            );
        }
    }

    #[test]
    fn advanced_many_search_matches_keep_bounded_context_and_exact_unicode_columns() {
        let source = format!("header\r\n{}", "中文 needle 😀 ".repeat(2_000));
        let doc = MarkdownDocument::from_text(&source);
        let matches = doc.find_matches(&SearchOptions::literal("needle")).unwrap();
        assert_eq!(matches.len(), 2_000);
        assert!(matches.iter().all(|found| found.snippet.len() <= 246));
        for found in matches.iter().step_by(137) {
            let expected = doc.search_match_for_range(found.range.clone());
            assert_eq!((found.line, found.column), (expected.line, expected.column));
            assert_eq!(&source[found.range.clone()], "needle");
        }
    }

    #[test]
    fn direct_table_tab_targets_follow_fields_then_handoff() {
        let source = "before\n\n| A | B |\n| --- | --- |\n| x | y |\n\nafter";
        let doc = MarkdownDocument::from_text(source);
        let blocks = doc.visual_blocks();
        let table = blocks
            .iter()
            .find(|block| matches!(block.editor, Some(VisualBlockEditor::Table { .. })))
            .unwrap();
        let table_fields = table.editor.as_ref().unwrap().fields();
        assert_eq!(
            doc.visual_editor_tab_target(&table_fields[0].source_range, true),
            Some(table_fields[1].source_range.clone())
        );
        let last = table_fields.last().unwrap();
        let after = blocks
            .iter()
            .skip_while(|block| block.id != table.id)
            .nth(1)
            .unwrap();
        assert_eq!(
            doc.visual_editor_tab_target(&last.source_range, true),
            Some(after.source_range.start..after.source_range.start)
        );
    }

    #[test]
    fn issue_76_first_cell_shift_tab_targets_previous_block_content_end() {
        for (source, expected_offset, expected_start) in [
            (
                "# Before\n| A | B |\n| --- | --- |\n| x | y |",
                8,
                "# BeforeNote\n",
            ),
            (
                "Before\n\n| A | B |\n| --- | --- |\n| x | y |",
                6,
                "BeforeNote\n\n",
            ),
        ] {
            let mut doc = MarkdownDocument::from_text(source);
            let blocks = doc.visual_blocks_shared();
            let table = blocks
                .iter()
                .find(|block| matches!(block.editor, Some(VisualBlockEditor::Table { .. })))
                .unwrap();
            let first = table.editor.as_ref().unwrap().fields()[0]
                .source_range
                .clone();
            let target = doc
                .visual_editor_tab_target(&first, false)
                .expect("previous block handoff");
            assert_eq!(target, expected_offset..expected_offset);
            doc.replace_range(target, "Note");
            assert!(doc.text().starts_with(expected_start), "{}", doc.text());
            assert!(
                doc.preview_blocks()
                    .iter()
                    .any(|block| matches!(block, PreviewBlock::Table { .. }))
            );
        }
    }

    // ── Diagram rendering ──

    #[test]
    fn mermaid_source_fences_keep_examples_as_copyable_code() {
        let body = "flowchart TD\n  A[\"输入\"] --> B[\"输出\"]";
        for (fence, label, example) in [
            ("```", "mmd", body.to_owned()),
            ("```", "Mermaid-Source", body.to_owned()),
            ("````", "mmd", format!("```mermaid\n{body}\n```")),
        ] {
            let source = format!("{fence}{label}\n{example}\n{fence}");
            let doc = MarkdownDocument::from_text(&source);
            let blocks = doc.preview_blocks();
            let [
                PreviewBlock::CodeBlock {
                    language,
                    code,
                    source_range,
                    ..
                },
            ] = blocks.as_slice()
            else {
                panic!("expected a single code example");
            };
            assert_eq!(language.as_deref(), Some(label));
            assert_eq!(diagram_backend_id(language.as_deref()), None);
            assert_eq!(code, &example);
            assert_eq!(
                fenced_code_copy_text(&source, source_range.clone()).unwrap(),
                format!("{example}\n")
            );
            let visual = doc.visual_blocks();
            assert!(matches!(
                visual[0].kind,
                VisualBlockKind::CodeBlock {
                    diagram_source: None,
                    ..
                }
            ));
            let Some(VisualBlockEditor::Code { payload, .. }) = &visual[0].editor else {
                panic!("expected an editable code example");
            };
            assert_eq!(&source[payload.source_range.clone()], example);
            let html = doc.render_html_fragment();
            assert!(html.contains(&format!("class=\"language-{label}\"")));
            assert!(html.contains(&example.replace('>', "&gt;")));
            assert!(!html.contains("<svg"));
        }
    }

    #[test]
    fn mermaid_html_export_embeds_sanitized_static_svg_in_both_html_modes() {
        let doc = MarkdownDocument::from_text("```mermaid\nflowchart LR\nA[Start] --> B[End]\n```");
        let fragment = doc.render_html_fragment();
        assert!(fragment.contains("<div class=\"markion-diagram\""));
        assert!(fragment.contains("data-diagram-backend=\"mermaid\""));
        assert!(fragment.contains("<svg"));
        assert!(!fragment.contains("markion-diagram-placeholder"));
        assert!(!fragment.contains("<script"));
        assert!(!fragment.contains("onload="));

        let styled = doc.render_html_document();
        let plain = doc.render_plain_html_document();
        assert!(styled.contains(".markion-diagram svg"));
        assert!(plain.contains("<div class=\"markion-diagram\""));
        assert!(!plain.contains("<style>"));
    }

    #[test]
    fn mermaid_html_export_handles_multiple_diagrams_after_markdown_transforms() {
        let doc = MarkdownDocument::from_text(
            "```mermaid\nflowchart LR\nA[~~literal~~ ^label^] --> B\n```\n\nText ~~strike~~.\n\n```MERMAID extra\nsequenceDiagram\nAlice->>Bob: Hello\n```",
        );
        let html = doc.render_html_fragment();
        assert_eq!(html.matches("class=\"markion-diagram\"").count(), 2);
        assert!(html.contains("<del>strike</del>"));
        assert!(!html.contains("markion-diagram-placeholder"));
    }

    #[test]
    fn invalid_mermaid_html_falls_back_to_exact_escaped_source() {
        let source = "flowchart LR\nsubgraph MissingEnd\nA[\"<unsafe> & exact\"] --> B\n";
        let doc = MarkdownDocument::from_text(format!("```mermaid\n{source}```"));
        let html = doc.render_html_fragment();
        assert!(html.contains("<pre><code class=\"language-mermaid\">"));
        assert!(html.contains("A[\"&lt;unsafe&gt; &amp; exact\"] --&gt; B\n"));
        assert!(!html.contains("<svg"));
    }

    #[test]
    fn mermaid_keeps_code_block_ranges_copy_text_and_source_backed_payload_editor() {
        let markdown = "before\n\n```MerMaid linenos\nA --> B\n```\n\nafter";
        let doc = MarkdownDocument::from_text(markdown);
        let block = doc
            .preview_blocks()
            .into_iter()
            .find(|block| matches!(block, PreviewBlock::CodeBlock { .. }))
            .expect("code block");
        let PreviewBlock::CodeBlock {
            language,
            code,
            source_range,
            ..
        } = block
        else {
            unreachable!()
        };
        assert_eq!(language.as_deref(), Some("MerMaid"));
        assert_eq!(code, "A --> B");
        assert_eq!(&markdown[source_range], "```MerMaid linenos\nA --> B\n```");
        assert!(doc.plain_text_preview().contains("A --> B"));
        // A closed diagram fence is now source-backed through a Code payload
        // editor (so Visual Edit can layer the rendered diagram on top),
        // matching display-math blocks: `editor = Some(Code)`, no conservative
        // source island. The block's source range still fully covers the fence.
        let visual = doc
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.kind, VisualBlockKind::CodeBlock { .. }))
            .expect("visual code block");
        let VisualBlockEditor::Code { payload, .. } = visual
            .editor
            .clone()
            .expect("diagram fence carries a Code editor")
        else {
            unreachable!()
        };
        let payload_range = payload.source_range.clone();
        assert_eq!(&markdown[payload_range.clone()], "A --> B");
        assert!(visual.source_range.start <= payload_range.start);
        assert!(payload_range.end <= visual.source_range.end);
        assert_eq!(
            &markdown[visual.source_range.clone()],
            "```MerMaid linenos\nA --> B\n```"
        );
        assert!(visual.source_island.is_none());
    }

    #[test]
    fn mermaid_does_not_change_non_html_export_paths() {
        let doc = MarkdownDocument::from_text("```mermaid\nflowchart LR\nA --> B\n```");
        assert_eq!(doc.plain_text_preview(), "flowchart LR\nA --> B");
        let latex = doc.render_latex_document();
        assert!(latex.contains("flowchart LR"));
        assert!(!latex.contains("<svg"));
    }

    // ── replace_current_match edge case ──

    #[test]
    fn replace_current_match_ignores_stale_range() {
        let mut doc = MarkdownDocument::from_text("hello world");
        let opts = SearchOptions::literal("hello");
        // Pass a range that doesn't match any current result
        let result = doc.replace_current_match(100..105, &opts, "hi").unwrap();
        assert_eq!(result.replacements, 0);
        assert_eq!(doc.text(), "hello world"); // unchanged
    }

    #[test]
    fn visual_edit_documentation_contract_tracks_current_strategies() {
        let guide = include_str!("../docs/visual-editing-quality.md");
        for required in [
            "VisualBlockEditor::Code",
            "VisualBlockEditor::Math",
            "VisualBlockEditor::Table",
            "VisualBlockEditor::Html",
            "progressive source reveal",
            "YAML front matter",
            "Mermaid/registered diagrams",
            "pulldown-cmark",
            "SourceEdit",
            "VisualBlockId",
            "cargo test --workspace",
        ] {
            assert!(
                guide.contains(required),
                "missing contract marker: {required}"
            );
        }

        let english = include_str!("../README.md");
        let chinese = include_str!("../README.zh-CN.md");
        assert!(english.contains("docs/visual-editing-quality.md"));
        assert!(chinese.contains("docs/visual-editing-quality.md"));
        assert!(!english.contains("direct visual cell editing is not yet supported"));
        assert!(!english.contains("Direct cell-level Visual Edit table editing"));
        assert!(!chinese.contains("暂不支持直接可视化编辑单元格"));
        assert!(!chinese.contains("尚未实现直接可视化编辑表格单元格"));

        let context = include_str!("../openspec/config.yaml");
        assert!(context.contains("Root-package Cargo workspace"));
        assert!(!context.contains("Single crate, no workspace"));

        let editing_spec = include_str!("../openspec/specs/markdown-editing/spec.md");
        assert!(editing_spec.contains("WYSIWYG-oriented Visual Edit surface"));
        assert!(!editing_spec.contains("it is a future candidate"));

        let quality_spec = include_str!("../openspec/specs/engineering-quality/spec.md");
        assert!(quality_spec.contains("Visual Edit invariant evidence"));
        assert!(!quality_spec.contains("TBD - created by archiving change"));
    }

    #[test]
    fn read_document_source_rejects_binary_nul_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let binary_conf = dir.path().join("binary.conf");
        fs::write(&binary_conf, b"key=value\0\x01binary").unwrap();
        let error = read_document_source(&binary_conf)
            .expect_err("payload containing NUL bytes must be rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}

#[cfg(test)]
mod derived_work_gates {
    use super::{MarkdownDocument, PreviewBlock};
    use crate::work_counters::{WorkCounter, take};

    fn coalesced_html_document(lines: usize) -> String {
        let mut text = String::from("<div>\n");
        for index in 0..lines {
            text.push_str(&format!("<p>line {index}</p>\n"));
        }
        text.push_str("</div>\n");
        text
    }

    #[test]
    fn coalesced_html_events_derive_image_descriptors_once() {
        let text = coalesced_html_document(200);
        take(WorkCounter::HtmlDescriptorPasses);
        let doc = MarkdownDocument::from_text(&text);
        let blocks = doc.preview_blocks_shared();
        let html_blocks = blocks
            .iter()
            .filter(|block| matches!(block, PreviewBlock::Html { .. }))
            .count();
        let passes = take(WorkCounter::HtmlDescriptorPasses);
        assert_eq!(
            html_blocks, 1,
            "consecutive HTML events coalesce into one preview block"
        );
        assert!(
            passes <= html_blocks as u64 * 2,
            "descriptors must be derived once per coalesced block, not once per event: {passes} passes for {html_blocks} block"
        );
        assert!(passes >= 1, "the block must still derive its descriptors");
    }

    #[test]
    fn visual_partition_work_stays_linear_without_images() {
        let mut text = String::new();
        for index in 0..2000 {
            text.push_str(&format!("paragraph {index}\n\n"));
        }
        let doc = MarkdownDocument::from_text(&text);
        let preview_len = doc.preview_blocks_shared().len();
        take(WorkCounter::VisualPartitionVisits);
        let blocks = doc.visual_blocks_shared();
        let visits = take(WorkCounter::VisualPartitionVisits);
        assert!(!blocks.is_empty());
        assert!(
            visits >= preview_len as u64,
            "partitioning must visit every leaf at least once, saw {visits}"
        );
        assert!(
            visits <= 16 * preview_len as u64 + 64,
            "partitioning must stay linear for an image-free document, saw {visits} for {preview_len} preview blocks"
        );
    }

    #[test]
    fn visual_partition_work_stays_linear_with_interleaved_images() {
        let mut text = String::new();
        for index in 0..500 {
            text.push_str(&format!("paragraph {index}\n\n![alt](a.png)\n\n"));
        }
        let doc = MarkdownDocument::from_text(&text);
        let preview_len = doc.preview_blocks_shared().len();
        take(WorkCounter::VisualPartitionVisits);
        let blocks = doc.visual_blocks_shared();
        let visits = take(WorkCounter::VisualPartitionVisits);
        assert!(!blocks.is_empty());
        assert!(
            visits >= preview_len as u64,
            "partitioning must visit every leaf at least once, saw {visits}"
        );
        assert!(
            visits <= 16 * preview_len as u64 + 64,
            "partitioning must stay linear with interleaved images, saw {visits} for {preview_len} preview blocks"
        );
    }
}
