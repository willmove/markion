//! App preference parsing, rendering, and persistence.
//!
//! Preferences persist as TOML (`config.toml`), a design adopted from
//! Typune's filesystem crate: every field is optional and defaulted, and
//! auto-save behavior lives in an `[auto_save]` table. The retired
//! hand-written `key=value` format (`preferences.conf`) is still readable so
//! `load_app_preferences` can migrate it to TOML once, after which the legacy
//! file is ignored.

use std::{collections::BTreeMap, fs, io, path::Path};

use crate::model::{DEFAULT_INTERFACE_ZOOM, INTERFACE_ZOOM_OPTIONS};
use serde::{Deserialize, Serialize};

use crate::model::{
    AppPreferences, AutoSavePreferences, ClipboardImagePolicy, CodeBlockFormatPreferences,
    CodeTheme, CustomImageCommandPreferences, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_PARAGRAPH_SPACING,
    DEFAULT_RENDERED_FONT_SIZE, DEFAULT_SYSTEM_DARK_THEME, DEFAULT_SYSTEM_LIGHT_THEME,
    DocxExportOptions, DocxImagePolicy, DocxPageSize, ExportBackendPreference, ExportPreferences,
    GitPreferences, ImagePreferences, ImageUploaderKind, JsTsFormatterBackend, LocalImagePolicy,
    OutlinePosition, PdfExportOptions, PdfPageSize, PicGoCorePreferences, PicGoHttpPreferences,
    RemoteImagePolicy, SidebarTab, StartupBehavior, normalize_code_font_size,
    normalize_editor_font_size, normalize_heading_menu_max_level,
    normalize_image_transfer_timeout_secs, normalize_paragraph_spacing,
    normalize_rendered_font_size, normalize_system_theme_name,
};

/// File name of the retired `key=value` preferences format, looked for next
/// to the TOML file during migration.
const LEGACY_PREFERENCES_FILE_NAME: &str = "preferences.conf";

