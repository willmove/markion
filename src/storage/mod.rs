//! Persistence and file-system layer.
//!
//! Submodules:
//! - [`file_tree`]: workspace scanning and entry CRUD
//! - [`preferences`]: app preference file (TOML `config.toml`)
//! - [`session`]: session / recent-files file (TOML `session.toml`)
//! - [`logging`]: diagnostic file logging
//! - [`theme_file`]: user `.toml` custom theme files (with `.theme` migration)
//! - [`recovery`]: crash-recovery copies
//! - [`atomic`]: same-directory durable atomic file replacement

pub mod atomic;
pub mod file_tree;
pub mod image_recovery;
pub mod logging;
pub mod preferences;
pub mod recovery;
pub mod resources;
pub mod session;
pub mod theme_file;

pub use atomic::atomic_write;

pub use file_tree::{
    CODE_EXTENSIONS, DATA_EXTENSIONS, DATA_FILENAMES, DIAGRAM_EXTENSIONS, DocumentKind, FileTree,
    FileTreeEntry, FileTreeEntryKind, FileTreeFileKind, MARKDOWN_EXTENSIONS, TEXT_EXTENSIONS,
    document_kind_for_path, file_tree_watch_path_is_relevant, is_code_path, is_data_path,
    is_diagram_path, is_markdown_path, is_openable_text_path, is_text_path,
    workspace_relative_path,
};
pub use image_recovery::{
    ImageRecoveryEntry, default_image_recovery_dir, discard_image_recovery_record,
    list_image_recovery_records, save_image_recovery_record,
};
pub use logging::init_logging;
pub use preferences::{
    load_app_preferences, parse_app_preferences, parse_legacy_app_preferences,
    render_app_preferences, save_app_preferences,
};
pub use recovery::{
    RecoveryInventoryEntry, RecoverySourceState, delete_recovery_file, inspect_recovery_files,
    list_recovery_files, load_recovery_file,
};
pub use resources::{
    IMAGE_EXTENSIONS, ImportedImage, OrganizeCandidate, PublishedDocxImport, ResourceDirectory,
    StagedImagePublication, document_asset_dir, document_scope_root, encode_local_reference_url,
    image_extension_supported, import_image_bytes, import_image_bytes_to, import_image_file,
    import_image_file_to, organize_candidates, publish_docx_import, publish_staged_image,
    resolve_local_reference, resolve_resource_directory, stage_image_bytes, stage_image_file,
};
pub use session::{
    load_session_state, parse_session_state, render_session_state, save_session_state,
};
pub use theme_file::{
    list_theme_definitions, load_theme_definition, parse_theme_definition, render_theme_definition,
    save_theme_definition,
};