/// Serde-facing shape of `config.toml`. Kept separate so `model` stays
/// dependency-free. `#[serde(default)]` on the struct makes every field
/// optional; defaults mirror [`AppPreferences::default`].
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct PreferencesFile {
    theme: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_theme: Option<String>,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    follow_system_appearance: bool,
    #[serde(deserialize_with = "deserialize_system_light_theme")]
    system_light_theme: String,
    #[serde(deserialize_with = "deserialize_system_dark_theme")]
    system_dark_theme: String,
    language: String,
    #[serde(default)]
    check_for_updates_on_startup: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    automatically_download_updates: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_update_check: Option<String>,
    focus_mode: bool,
    typewriter_mode: bool,
    code_line_numbers: bool,
    visual_source_lines: bool,
    read_outline_follows_scroll: bool,
    /// "light" | "dark"; unknown values fall back to dark.
    code_theme: String,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    code_long_line_wrap: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    visual_code_folding: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_code_font_size"
    )]
    code_font_size: Option<u16>,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    preview_adaptive_width: bool,
    #[serde(
        deserialize_with = "deserialize_reading_measure",
        skip_serializing_if = "Option::is_none"
    )]
    reading_measure: Option<u16>,
    #[serde(deserialize_with = "deserialize_editor_font_size")]
    editor_font_size: u16,
    #[serde(deserialize_with = "deserialize_rendered_font_size")]
    rendered_font_size: u16,
    #[serde(deserialize_with = "deserialize_paragraph_spacing")]
    paragraph_spacing: u16,
    #[serde(deserialize_with = "deserialize_line_spacing")]
    line_spacing: u16,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_font_family"
    )]
    editor_font_family: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_font_family"
    )]
    rendered_font_family: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_font_family"
    )]
    code_font_family: Option<String>,
    #[serde(default = "default_heading_menu_max_level")]
    heading_menu_max_level: u8,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    compact_interface: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    compact_translucency: bool,
    #[serde(deserialize_with = "deserialize_interface_zoom")]
    interface_zoom: u16,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    sync_scroll: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    show_hidden_files: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    show_code_files: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    // Old builds always persisted stable_visual_inline, even when the user
    // never touched it. Only an explicit opt-in to the new key reveals syntax.
    show_syntax_markers: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    selection_toolbar_enabled: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    punctuation_adjacent_bold: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    block_handle_menu: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    slash_commands_enabled: bool,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    open_in_current_tab: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    single_instance: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    markdown_auto_pair: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sidebar_visible: Option<bool>,
    /// "files" or "outline"; unknown values fall back to Files like the
    /// legacy format did.
    sidebar_tab: String,
    #[serde(deserialize_with = "deserialize_string_or_default_outline_position")]
    outline_position: String,
    #[serde(default, deserialize_with = "deserialize_optional_bool")]
    outline_visible: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    startup: Option<toml::Value>,
    auto_save: AutoSaveFile,
    code_blocks: CodeBlocksFile,
    git: GitFile,
    export: ExportFile,
    images: ImagesFile,
    ai: markion_ai::AiPreferences,
    /// [shortcuts] table: action id -> GPUI keystroke string.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    shortcuts: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct ImagesFile {
    #[serde(deserialize_with = "deserialize_string_or_default_local_policy")]
    local_policy: String,
    #[serde(deserialize_with = "deserialize_string_or_default_clipboard_policy")]
    clipboard_policy: String,
    #[serde(deserialize_with = "deserialize_string_or_default_remote_policy")]
    remote_policy: String,
    #[serde(deserialize_with = "deserialize_string_or_default_image_directory")]
    directory: String,
    #[serde(deserialize_with = "deserialize_string_or_default_uploader")]
    uploader: String,
    #[serde(deserialize_with = "deserialize_image_timeout_secs")]
    timeout_secs: u64,
    picgo_http: PicGoHttpFile,
    picgo_core: PicGoCoreFile,
    command: ImageCommandFile,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct PicGoHttpFile {
    #[serde(deserialize_with = "deserialize_string_or_default_picgo_endpoint")]
    endpoint: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct PicGoCoreFile {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    executable: Option<String>,
    #[serde(deserialize_with = "deserialize_string_vec")]
    launcher_args: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    config_path: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImageCommandFile {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    executable: Option<String>,
    #[serde(deserialize_with = "deserialize_string_vec")]
    args: Vec<String>,
}

impl Default for ImagesFile {
    fn default() -> Self {
        Self::from(&ImagePreferences::default())
    }
}

impl Default for PicGoHttpFile {
    fn default() -> Self {
        Self {
            endpoint: PicGoHttpPreferences::default().endpoint,
        }
    }
}

impl From<&ImagePreferences> for ImagesFile {
    fn from(preferences: &ImagePreferences) -> Self {
        Self {
            local_policy: preferences.local_policy.config_value().to_string(),
            clipboard_policy: preferences.clipboard_policy.config_value().to_string(),
            remote_policy: preferences.remote_policy.config_value().to_string(),
            directory: preferences.directory.clone(),
            uploader: preferences.uploader.config_value().to_string(),
            timeout_secs: preferences.timeout_secs,
            picgo_http: PicGoHttpFile {
                endpoint: preferences.picgo_http.endpoint.clone(),
            },
            picgo_core: PicGoCoreFile {
                executable: preferences.picgo_core.executable.clone(),
                launcher_args: preferences.picgo_core.launcher_args.clone(),
                config_path: preferences.picgo_core.config_path.clone(),
            },
            command: ImageCommandFile {
                executable: preferences.command.executable.clone(),
                args: preferences.command.args.clone(),
            },
        }
    }
}

impl From<ImagesFile> for ImagePreferences {
    fn from(file: ImagesFile) -> Self {
        let defaults = Self::default();
        let directory = file.directory.trim();
        Self {
            local_policy: LocalImagePolicy::from_config(&file.local_policy),
            clipboard_policy: ClipboardImagePolicy::from_config(&file.clipboard_policy),
            remote_policy: RemoteImagePolicy::from_config(&file.remote_policy),
            directory: if directory.is_empty() {
                defaults.directory
            } else {
                directory.to_string()
            },
            uploader: ImageUploaderKind::from_config(&file.uploader),
            timeout_secs: normalize_image_transfer_timeout_secs(file.timeout_secs as i64),
            picgo_http: PicGoHttpPreferences {
                endpoint: {
                    let endpoint = file.picgo_http.endpoint.trim();
                    if endpoint.is_empty() {
                        defaults.picgo_http.endpoint
                    } else {
                        endpoint.to_string()
                    }
                },
            },
            picgo_core: PicGoCorePreferences {
                executable: file.picgo_core.executable,
                launcher_args: file.picgo_core.launcher_args,
                config_path: file.picgo_core.config_path,
            },
            command: CustomImageCommandPreferences {
                executable: file.command.executable,
                args: file.command.args,
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct AutoSaveFile {
    enabled: bool,
    /// Omitted / invalid values fall back to true (preserve historical write-back).
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    silent_save: bool,
    delay_secs: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct CodeBlocksFile {
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    format_on_paste: bool,
    #[serde(deserialize_with = "deserialize_string_or_default_js_ts_backend")]
    js_ts_backend: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    biome_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    prettier_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    google_java_format_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    java_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    rustfmt_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    ruff_path: Option<String>,
}

impl Default for CodeBlocksFile {
    fn default() -> Self {
        Self::from(&CodeBlockFormatPreferences::default())
    }
}

impl From<&CodeBlockFormatPreferences> for CodeBlocksFile {
    fn from(preferences: &CodeBlockFormatPreferences) -> Self {
        Self {
            format_on_paste: preferences.format_on_paste,
            js_ts_backend: preferences.js_ts_backend.config_value().to_string(),
            biome_path: crate::model::normalize_font_family(preferences.biome_path.as_deref()),
            prettier_path: crate::model::normalize_font_family(
                preferences.prettier_path.as_deref(),
            ),
            google_java_format_path: crate::model::normalize_font_family(
                preferences.google_java_format_path.as_deref(),
            ),
            java_path: crate::model::normalize_font_family(preferences.java_path.as_deref()),
            rustfmt_path: crate::model::normalize_font_family(preferences.rustfmt_path.as_deref()),
            ruff_path: crate::model::normalize_font_family(preferences.ruff_path.as_deref()),
        }
    }
}

impl From<CodeBlocksFile> for CodeBlockFormatPreferences {
    fn from(file: CodeBlocksFile) -> Self {
        Self {
            format_on_paste: file.format_on_paste,
            js_ts_backend: JsTsFormatterBackend::from_config(&file.js_ts_backend),
            biome_path: file.biome_path,
            prettier_path: file.prettier_path,
            google_java_format_path: file.google_java_format_path,
            java_path: file.java_path,
            rustfmt_path: file.rustfmt_path,
            ruff_path: file.ruff_path,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct GitFile {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    executable: Option<String>,
    background_check: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct ExportFile {
    /// "builtin" | "pandoc"; unknown values fall back to builtin.
    backend: String,
    pdf_engine: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    pandoc_path: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    reference_doc: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    pdf_mainfont: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_optional_string"
    )]
    pdf_cjk_font: Option<String>,
    pdf: PdfExportFile,
    docx: DocxExportFile,
}

/// [export.pdf] table: last-used PDF export options.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct PdfExportFile {
    /// "a4" | "letter" | "legal"; unknown values fall back to A4.
    page_size: String,
    /// Page margin in millimetres; non-numeric values fall back to the default.
    #[serde(deserialize_with = "deserialize_pdf_margin_mm")]
    margin_mm: u32,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    toc: bool,
    #[serde(deserialize_with = "deserialize_bool_or_true")]
    page_numbers: bool,
}

impl Default for PdfExportFile {
    fn default() -> Self {
        let defaults = PdfExportOptions::default();
        Self {
            page_size: defaults.page_size.config_value().to_string(),
            margin_mm: defaults.margin_mm,
            toc: defaults.toc,
            page_numbers: defaults.page_numbers,
        }
    }
}

impl From<&PdfExportOptions> for PdfExportFile {
    fn from(options: &PdfExportOptions) -> Self {
        Self {
            page_size: options.page_size.config_value().to_string(),
            margin_mm: options.margin_mm,
            toc: options.toc,
            page_numbers: options.page_numbers,
        }
    }
}

impl From<PdfExportFile> for PdfExportOptions {
    fn from(file: PdfExportFile) -> Self {
        Self {
            page_size: PdfPageSize::from_config(&file.page_size),
            margin_mm: file.margin_mm,
            toc: file.toc,
            page_numbers: file.page_numbers,
        }
    }
}

/// [export.docx] table: last-used DOCX export options.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct DocxExportFile {
    /// "a4" | "letter" | "legal"; unknown values fall back to A4.
    page_size: String,
    #[serde(deserialize_with = "deserialize_bool_or_false")]
    toc: bool,
    /// "embed" | "text-fallback"; unknown values fall back to embed.
    image_policy: String,
    layout: crate::WordLayout,
}

impl Default for DocxExportFile {
    fn default() -> Self {
        let defaults = DocxExportOptions::default();
        Self {
            page_size: defaults.page_size.config_value().to_string(),
            toc: defaults.toc,
            image_policy: defaults.image_policy.config_value().to_string(),
            layout: defaults.layout,
        }
    }
}

impl From<&DocxExportOptions> for DocxExportFile {
    fn from(options: &DocxExportOptions) -> Self {
        Self {
            page_size: options.page_size.config_value().to_string(),
            toc: options.toc,
            image_policy: options.image_policy.config_value().to_string(),
            layout: options.layout.clone(),
        }
    }
}

impl From<DocxExportFile> for DocxExportOptions {
    fn from(file: DocxExportFile) -> Self {
        Self {
            page_size: DocxPageSize::from_config(&file.page_size),
            toc: file.toc,
            image_policy: DocxImagePolicy::from_config(&file.image_policy),
            layout: file.layout.normalized(),
        }
    }
}

impl Default for ExportFile {
    fn default() -> Self {
        let defaults = ExportPreferences::default();
        Self {
            backend: defaults.backend.config_value().to_string(),
            pdf_engine: defaults.pdf_engine,
            pandoc_path: defaults.pandoc_path,
            reference_doc: defaults.reference_doc,
            pdf_mainfont: defaults.pdf_mainfont,
            pdf_cjk_font: defaults.pdf_cjk_font,
            pdf: PdfExportFile::default(),
            docx: DocxExportFile::default(),
        }
    }
}

impl Default for PreferencesFile {
    fn default() -> Self {
        Self::from(&AppPreferences::default())
    }
}

impl Default for AutoSaveFile {
    fn default() -> Self {
        let defaults = AutoSavePreferences::default();
        Self {
            enabled: defaults.enabled,
            silent_save: defaults.silent_save,
            delay_secs: defaults.delay_secs,
        }
    }
}

fn startup_to_toml(startup: &StartupBehavior) -> Option<toml::Value> {
    let (mode, path) = match startup {
        StartupBehavior::RestoreSession => return None,
        StartupBehavior::Blank => ("blank", None),
        StartupBehavior::OpenFile(path) => ("file", path.as_deref()),
        StartupBehavior::OpenFolder(path) => ("folder", path.as_deref()),
    };
    let mut table = toml::Table::new();
    table.insert("mode".into(), mode.into());
    if let Some(path) = path.and_then(Path::to_str) {
        table.insert("path".into(), path.into());
    }
    Some(toml::Value::Table(table))
}

fn startup_from_toml(startup: Option<toml::Value>) -> StartupBehavior {
    let Some(toml::Value::Table(table)) = startup else {
        return StartupBehavior::default();
    };
    let path = table
        .get("path")
        .and_then(toml::Value::as_str)
        .filter(|path| !path.is_empty())
        .map(Into::into);
    match table.get("mode").and_then(toml::Value::as_str) {
        Some("blank") => StartupBehavior::Blank,
        Some("file") => StartupBehavior::OpenFile(path),
        Some("folder") => StartupBehavior::OpenFolder(path),
        _ => StartupBehavior::default(),
    }
}

impl From<&AppPreferences> for PreferencesFile {
    fn from(preferences: &AppPreferences) -> Self {
        Self {
            theme: preferences.theme.clone(),
            custom_theme: preferences.custom_theme.clone(),
            follow_system_appearance: preferences.follow_system_appearance,
            system_light_theme: normalize_system_theme_name(
                &preferences.system_light_theme,
                DEFAULT_SYSTEM_LIGHT_THEME,
            ),
            system_dark_theme: normalize_system_theme_name(
                &preferences.system_dark_theme,
                DEFAULT_SYSTEM_DARK_THEME,
            ),
            language: preferences.language.clone(),
            check_for_updates_on_startup: preferences.check_for_updates_on_startup,
            automatically_download_updates: preferences.automatically_download_updates,
            last_update_check: preferences.last_update_check.clone(),
            focus_mode: preferences.focus_mode,
            typewriter_mode: preferences.typewriter_mode,
            code_line_numbers: preferences.code_line_numbers,
            visual_source_lines: preferences.visual_source_lines,
            read_outline_follows_scroll: preferences.read_outline_follows_scroll,
            code_theme: preferences.code_theme.config_value().to_string(),
            code_long_line_wrap: preferences.code_long_line_wrap,
            visual_code_folding: preferences.visual_code_folding,
            code_font_size: preferences
                .code_font_size
                .map(|size| normalize_code_font_size(size as i64)),
            preview_adaptive_width: preferences.preview_adaptive_width,
            reading_measure: preferences.reading_measure,
            editor_font_size: normalize_editor_font_size(preferences.editor_font_size as i64),
            rendered_font_size: normalize_rendered_font_size(preferences.rendered_font_size as i64),
            paragraph_spacing: normalize_paragraph_spacing(preferences.paragraph_spacing as i64),
            line_spacing: crate::model::normalize_line_spacing(preferences.line_spacing as i64),
            editor_font_family: crate::model::normalize_font_family(
                preferences.editor_font_family.as_deref(),
            ),
            rendered_font_family: crate::model::normalize_font_family(
                preferences.rendered_font_family.as_deref(),
            ),
            code_font_family: crate::model::normalize_font_family(
                preferences.code_font_family.as_deref(),
            ),
            heading_menu_max_level: preferences.heading_menu_max_level,
            compact_interface: preferences.compact_interface,
            compact_translucency: preferences.compact_translucency,
            interface_zoom: preferences.interface_zoom,
            sync_scroll: preferences.sync_scroll,
            show_hidden_files: preferences.show_hidden_files,
            show_code_files: preferences.show_code_files,
            show_syntax_markers: !preferences.stable_visual_inline,
            selection_toolbar_enabled: preferences.selection_toolbar_enabled,
            punctuation_adjacent_bold: preferences.punctuation_adjacent_bold,
            block_handle_menu: preferences.block_handle_menu,
            slash_commands_enabled: preferences.slash_commands_enabled,
            open_in_current_tab: preferences.open_in_current_tab,
            single_instance: preferences.single_instance,
            markdown_auto_pair: preferences.markdown_auto_pair,
            sidebar_visible: preferences.sidebar_visible,
            sidebar_tab: match preferences.sidebar_tab {
                SidebarTab::Files => "files".to_string(),
                SidebarTab::Outline => "outline".to_string(),
            },
            outline_position: preferences.outline_position.config_value().to_string(),
            outline_visible: Some(preferences.outline_visible),
            startup: startup_to_toml(&preferences.startup),
            auto_save: AutoSaveFile {
                enabled: preferences.auto_save.enabled,
                silent_save: preferences.auto_save.silent_save,
                delay_secs: preferences.auto_save.delay_secs,
            },
            code_blocks: CodeBlocksFile::from(&preferences.code_blocks),
            git: GitFile {
                executable: crate::model::normalize_font_family(
                    preferences.git.executable.as_deref(),
                ),
                background_check: preferences.git.background_check,
            },
            export: ExportFile {
                backend: preferences.export.backend.config_value().to_string(),
                pdf_engine: preferences.export.pdf_engine.clone(),
                pandoc_path: preferences.export.pandoc_path.clone(),
                reference_doc: preferences.export.reference_doc.clone(),
                pdf_mainfont: preferences.export.pdf_mainfont.clone(),
                pdf_cjk_font: preferences.export.pdf_cjk_font.clone(),
                pdf: PdfExportFile::from(&preferences.export.pdf),
                docx: DocxExportFile::from(&preferences.export.docx),
            },
            images: ImagesFile::from(&preferences.images),
            ai: preferences.ai.clone(),
            shortcuts: preferences.shortcut_overrides.clone(),
        }
    }
}

impl From<PreferencesFile> for AppPreferences {
    fn from(file: PreferencesFile) -> Self {
        Self {
            theme: file.theme,
            custom_theme: file.custom_theme.filter(|name| !name.is_empty()),
            follow_system_appearance: file.follow_system_appearance,
            system_light_theme: normalize_system_theme_name(
                &file.system_light_theme,
                DEFAULT_SYSTEM_LIGHT_THEME,
            ),
            system_dark_theme: normalize_system_theme_name(
                &file.system_dark_theme,
                DEFAULT_SYSTEM_DARK_THEME,
            ),
            language: file.language,
            check_for_updates_on_startup: file.check_for_updates_on_startup,
            automatically_download_updates: file.automatically_download_updates,
            last_update_check: file.last_update_check,
            focus_mode: file.focus_mode,
            typewriter_mode: file.typewriter_mode,
            code_line_numbers: file.code_line_numbers,
            visual_source_lines: file.visual_source_lines,
            read_outline_follows_scroll: file.read_outline_follows_scroll,
            code_theme: CodeTheme::from_config(&file.code_theme),
            code_long_line_wrap: file.code_long_line_wrap,
            visual_code_folding: file.visual_code_folding,
            code_font_size: file
                .code_font_size
                .map(|size| normalize_code_font_size(size as i64)),
            preview_adaptive_width: file.preview_adaptive_width,
            reading_measure: file.reading_measure,
            editor_font_size: normalize_editor_font_size(file.editor_font_size as i64),
            rendered_font_size: normalize_rendered_font_size(file.rendered_font_size as i64),
            paragraph_spacing: normalize_paragraph_spacing(file.paragraph_spacing as i64),
            line_spacing: crate::model::normalize_line_spacing(file.line_spacing as i64),
            editor_font_family: crate::model::normalize_font_family(
                file.editor_font_family.as_deref(),
            ),
            rendered_font_family: crate::model::normalize_font_family(
                file.rendered_font_family.as_deref(),
            ),
            code_font_family: crate::model::normalize_font_family(file.code_font_family.as_deref()),
            heading_menu_max_level: normalize_heading_menu_max_level(file.heading_menu_max_level),
            compact_interface: file.compact_interface,
            compact_translucency: file.compact_translucency,
            interface_zoom: file.interface_zoom,
            sync_scroll: file.sync_scroll,
            show_hidden_files: file.show_hidden_files,
            show_code_files: file.show_code_files,
            stable_visual_inline: !file.show_syntax_markers,
            selection_toolbar_enabled: file.selection_toolbar_enabled,
            punctuation_adjacent_bold: file.punctuation_adjacent_bold,
            block_handle_menu: file.block_handle_menu,
            slash_commands_enabled: file.slash_commands_enabled,
            open_in_current_tab: file.open_in_current_tab,
            single_instance: file.single_instance,
            markdown_auto_pair: file.markdown_auto_pair,
            sidebar_visible: file.sidebar_visible,
            sidebar_tab: match file.sidebar_tab.to_ascii_lowercase().as_str() {
                "outline" => SidebarTab::Outline,
                // `sync` was a persistent sidebar destination before Backup
                // and Sync moved to transient workspace chrome. Treat it as
                // Files without touching any repository policy or recovery.
                "sync" => SidebarTab::Files,
                _ => SidebarTab::Files,
            },
            outline_position: OutlinePosition::from_config(&file.outline_position),
            outline_visible: file
                .outline_visible
                .or(file.sidebar_visible)
                .unwrap_or(true),
            startup: startup_from_toml(file.startup),
            auto_save: AutoSavePreferences {
                enabled: file.auto_save.enabled,
                silent_save: file.auto_save.silent_save,
                delay_secs: crate::model::normalize_auto_save_delay_secs(
                    file.auto_save.delay_secs as i64,
                ),
            },
            code_blocks: file.code_blocks.into(),
            git: GitPreferences {
                executable: file.git.executable,
                background_check: file.git.background_check,
            },
            export: ExportPreferences {
                backend: ExportBackendPreference::from_config(&file.export.backend),
                pdf_engine: {
                    let engine = file.export.pdf_engine.trim().to_string();
                    if engine.is_empty() {
                        ExportPreferences::default().pdf_engine
                    } else {
                        engine
                    }
                },
                pandoc_path: file.export.pandoc_path,
                reference_doc: file.export.reference_doc,
                pdf_mainfont: file.export.pdf_mainfont,
                pdf_cjk_font: file.export.pdf_cjk_font,
                pdf: file.export.pdf.into(),
                docx: file.export.docx.into(),
            },
            images: file.images.into(),
            ai: file.ai,
            shortcut_overrides: file.shortcuts,
        }
    }
}

/// Loads preferences from the TOML file at `path`. When the file does not
/// exist but a legacy `preferences.conf` sits next to it, the legacy values
/// are migrated: parsed, written out as TOML to `path`, and returned. The
/// legacy file is left in place and ignored on subsequent loads.
pub fn load_app_preferences(path: impl AsRef<Path>) -> io::Result<AppPreferences> {
    let path = path.as_ref();
    if path.exists() {
        return parse_app_preferences(&fs::read_to_string(path)?);
    }

    if let Some(legacy_path) = path
        .parent()
        .map(|dir| dir.join(LEGACY_PREFERENCES_FILE_NAME))
        .filter(|candidate| candidate.exists())
    {
        let preferences = parse_legacy_app_preferences(&fs::read_to_string(&legacy_path)?)?;
        save_app_preferences(path, &preferences)?;
        tracing::info!(
            legacy = %legacy_path.display(),
            config = %path.display(),
            "migrated legacy preferences to TOML"
        );
        return Ok(preferences);
    }

    Ok(AppPreferences::default())
}

pub fn save_app_preferences(
    path: impl AsRef<Path>,
    preferences: &AppPreferences,
) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    super::atomic_write(path, render_app_preferences(preferences).as_bytes())
}

/// Parses the TOML preferences format. Missing fields take their defaults.
pub fn parse_app_preferences(text: &str) -> io::Result<AppPreferences> {
    let file: PreferencesFile = toml::from_str(text)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err.to_string()))?;
    Ok(file.into())
}

/// Renders preferences as TOML (the on-disk `config.toml` format).
pub fn render_app_preferences(preferences: &AppPreferences) -> String {
    toml::to_string_pretty(&PreferencesFile::from(preferences))
        .expect("preferences serialize to TOML")
}

/// Parses the retired `key=value` format. Kept only as the migration reader
/// for pre-TOML installations.
pub fn parse_legacy_app_preferences(text: &str) -> io::Result<AppPreferences> {
    let mut preferences = AppPreferences::default();
    for (line_index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid preference line {}", line_index + 1),
            ));
        };
        match key.trim() {
            "theme" => preferences.theme = value.trim().to_string(),
            "custom_theme" => {
                let value = value.trim();
                preferences.custom_theme = (!value.is_empty()).then(|| value.to_string());
            }
            "focus_mode" => preferences.focus_mode = parse_preference_bool(value.trim())?,
            "typewriter_mode" => {
                preferences.typewriter_mode = parse_preference_bool(value.trim())?;
            }
            "code_line_numbers" => {
                preferences.code_line_numbers = parse_preference_bool(value.trim())?;
            }
            "preview_adaptive_width" => {
                preferences.preview_adaptive_width = parse_preference_bool(value.trim())?;
            }
            "sync_scroll" => {
                preferences.sync_scroll = parse_preference_bool(value.trim())?;
            }
            "sidebar_visible" => {
                preferences.sidebar_visible = Some(parse_preference_bool(value.trim())?);
            }
            "sidebar_tab" => {
                preferences.sidebar_tab = match value.trim().to_ascii_lowercase().as_str() {
                    "outline" => SidebarTab::Outline,
                    "sync" => SidebarTab::Files,
                    // Unknown / missing values fall back to Files.
                    _ => SidebarTab::Files,
                };
            }
            "language" => {
                let value = value.trim();
                if !value.is_empty() {
                    preferences.language = value.to_string();
                }
            }
            _ => {}
        }
    }
    Ok(preferences)
}

pub(crate) fn parse_preference_bool(value: &str) -> io::Result<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid boolean preference value '{value}'"),
        )),
    }
}

fn default_heading_menu_max_level() -> u8 {
    AppPreferences::default().heading_menu_max_level
}

fn deserialize_bool_or_false<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

fn deserialize_optional_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value.as_bool())
}

fn deserialize_bool_or_true<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(true))
}

fn deserialize_pdf_margin_mm<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let parsed =
        deserialize_integer_or(deserializer, i64::from(crate::model::DEFAULT_PDF_MARGIN_MM))?;
    Ok(u32::try_from(parsed).unwrap_or(crate::model::DEFAULT_PDF_MARGIN_MM))
}

fn deserialize_image_timeout_secs<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let parsed = deserialize_integer_or(
        deserializer,
        crate::model::DEFAULT_IMAGE_TRANSFER_TIMEOUT_SECS as i64,
    )?;
    Ok(normalize_image_transfer_timeout_secs(parsed))
}

macro_rules! string_or_default_deserializer {
    ($name:ident, $default:expr) => {
        fn $name<'de, D>(deserializer: D) -> Result<String, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let value = toml::Value::deserialize(deserializer)?;
            Ok(value
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| $default))
        }
    };
}

string_or_default_deserializer!(
    deserialize_string_or_default_outline_position,
    OutlinePosition::default().config_value().to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_local_policy,
    LocalImagePolicy::default().config_value().to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_clipboard_policy,
    ClipboardImagePolicy::default().config_value().to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_remote_policy,
    RemoteImagePolicy::default().config_value().to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_image_directory,
    crate::model::DEFAULT_IMAGE_RESOURCE_DIRECTORY.to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_uploader,
    ImageUploaderKind::default().config_value().to_string()
);
string_or_default_deserializer!(
    deserialize_string_or_default_picgo_endpoint,
    PicGoHttpPreferences::default().endpoint
);

fn deserialize_string_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect())
}

fn deserialize_system_light_theme<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .map(|name| normalize_system_theme_name(name, DEFAULT_SYSTEM_LIGHT_THEME))
        .unwrap_or_else(|| DEFAULT_SYSTEM_LIGHT_THEME.to_string()))
}

fn deserialize_system_dark_theme<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .map(|name| normalize_system_theme_name(name, DEFAULT_SYSTEM_DARK_THEME))
        .unwrap_or_else(|| DEFAULT_SYSTEM_DARK_THEME.to_string()))
}

fn deserialize_interface_zoom<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = deserialize_integer_or(deserializer, i64::from(DEFAULT_INTERFACE_ZOOM))?;
    Ok(u16::try_from(value)
        .ok()
        .filter(|value| INTERFACE_ZOOM_OPTIONS.contains(value))
        .unwrap_or(DEFAULT_INTERFACE_ZOOM))
}

fn deserialize_editor_font_size<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(normalize_editor_font_size(deserialize_integer_or(
        deserializer,
        DEFAULT_EDITOR_FONT_SIZE as i64,
    )?))
}

fn deserialize_rendered_font_size<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(normalize_rendered_font_size(deserialize_integer_or(
        deserializer,
        DEFAULT_RENDERED_FONT_SIZE as i64,
    )?))
}

fn deserialize_reading_measure<'de, D>(deserializer: D) -> Result<Option<u16>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = deserialize_integer_or(deserializer, 0)?;
    Ok((32..=60).contains(&value).then_some(value as u16))
}

fn deserialize_line_spacing<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(crate::model::normalize_line_spacing(
        deserialize_integer_or(deserializer, crate::model::DEFAULT_LINE_SPACING as i64)?,
    ))
}

fn deserialize_paragraph_spacing<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(normalize_paragraph_spacing(deserialize_integer_or(
        deserializer,
        DEFAULT_PARAGRAPH_SPACING as i64,
    )?))
}

/// Explicit code font size: an integer is clamped to the supported range;
/// any other value type (or absence) means "follow the reading size".
fn deserialize_optional_code_font_size<'de, D>(deserializer: D) -> Result<Option<u16>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_integer()
        .map(|size| normalize_code_font_size(size)))
}

fn deserialize_integer_or<'de, D>(deserializer: D, default: i64) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value.as_integer().unwrap_or(default))
}

/// Font-family preferences are free-form strings: a string value is kept
/// (trimmed; empty treated as unset), any other value type degrades to unset
/// rather than blocking startup.
fn deserialize_optional_font_family<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(crate::model::normalize_font_family(value.as_str()))
}

/// Path-like config strings (`export.pandoc_path`, `export.reference_doc`):
/// a string value is kept (trimmed; empty treated as unset), any other value
/// type degrades to unset rather than blocking startup.
fn deserialize_string_or_default_js_ts_backend<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .map(JsTsFormatterBackend::from_config)
        .unwrap_or_default()
        .config_value()
        .to_string())
}

fn deserialize_optional_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(crate::model::normalize_font_family(value.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follow_system_appearance_defaults_and_round_trips_with_manual_theme() {
        let older = "theme = 'Forest'\ncustom_theme = 'Midnight'\nlanguage = 'zh'\n";
        for setting in [
            "",
            "follow_system_appearance = false",
            "follow_system_appearance = 'true'",
            "follow_system_appearance = 1",
            "[follow_system_appearance]\nenabled = true",
        ] {
            let preferences = parse_app_preferences(&format!("{older}{setting}")).unwrap();
            assert!(!preferences.follow_system_appearance, "{setting}");
            assert_eq!(preferences.system_light_theme, DEFAULT_SYSTEM_LIGHT_THEME);
            assert_eq!(preferences.system_dark_theme, DEFAULT_SYSTEM_DARK_THEME);
            assert_eq!(preferences.theme, "Forest");
            assert_eq!(preferences.custom_theme.as_deref(), Some("Midnight"));
            assert_eq!(preferences.language, "zh");
        }

        for invalid_slots in [
            "system_light_theme = ''\nsystem_dark_theme = '   '\n",
            "system_light_theme = 123\nsystem_dark_theme = true\n",
            "[system_light_theme]\nname = 'Solar'\n[system_dark_theme]\nname = 'One Dark'\n",
        ] {
            let preferences = parse_app_preferences(&format!(
                "{older}follow_system_appearance = true\n{invalid_slots}"
            ))
            .unwrap();
            assert!(preferences.follow_system_appearance, "{invalid_slots}");
            assert_eq!(preferences.system_light_theme, DEFAULT_SYSTEM_LIGHT_THEME);
            assert_eq!(preferences.system_dark_theme, DEFAULT_SYSTEM_DARK_THEME);
            assert_eq!(preferences.theme, "Forest");
            assert_eq!(preferences.custom_theme.as_deref(), Some("Midnight"));
        }

        let enabled = parse_app_preferences(&format!(
            "{older}follow_system_appearance = true\nsystem_light_theme = '  GitHub Light  '\nsystem_dark_theme = 'Midnight'\n"
        ))
        .unwrap();
        assert!(enabled.follow_system_appearance);
        assert_eq!(enabled.system_light_theme, "GitHub Light");
        assert_eq!(enabled.system_dark_theme, "Midnight");
        assert_eq!(
            parse_app_preferences(&render_app_preferences(&enabled)).unwrap(),
            enabled
        );
    }

    #[test]
    fn interface_zoom_rejects_invalid_values_without_losing_other_settings() {
        for setting in [
            "",
            "interface_zoom = -100",
            "interface_zoom = 999",
            "interface_zoom = '125%'",
        ] {
            let preferences = parse_app_preferences(&format!("theme = 'Ink'\n{setting}")).unwrap();
            assert_eq!(preferences.interface_zoom, DEFAULT_INTERFACE_ZOOM);
            assert_eq!(preferences.theme, "Ink");
        }
    }

    #[test]
    fn startup_preferences_round_trip_and_default_independently() {
        for startup in [
            StartupBehavior::RestoreSession,
            StartupBehavior::Blank,
            StartupBehavior::OpenFile(Some(r"C:\Notes\每日计划.md".into())),
            StartupBehavior::OpenFolder(Some("/home/writer/Work notes".into())),
            StartupBehavior::OpenFolder(None),
        ] {
            let preferences = AppPreferences {
                startup,
                ..AppPreferences::default()
            };
            let saved = render_app_preferences(&preferences);
            assert_eq!(parse_app_preferences(&saved).unwrap(), preferences);
            assert_eq!(
                saved.contains("[startup]"),
                preferences.startup != StartupBehavior::RestoreSession
            );
        }

        for section in [
            "",
            "startup = false",
            "[startup]\nmode = 3",
            "[startup]\nmode = 'future'",
        ] {
            let preferences = parse_app_preferences(&format!("theme = 'Ink'\n{section}")).unwrap();
            assert_eq!(preferences.theme, "Ink");
            assert_eq!(preferences.startup, StartupBehavior::RestoreSession);
        }
        let malformed_path = parse_app_preferences("[startup]\nmode = 'file'\npath = 3").unwrap();
        assert_eq!(malformed_path.startup, StartupBehavior::OpenFile(None));
        let legacy = parse_legacy_app_preferences("theme=Ink").unwrap();
        assert_eq!(legacy.startup, StartupBehavior::RestoreSession);
    }

    #[test]
    fn code_blocks_preferences_round_trip_and_default_safely() {
        let missing = parse_app_preferences("theme = 'Paper'\n").unwrap();
        assert!(!missing.code_blocks.format_on_paste);
        assert_eq!(
            missing.code_blocks.js_ts_backend,
            JsTsFormatterBackend::Auto
        );
        assert_eq!(missing.code_blocks.biome_path, None);

        let malformed = parse_app_preferences(
            "[code_blocks]\nformat_on_paste = 'yes'\njs_ts_backend = 42\nbiome_path = '   '\n",
        )
        .unwrap();
        assert!(!malformed.code_blocks.format_on_paste);
        assert_eq!(
            malformed.code_blocks.js_ts_backend,
            JsTsFormatterBackend::Auto
        );
        assert_eq!(malformed.code_blocks.biome_path, None);

        let prefs = AppPreferences {
            code_blocks: CodeBlockFormatPreferences {
                format_on_paste: true,
                js_ts_backend: JsTsFormatterBackend::Biome,
                biome_path: Some("C:/Tools With Space/biome.exe".into()),
                prettier_path: Some("prettier.cmd".into()),
                google_java_format_path: Some("D:/jars/google-java-format.jar".into()),
                java_path: Some("C:/Java/bin/java.exe".into()),
                rustfmt_path: Some("rustfmt".into()),
                ruff_path: Some("ruff".into()),
            },
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&prefs);
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.code_blocks, prefs.code_blocks);
    }

    #[test]
    fn ai_defaults_and_malformed_fields_preserve_other_preferences() {
        let old = parse_app_preferences("theme = 'Ink'\nlanguage = 'zh'\n").unwrap();
        assert!(!old.ai.enabled);
        assert_eq!(old.theme, "Ink");
        let malformed = parse_app_preferences("theme = 'Forest'\n[ai]\nenabled = true\nselected_profile = 'bad'\n[[ai.profiles]]\nid = 'bad'\nendpoint = false\n").unwrap();
        assert_eq!(malformed.theme, "Forest");
        assert!(malformed.ai.request_profile().is_err());
        let invalid = parse_app_preferences("language = 'zh'\nai = 'wrong'\n").unwrap();
        assert_eq!(invalid.language, "zh");
        assert!(!invalid.ai.enabled);
    }

    #[test]
    fn ai_profiles_round_trip_without_credentials() {
        let mut preferences = AppPreferences::default();
        let mut local = markion_ai::Profile::preset("local", "local-notes");
        local.model = "installed-model".into();
        preferences.ai.profiles.push(local);
        preferences.ai.selected_profile = "local-notes".into();
        preferences.ai.enabled = true;
        preferences.ai.writing_guidance = "Preserve Markdown headings".into();
        let rendered = render_app_preferences(&preferences);
        assert!(!rendered.contains("api_key"));
        assert!(!rendered.contains("credential"));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.ai, preferences.ai);
        parsed.ai.request_profile().unwrap();
    }

    #[test]
    fn shortcut_overrides_round_trip_and_empty_table_is_omitted() {
        let defaults = render_app_preferences(&AppPreferences::default());
        assert!(
            !defaults.contains("[shortcuts]"),
            "empty shortcut overrides must not create a TOML table: {defaults}"
        );

        let mut preferences = AppPreferences::default();
        preferences
            .shortcut_overrides
            .insert("bold".to_string(), "ctrl-alt-b".to_string());
        preferences
            .shortcut_overrides
            .insert("show-shortcuts".to_string(), "f9".to_string());

        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("[shortcuts]"));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.shortcut_overrides, preferences.shortcut_overrides);
    }

    #[test]
    fn optional_reading_measure_is_backward_compatible() {
        for input in [
            "",
            "reading_measure = -1",
            "reading_measure = 61",
            "reading_measure = 'wide'",
        ] {
            assert_eq!(parse_app_preferences(input).unwrap().reading_measure, None);
        }
        for em in [32, 44, 60] {
            let text = render_app_preferences(&AppPreferences {
                reading_measure: Some(em),
                ..Default::default()
            });
            assert_eq!(
                parse_app_preferences(&text).unwrap().reading_measure,
                Some(em)
            );
        }
    }

    #[test]
    fn typography_preferences_round_trip_and_default_when_missing() {
        let preferences = AppPreferences {
            editor_font_size: 18,
            rendered_font_size: 20,
            paragraph_spacing: 96,
            line_spacing: 150,
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.editor_font_size, 18);
        assert_eq!(parsed.rendered_font_size, 20);
        assert_eq!(parsed.paragraph_spacing, 96);
        assert_eq!(parsed.line_spacing, 150);

        let missing = parse_app_preferences("theme = \"Paper\"\n").unwrap();
        assert_eq!(missing.editor_font_size, DEFAULT_EDITOR_FONT_SIZE);
        assert_eq!(missing.rendered_font_size, DEFAULT_RENDERED_FONT_SIZE);
        assert_eq!(missing.paragraph_spacing, DEFAULT_PARAGRAPH_SPACING);
        assert_eq!(missing.line_spacing, crate::model::DEFAULT_LINE_SPACING);
    }

    #[test]
    fn line_spacing_defaults_malformed_values_and_bounds_numeric_extremes() {
        for value in ["\"wide\"", "true", "[]", "{}", "1.5"] {
            let parsed = parse_app_preferences(&format!("line_spacing = {value}\n")).unwrap();
            assert_eq!(parsed.line_spacing, 100, "{value}");
        }
        for (input, expected) in [
            (i64::MIN, 75),
            (74, 75),
            (127, 127),
            (301, 300),
            (i64::MAX, 300),
        ] {
            let parsed = parse_app_preferences(&format!("line_spacing = {input}\n")).unwrap();
            assert_eq!(parsed.line_spacing, expected);
        }
        assert_eq!(normalize_paragraph_spacing(96), 96);
        assert_eq!(normalize_paragraph_spacing(i64::MAX), 128);
    }

    #[test]
    fn typography_preferences_default_invalid_types_and_clamp_numbers() {
        let invalid = parse_app_preferences(
            "editor_font_size = \"large\"\nrendered_font_size = false\nparagraph_spacing = []\n",
        )
        .unwrap();
        assert_eq!(invalid.editor_font_size, DEFAULT_EDITOR_FONT_SIZE);
        assert_eq!(invalid.rendered_font_size, DEFAULT_RENDERED_FONT_SIZE);
        assert_eq!(invalid.paragraph_spacing, DEFAULT_PARAGRAPH_SPACING);

        let bounded = parse_app_preferences(
            "editor_font_size = -5\nrendered_font_size = 1000\nparagraph_spacing = 1000\n",
        )
        .unwrap();
        assert_eq!(bounded.editor_font_size, crate::model::MIN_EDITOR_FONT_SIZE);
        assert_eq!(
            bounded.rendered_font_size,
            crate::model::MAX_RENDERED_FONT_SIZE
        );
        assert_eq!(
            bounded.paragraph_spacing,
            crate::model::MAX_PARAGRAPH_SPACING
        );
    }

    #[test]
    fn typography_normalizers_apply_documented_bounds() {
        assert_eq!(
            normalize_editor_font_size(i64::MIN),
            crate::model::MIN_EDITOR_FONT_SIZE
        );
        assert_eq!(
            normalize_editor_font_size(i64::MAX),
            crate::model::MAX_EDITOR_FONT_SIZE
        );
        assert_eq!(
            normalize_rendered_font_size(i64::MIN),
            crate::model::MIN_RENDERED_FONT_SIZE
        );
        assert_eq!(
            normalize_rendered_font_size(i64::MAX),
            crate::model::MAX_RENDERED_FONT_SIZE
        );
        assert_eq!(normalize_paragraph_spacing(i64::MIN), 0);
        assert_eq!(
            normalize_paragraph_spacing(i64::MAX),
            crate::model::MAX_PARAGRAPH_SPACING
        );
    }

    #[test]
    fn sync_scroll_defaults_to_false() {
        assert!(!AppPreferences::default().sync_scroll);
    }

    #[test]
    fn right_outline_visibility_is_independent_and_legacy_values_inherit_sidebar() {
        for files_visible in [false, true] {
            for outline_visible in [false, true] {
                let preferences = AppPreferences {
                    outline_position: OutlinePosition::Right,
                    sidebar_visible: Some(files_visible),
                    outline_visible,
                    ..AppPreferences::default()
                };
                assert_eq!(
                    parse_app_preferences(&render_app_preferences(&preferences)).unwrap(),
                    preferences
                );
            }
            for extra in ["", "outline_visible = 1\n", "outline_visible = \"bad\"\n"] {
                let parsed = parse_app_preferences(&format!(
                    "sidebar_visible = {files_visible}\noutline_position = \"right\"\n{extra}"
                ))
                .unwrap();
                assert_eq!(parsed.outline_visible, files_visible);
                assert_eq!(parsed.sidebar_visible, Some(files_visible));
            }
        }
    }

    #[test]
    fn outline_position_round_trips_both_sides() {
        for position in [OutlinePosition::Left, OutlinePosition::Right] {
            let preferences = AppPreferences {
                outline_position: position,
                sidebar_tab: SidebarTab::Outline,
                ..AppPreferences::default()
            };
            let rendered = render_app_preferences(&preferences);
            assert!(rendered.contains(&format!(
                "outline_position = \"{}\"",
                position.config_value()
            )));
            assert_eq!(parse_app_preferences(&rendered).unwrap(), preferences);
        }
    }

    #[test]
    fn outline_position_defaults_locally_for_missing_or_invalid_values() {
        assert_eq!(
            AppPreferences::default().outline_position,
            OutlinePosition::Left
        );
        for value in [
            "",
            "outline_position = \"unknown\"\n",
            "outline_position = 1\n",
            "outline_position = true\n",
            "outline_position = []\n",
            "outline_position = {}\n",
        ] {
            let parsed = parse_app_preferences(&format!("theme = \"Forest\"\n{value}")).unwrap();
            assert_eq!(parsed.outline_position, OutlinePosition::Left, "{value}");
            assert_eq!(parsed.theme, "Forest", "{value}");
        }
        assert_eq!(
            parse_app_preferences("outline_position = \"RIGHT\"\n")
                .unwrap()
                .outline_position,
            OutlinePosition::Right
        );
    }

    #[test]
    fn legacy_sync_sidebar_selection_migrates_to_files() {
        let parsed = parse_app_preferences("sidebar_tab = \"sync\"\n").unwrap();
        assert_eq!(parsed.sidebar_tab, SidebarTab::Files);
        let rendered = render_app_preferences(&parsed);
        assert!(rendered.contains("sidebar_tab = \"files\""));
        assert!(!rendered.contains("sidebar_tab = \"sync\""));

        let legacy = parse_legacy_app_preferences("sidebar_tab = sync\n").unwrap();
        assert_eq!(legacy.sidebar_tab, SidebarTab::Files);
    }

    #[test]
    fn code_display_preferences_round_trip() {
        let preferences = AppPreferences {
            code_theme: CodeTheme::Light,
            code_long_line_wrap: false,
            visual_code_folding: true,
            code_font_size: Some(16),
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("code_theme = \"light\""));
        assert!(rendered.contains("code_long_line_wrap = false"));
        assert!(rendered.contains("visual_code_folding = true"));
        assert!(rendered.contains("code_font_size = 16"));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.code_theme, CodeTheme::Light);
        assert!(!parsed.code_long_line_wrap);
        assert!(parsed.visual_code_folding);
        assert_eq!(parsed.code_font_size, Some(16));

        // The default (dark / wrapped / follow reading size) omits the size key.
        let defaults = render_app_preferences(&AppPreferences::default());
        assert!(defaults.contains("code_theme = \"dark\""));
        assert!(defaults.contains("code_long_line_wrap = true"));
        assert!(defaults.contains("visual_code_folding = false"));
        assert!(!defaults.contains("code_font_size"));
    }

    #[test]
    fn reading_display_choices_round_trip_without_changing_legacy_defaults() {
        let defaults = AppPreferences::default();
        assert!(!defaults.visual_source_lines && !defaults.read_outline_follows_scroll);
        let preferences = AppPreferences {
            code_theme: CodeTheme::Follow,
            visual_source_lines: true,
            read_outline_follows_scroll: true,
            ..defaults
        };
        let parsed = parse_app_preferences(&render_app_preferences(&preferences)).unwrap();
        assert_eq!(parsed.code_theme, CodeTheme::Follow);
        assert!(parsed.visual_source_lines && parsed.read_outline_follows_scroll);
    }

    #[test]
    fn code_display_preferences_default_when_missing() {
        let missing = parse_app_preferences("theme = \"Paper\"\n").unwrap();
        assert_eq!(missing.code_theme, CodeTheme::Dark);
        assert!(missing.code_long_line_wrap);
        assert!(!missing.visual_code_folding);
        assert_eq!(missing.code_font_size, None);
    }

    #[test]
    fn code_display_preferences_invalid_values_are_safe() {
        let invalid = parse_app_preferences(
            "code_theme = \"solarized\"\ncode_long_line_wrap = \"maybe\"\nvisual_code_folding = \"maybe\"\ncode_font_size = \"big\"\n",
        )
        .unwrap();
        assert_eq!(invalid.code_theme, CodeTheme::Dark);
        assert!(invalid.code_long_line_wrap);
        assert!(!invalid.visual_code_folding);
        assert_eq!(invalid.code_font_size, None);

        let bounded = parse_app_preferences("code_font_size = 999\n").unwrap();
        assert_eq!(
            bounded.code_font_size,
            Some(crate::model::MAX_CODE_FONT_SIZE)
        );
        let floored = parse_app_preferences("code_font_size = 1\n").unwrap();
        assert_eq!(
            floored.code_font_size,
            Some(crate::model::MIN_CODE_FONT_SIZE)
        );
    }

    #[test]
    fn font_family_preferences_round_trip_verbatim() {
        let preferences = AppPreferences {
            editor_font_family: Some("Cascadia Code".to_string()),
            rendered_font_family: Some("Source Serif 4".to_string()),
            code_font_family: Some(".SystemUIFont".to_string()),
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("editor_font_family = \"Cascadia Code\""));
        assert!(rendered.contains("rendered_font_family = \"Source Serif 4\""));
        assert!(rendered.contains("code_font_family = \".SystemUIFont\""));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.editor_font_family.as_deref(), Some("Cascadia Code"));
        assert_eq!(
            parsed.rendered_font_family.as_deref(),
            Some("Source Serif 4")
        );
        assert_eq!(parsed.code_font_family.as_deref(), Some(".SystemUIFont"));
    }

    #[test]
    fn font_family_preferences_absent_empty_and_invalid_are_none() {
        // Absent keys, empty/whitespace strings, and non-string values all
        // mean "follow theme/default" and never block loading.
        assert!(AppPreferences::default().editor_font_family.is_none());
        assert!(AppPreferences::default().rendered_font_family.is_none());
        assert!(AppPreferences::default().code_font_family.is_none());

        let text = "theme = \"Paper\"\neditor_font_family = \"\"\nrendered_font_family = \"   \"\ncode_font_family = 12\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(parsed.editor_font_family.is_none());
        assert!(parsed.rendered_font_family.is_none());
        assert!(parsed.code_font_family.is_none());
    }

    #[test]
    fn font_family_preferences_omit_keys_when_unset() {
        let rendered = render_app_preferences(&AppPreferences::default());
        assert!(!rendered.contains("font_family"));
    }

    #[test]
    fn sync_scroll_round_trips_through_toml() {
        let preferences = AppPreferences {
            sync_scroll: true,
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(
            rendered.contains("sync_scroll = true"),
            "rendered TOML should set sync_scroll = true: {rendered}"
        );
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert!(parsed.sync_scroll, "parsed sync_scroll should be true");
    }

    #[test]
    fn update_check_preferences_default_off_and_none() {
        let defaults = AppPreferences::default();
        assert!(!defaults.check_for_updates_on_startup);
        assert!(defaults.automatically_download_updates);
        assert!(defaults.last_update_check.is_none());
    }

    #[test]
    fn update_check_preferences_round_trip_through_toml() {
        let preferences = AppPreferences {
            check_for_updates_on_startup: true,
            last_update_check: Some("2026-07-27T10:30:00Z".to_string()),
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(
            rendered.contains("check_for_updates_on_startup = true"),
            "rendered TOML should set check_for_updates_on_startup = true: {rendered}"
        );
        assert!(
            rendered.contains("last_update_check = \"2026-07-27T10:30:00Z\""),
            "rendered TOML should set last_update_check: {rendered}"
        );
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert!(parsed.check_for_updates_on_startup);
        assert_eq!(
            parsed.last_update_check.as_deref(),
            Some("2026-07-27T10:30:00Z"),
        );
    }

    #[test]
    fn missing_update_check_preferences_fall_back_to_defaults() {
        // A pre-existing config.toml written before these preferences existed
        // omits both fields; the deserializer must treat them as defaults.
        let text = "theme = \"Paper\"\nlanguage = \"en\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(!parsed.check_for_updates_on_startup);
        assert!(parsed.automatically_download_updates);
        assert!(parsed.last_update_check.is_none());
    }

    #[test]
    fn automatic_update_downloads_round_trip_and_tolerate_invalid_values() {
        for enabled in [false, true] {
            let preferences = AppPreferences {
                automatically_download_updates: enabled,
                ..AppPreferences::default()
            };
            let parsed = parse_app_preferences(&render_app_preferences(&preferences)).unwrap();
            assert_eq!(parsed.automatically_download_updates, enabled);
        }
        for invalid in ["\"false\"", "123", "[]", "{}"] {
            let parsed = parse_app_preferences(&format!(
                "language = \"zh\"\nautomatically_download_updates = {invalid}\n"
            ))
            .unwrap();
            assert!(parsed.automatically_download_updates);
            assert_eq!(parsed.language, "zh");
        }
    }

    #[test]
    fn missing_sync_scroll_falls_back_to_false() {
        // A pre-existing config.toml written before this preference existed
        // omits the field entirely; the deserializer must treat it as false.
        let text = "theme = \"Paper\"\nlanguage = \"en\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(!parsed.sync_scroll);
    }

    #[test]
    fn invalid_sync_scroll_value_falls_back_to_false() {
        // A corrupt/unknown value must not abort loading; it degrades to false.
        let text = "theme = \"Paper\"\nsync_scroll = \"yes\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(!parsed.sync_scroll);
    }

    #[test]
    fn show_hidden_files_defaults_to_false() {
        assert!(!AppPreferences::default().show_hidden_files);
    }

    #[test]
    fn show_hidden_files_round_trips_through_toml() {
        let preferences = AppPreferences {
            show_hidden_files: true,
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(
            rendered.contains("show_hidden_files = true"),
            "rendered TOML should set show_hidden_files = true: {rendered}"
        );
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert!(
            parsed.show_hidden_files,
            "parsed show_hidden_files should be true"
        );
    }

    #[test]
    fn missing_show_hidden_files_falls_back_to_false() {
        // A pre-existing config.toml written before this preference existed
        // omits the field entirely; the deserializer must treat it as false.
        let text = "theme = \"Paper\"\nlanguage = \"en\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(!parsed.show_hidden_files);
    }

    #[test]
    fn invalid_show_hidden_files_value_falls_back_to_false() {
        // A corrupt/unknown value must not abort loading; it degrades to false.
        let text = "theme = \"Paper\"\nshow_hidden_files = \"yes\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(!parsed.show_hidden_files);
    }

    #[test]
    fn show_code_files_defaults_to_false_and_round_trips() {
        assert!(!AppPreferences::default().show_code_files);
        let preferences = AppPreferences {
            show_code_files: true,
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(
            rendered.contains("show_code_files = true"),
            "rendered TOML should set show_code_files = true: {rendered}"
        );
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert!(parsed.show_code_files);

        // Missing or corrupt values degrade safely to false.
        assert!(
            !parse_app_preferences("theme = \"Paper\"\n")
                .unwrap()
                .show_code_files
        );
        assert!(
            !parse_app_preferences("theme = \"Paper\"\nshow_code_files = \"yes\"\n")
                .unwrap()
                .show_code_files
        );
    }

    #[test]
    fn stable_visual_inline_defaults_to_true() {
        assert!(AppPreferences::default().stable_visual_inline);
    }

    #[test]
    fn block_handle_menu_round_trips_and_defaults_safely() {
        assert!(AppPreferences::default().block_handle_menu);
        for enabled in [true, false] {
            let preferences = AppPreferences {
                block_handle_menu: enabled,
                ..AppPreferences::default()
            };
            let rendered = render_app_preferences(&preferences);
            assert_eq!(
                parse_app_preferences(&rendered).unwrap().block_handle_menu,
                enabled
            );
        }
        for value in [
            "",
            "block_handle_menu = \"yes\"",
            "block_handle_menu = 0",
            "block_handle_menu = []",
        ] {
            let parsed = parse_app_preferences(&format!("theme = \"Forest\"\n{value}\n")).unwrap();
            assert!(parsed.block_handle_menu, "{value}");
            assert_eq!(parsed.theme, "Forest");
        }
    }

    #[test]
    fn slash_commands_enabled_round_trips_and_defaults_safely() {
        assert!(AppPreferences::default().slash_commands_enabled);
        for enabled in [true, false] {
            let preferences = AppPreferences {
                slash_commands_enabled: enabled,
                ..AppPreferences::default()
            };
            let rendered = render_app_preferences(&preferences);
            assert_eq!(
                parse_app_preferences(&rendered)
                    .unwrap()
                    .slash_commands_enabled,
                enabled
            );
        }
        for value in [
            "",
            "slash_commands_enabled = \"yes\"",
            "slash_commands_enabled = 0",
            "slash_commands_enabled = []",
            "slash_commands_enabled = {}",
        ] {
            let parsed = parse_app_preferences(&format!("theme = \"Forest\"\n{value}\n")).unwrap();
            assert!(parsed.slash_commands_enabled, "{value}");
            assert_eq!(parsed.theme, "Forest");
        }
    }

    #[test]
    fn show_syntax_markers_round_trips_both_values() {
        for show in [true, false] {
            let preferences = AppPreferences {
                stable_visual_inline: !show,
                ..AppPreferences::default()
            };
            let rendered = render_app_preferences(&preferences);
            assert!(rendered.contains(&format!("show_syntax_markers = {show}")));
            assert!(!rendered.contains("stable_visual_inline"));
            let parsed = parse_app_preferences(&rendered).unwrap();
            assert_eq!(parsed.stable_visual_inline, !show);
        }
    }

    #[test]
    fn only_explicit_show_syntax_markers_opts_into_reveal() {
        for extra in [
            "",
            "stable_visual_inline = false",
            "stable_visual_inline = true",
            "show_syntax_markers = \"yes\"",
            "show_syntax_markers = 1",
        ] {
            let parsed = parse_app_preferences(&format!("theme = \"Paper\"\n{extra}\n")).unwrap();
            assert!(parsed.stable_visual_inline, "{extra}");
        }
        let parsed =
            parse_app_preferences("stable_visual_inline = true\nshow_syntax_markers = true\n")
                .unwrap();
        assert!(!parsed.stable_visual_inline);
    }

    #[test]
    fn selection_toolbar_preference_defaults_off_and_tolerates_invalid_values() {
        assert!(!AppPreferences::default().selection_toolbar_enabled);
        for preference in ["", "selection_toolbar_enabled = \"true\"\n"] {
            let parsed =
                parse_app_preferences(&format!("theme = \"Paper\"\n{preference}")).unwrap();
            assert!(!parsed.selection_toolbar_enabled);
            assert_eq!(parsed.theme, "Paper");
        }
    }

    #[test]
    fn punctuation_adjacent_bold_defaults_on_and_round_trips() {
        assert!(AppPreferences::default().punctuation_adjacent_bold);
        for source in ["", "punctuation_adjacent_bold = \"false\"\n"] {
            assert!(
                parse_app_preferences(source)
                    .unwrap()
                    .punctuation_adjacent_bold
            );
        }
        for enabled in [true, false] {
            let preferences = AppPreferences {
                punctuation_adjacent_bold: enabled,
                ..AppPreferences::default()
            };
            let rendered = render_app_preferences(&preferences);
            assert_eq!(
                parse_app_preferences(&rendered)
                    .unwrap()
                    .punctuation_adjacent_bold,
                enabled
            );
        }
    }

    #[test]
    fn document_open_preferences_default_to_single_instance_and_new_tabs() {
        for preferences in [
            AppPreferences::default(),
            parse_app_preferences("theme = \"Paper\"").unwrap(),
            parse_app_preferences("open_in_current_tab = \"yes\"\nsingle_instance = \"yes\"")
                .unwrap(),
        ] {
            assert!(!preferences.open_in_current_tab);
            assert!(preferences.single_instance);
        }
    }

    #[test]
    fn document_open_preferences_preserve_explicit_values() {
        for enabled in [true, false] {
            let preferences = AppPreferences {
                open_in_current_tab: !enabled,
                single_instance: enabled,
                ..AppPreferences::default()
            };
            let parsed = parse_app_preferences(&render_app_preferences(&preferences)).unwrap();
            assert_eq!(parsed.open_in_current_tab, !enabled);
            assert_eq!(parsed.single_instance, enabled);
        }
        let older = parse_app_preferences("open_in_current_tab = true").unwrap();
        assert!(older.open_in_current_tab);
        assert!(older.single_instance);
    }

    #[test]
    fn markdown_auto_pair_defaults_to_true() {
        assert!(AppPreferences::default().markdown_auto_pair);
    }

    #[test]
    fn markdown_auto_pair_round_trips_through_toml() {
        let preferences = AppPreferences {
            markdown_auto_pair: false,
            ..AppPreferences::default()
        };
        let rendered = render_app_preferences(&preferences);
        assert!(
            rendered.contains("markdown_auto_pair = false"),
            "rendered TOML should set markdown_auto_pair = false: {rendered}"
        );
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert!(
            !parsed.markdown_auto_pair,
            "parsed markdown_auto_pair should be false"
        );
    }

    #[test]
    fn missing_markdown_auto_pair_falls_back_to_true() {
        let text = "theme = \"Paper\"\nlanguage = \"en\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(parsed.markdown_auto_pair);
    }

    #[test]
    fn invalid_markdown_auto_pair_value_falls_back_to_true() {
        let text = "theme = \"Paper\"\nmarkdown_auto_pair = \"yes\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert!(parsed.markdown_auto_pair);
    }

    #[test]
    fn legacy_config_migrates_sync_scroll() {
        let text = "theme = Paper\npreview_adaptive_width = true\nsync_scroll = true\n";
        let parsed = parse_legacy_app_preferences(text).unwrap();
        assert!(parsed.sync_scroll);
        assert!(parsed.preview_adaptive_width);

        // And a legacy file without the field keeps the default.
        let parsed_without = parse_legacy_app_preferences("theme = Paper\n").unwrap();
        assert!(!parsed_without.sync_scroll);
    }

    #[test]
    fn export_backend_defaults_to_builtin_and_parses_from_config() {
        // Pre-existing config.toml without the key keeps the built-in default.
        let parsed = parse_app_preferences("[export]\npdf_engine = \"pdfroff\"\n").unwrap();
        assert_eq!(
            parsed.export.backend,
            crate::model::ExportBackendPreference::BuiltIn
        );

        let parsed = parse_app_preferences("[export]\nbackend = \"pandoc\"\n").unwrap();
        assert_eq!(
            parsed.export.backend,
            crate::model::ExportBackendPreference::Pandoc
        );

        // Unknown tokens fall back to the built-in default.
        let parsed = parse_app_preferences("[export]\nbackend = \"typst\"\n").unwrap();
        assert_eq!(
            parsed.export.backend,
            crate::model::ExportBackendPreference::BuiltIn
        );
    }

    #[test]
    fn export_backend_round_trips_through_config() {
        let mut preferences = AppPreferences::default();
        preferences.export.backend = crate::model::ExportBackendPreference::Pandoc;
        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("backend = \"pandoc\""));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(
            parsed.export.backend,
            crate::model::ExportBackendPreference::Pandoc
        );
    }

    #[test]
    fn export_paths_parse_from_config() {
        let text = "[export]\npdf_engine = \"tectonic\"\npandoc_path = \"/opt/pandoc/bin/pandoc\"\nreference_doc = \"templates/my-reference.docx\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert_eq!(parsed.export.pdf_engine, "tectonic");
        assert_eq!(
            parsed.export.pandoc_path.as_deref(),
            Some("/opt/pandoc/bin/pandoc")
        );
        assert_eq!(
            parsed.export.reference_doc.as_deref(),
            Some("templates/my-reference.docx")
        );
    }

    #[test]
    fn export_paths_default_to_none_when_missing_or_blank() {
        // Pre-existing config.toml without the keys keeps the defaults.
        let parsed = parse_app_preferences("[export]\npdf_engine = \"pdfroff\"\n").unwrap();
        assert_eq!(parsed.export.pdf_engine, "pdfroff");
        assert!(parsed.export.pandoc_path.is_none());
        assert!(parsed.export.reference_doc.is_none());

        // Blank or wrongly-typed values degrade to unset.
        let parsed =
            parse_app_preferences("[export]\npandoc_path = \"   \"\nreference_doc = 12\n").unwrap();
        assert!(parsed.export.pandoc_path.is_none());
        assert!(parsed.export.reference_doc.is_none());
    }

    #[test]
    fn export_paths_round_trip_and_omit_when_unset() {
        let defaults = render_app_preferences(&AppPreferences::default());
        assert!(!defaults.contains("pandoc_path"));
        assert!(!defaults.contains("reference_doc"));

        let mut preferences = AppPreferences::default();
        preferences.export.pandoc_path = Some("C:\\tools\\pandoc.exe".to_string());
        preferences.export.reference_doc = Some("ref.docx".to_string());
        let rendered = render_app_preferences(&preferences);
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(
            parsed.export.pandoc_path.as_deref(),
            Some("C:\\tools\\pandoc.exe")
        );
        assert_eq!(parsed.export.reference_doc.as_deref(), Some("ref.docx"));
    }

    #[test]
    fn docx_export_options_default_to_current_behavior() {
        let defaults = AppPreferences::default().export.docx;
        assert_eq!(defaults.page_size, DocxPageSize::A4);
        assert!(!defaults.toc);
        assert_eq!(defaults.image_policy, DocxImagePolicy::Embed);

        // A pre-existing config.toml without [export.docx] keeps the defaults.
        let parsed = parse_app_preferences("[export]\npdf_engine = \"pdfroff\"\n").unwrap();
        assert_eq!(parsed.export.docx, DocxExportOptions::default());
    }

    #[test]
    fn docx_export_options_parse_from_config() {
        let text =
            "[export.docx]\npage_size = \"letter\"\ntoc = true\nimage_policy = \"text-fallback\"\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert_eq!(parsed.export.docx.page_size, DocxPageSize::Letter);
        assert!(parsed.export.docx.toc);
        assert_eq!(
            parsed.export.docx.image_policy,
            DocxImagePolicy::TextFallback
        );
    }

    #[test]
    fn docx_export_options_tolerate_unknown_values() {
        let text = "[export.docx]\npage_size = \"tabloid\"\ntoc = \"yes\"\nimage_policy = 12\n";
        // Non-string image_policy would fail deserialization, so use a string
        // with an unknown token instead.
        let text = text.replace("image_policy = 12", "image_policy = \"mystery\"");
        let parsed = parse_app_preferences(&text).unwrap();
        assert_eq!(parsed.export.docx.page_size, DocxPageSize::A4);
        assert!(!parsed.export.docx.toc);
        assert_eq!(parsed.export.docx.image_policy, DocxImagePolicy::Embed);
    }

    #[test]
    fn docx_export_options_round_trip() {
        let mut preferences = AppPreferences::default();
        preferences.export.docx = DocxExportOptions {
            page_size: DocxPageSize::Legal,
            toc: true,
            image_policy: DocxImagePolicy::TextFallback,
            ..Default::default()
        };
        preferences
            .export
            .docx
            .apply_preset(crate::WordPreset::Report);
        preferences.export.docx.layout.cover_template = Some("artwork.docx".into());
        preferences.export.docx.layout.cell_x_pt = 8;
        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("[export.docx]"));
        assert!(rendered.contains("page_size = \"legal\""));
        assert!(rendered.contains("toc = true"));
        assert!(rendered.contains("image_policy = \"text-fallback\""));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.export.docx, preferences.export.docx);
    }

    #[test]
    fn pdf_export_options_default_to_current_behavior() {
        let defaults = AppPreferences::default().export.pdf;
        assert_eq!(defaults.page_size, PdfPageSize::A4);
        assert_eq!(defaults.margin_mm, crate::model::DEFAULT_PDF_MARGIN_MM);
        assert!(!defaults.toc);
        assert!(defaults.page_numbers);

        // A pre-existing config.toml without [export.pdf] keeps the defaults.
        let parsed = parse_app_preferences("[export]\npdf_engine = \"pdfroff\"\n").unwrap();
        assert_eq!(parsed.export.pdf, PdfExportOptions::default());
        assert!(parsed.export.pdf_mainfont.is_none());
        assert!(parsed.export.pdf_cjk_font.is_none());
    }

    #[test]
    fn pdf_export_options_parse_from_config() {
        let text = "[export.pdf]\npage_size = \"letter\"\nmargin_mm = 20\ntoc = true\npage_numbers = false\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert_eq!(parsed.export.pdf.page_size, PdfPageSize::Letter);
        assert_eq!(parsed.export.pdf.margin_mm, 20);
        assert!(parsed.export.pdf.toc);
        assert!(!parsed.export.pdf.page_numbers);

        let fonts =
            "[export]\npdf_mainfont = \"Source Serif 4\"\npdf_cjk_font = \"Source Han Sans SC\"\n";
        let parsed = parse_app_preferences(fonts).unwrap();
        assert_eq!(
            parsed.export.pdf_mainfont.as_deref(),
            Some("Source Serif 4")
        );
        assert_eq!(
            parsed.export.pdf_cjk_font.as_deref(),
            Some("Source Han Sans SC")
        );
    }

    #[test]
    fn pdf_export_options_tolerate_unknown_values() {
        let text = "[export.pdf]\npage_size = \"tabloid\"\nmargin_mm = \"wide\"\ntoc = \"yes\"\npage_numbers = 12\n";
        let parsed = parse_app_preferences(text).unwrap();
        assert_eq!(parsed.export.pdf.page_size, PdfPageSize::A4);
        assert_eq!(
            parsed.export.pdf.margin_mm,
            crate::model::DEFAULT_PDF_MARGIN_MM
        );
        assert!(!parsed.export.pdf.toc);
        assert!(parsed.export.pdf.page_numbers);

        // Negative margins degrade to the default.
        let parsed = parse_app_preferences("[export.pdf]\nmargin_mm = -5\n").unwrap();
        assert_eq!(
            parsed.export.pdf.margin_mm,
            crate::model::DEFAULT_PDF_MARGIN_MM
        );
    }

    #[test]
    fn pdf_export_options_round_trip() {
        let mut preferences = AppPreferences::default();
        preferences.export.pdf = PdfExportOptions {
            page_size: PdfPageSize::Legal,
            margin_mm: 18,
            toc: true,
            page_numbers: false,
        };
        let rendered = render_app_preferences(&preferences);
        assert!(rendered.contains("[export.pdf]"));
        assert!(rendered.contains("page_size = \"legal\""));
        assert!(rendered.contains("margin_mm = 18"));
        assert!(rendered.contains("toc = true"));
        assert!(rendered.contains("page_numbers = false"));
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.export.pdf, preferences.export.pdf);
    }

    #[test]
    fn image_preferences_default_to_compatible_local_behavior() {
        let parsed = parse_app_preferences("theme = \"Forest\"\n").unwrap();
        assert_eq!(parsed.images, ImagePreferences::default());
        assert_eq!(parsed.theme, "Forest");
    }

    #[test]
    fn image_preferences_round_trip_provider_configuration() {
        let mut preferences = AppPreferences::default();
        preferences.images.local_policy = LocalImagePolicy::Upload;
        preferences.images.clipboard_policy = ClipboardImagePolicy::Upload;
        preferences.images.remote_policy = RemoteImagePolicy::Download;
        preferences.images.directory = "assets/{document}".into();
        preferences.images.uploader = ImageUploaderKind::Command;
        preferences.images.timeout_secs = 91;
        preferences.images.command.executable = Some("pwsh.exe".into());
        preferences.images.command.args =
            vec!["-File".into(), "upload.ps1".into(), "{file}".into()];

        let rendered = render_app_preferences(&preferences);
        let parsed = parse_app_preferences(&rendered).unwrap();
        assert_eq!(parsed.images, preferences.images);
        assert!(!rendered.contains("access_key"));
    }

    #[test]
    fn malformed_image_fields_are_isolated_and_timeout_is_clamped() {
        let parsed = parse_app_preferences(
            "theme = \"Ink\"\n[images]\nlocal_policy = 42\ntimeout_secs = 9999\ndirectory = false\n[images.command]\nargs = [\"{file}\", 9]\n",
        )
        .unwrap();
        assert_eq!(parsed.theme, "Ink");
        assert_eq!(parsed.images.local_policy, LocalImagePolicy::Copy);
        assert_eq!(
            parsed.images.directory,
            crate::model::DEFAULT_IMAGE_RESOURCE_DIRECTORY
        );
        assert_eq!(
            parsed.images.timeout_secs,
            crate::model::MAX_IMAGE_TRANSFER_TIMEOUT_SECS
        );
        assert_eq!(parsed.images.command.args, vec!["{file}"]);
    }
}
