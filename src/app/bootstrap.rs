use std::{
    ops::ControlFlow,
    panic::{self, AssertUnwindSafe},
    sync::atomic::{AtomicBool, Ordering},
};

use super::external_open::{self, OpenRequest, Registration, Route};
use super::layout::startup_window_bounds;
use super::renderer_fallback::{self, FallbackUnavailable};
use super::startup_alert::{self, StartupFailureKind};
use super::window_controls;
use super::*;

pub(super) fn install_window_close_guard(
    window: &mut Window,
    app_entity: Entity<MarkionApp>,
    cx: &mut App,
) {
    window.on_window_should_close(cx, move |window, cx| {
        let (allow_close, is_dirty, confirming_close) = {
            let app = app_entity.read(cx);
            (
                app.allow_close,
                app.tabs.iter().any(EditorTab::is_dirty) || app.git_ui.running.is_some(),
                app.confirming_close,
            )
        };

        if allow_close || !is_dirty {
            let _ = app_entity.update(cx, |app, _| {
                app.capture_window_layout(window);
                app.remember_reading();
                app.flush_layout();
            });
            return true;
        }

        if confirming_close {
            return false;
        }

        app_entity.update(cx, |app, cx| {
            app.begin_unsaved_exit(window, cx, UnsavedExitKind::WindowClose);
        });

        false
    });
}

pub(super) fn install_menus(language: Language, heading_menu_max_level: u8, cx: &mut App) {
    cx.set_menus(application_menus(language, heading_menu_max_level));
}

pub(super) fn application_menus(language: Language, heading_menu_max_level: u8) -> Vec<Menu> {
    vec![
        Menu::new(t(language, Msg::MenuFile)).items(vec![
            MenuItem::action(t(language, Msg::ItemNew), NewDocument),
            MenuItem::action(t(language, Msg::ItemOpen), OpenDocument),
            MenuItem::action(t(language, Msg::ItemOpenFolder), OpenFolder),
            MenuItem::action(t(language, Msg::ItemImportDocx), ImportDocx),
            MenuItem::action(t(language, Msg::ItemCancelDocxImport), CancelDocxImport),
            MenuItem::action(t(language, Msg::ItemImportDocument), ImportDocument),
            MenuItem::action(t(language, Msg::ItemSave), SaveDocument),
            MenuItem::action(t(language, Msg::ItemSaveAs), SaveDocumentAs),
            #[cfg(target_os = "macos")]
            MenuItem::action(t(language, Msg::ItemSaveToPath), SaveDocumentToPath),
            MenuItem::separator(),
            MenuItem::submenu(
                Menu::new(git_t(language, GitMsg::BackupAndSync)).items(vec![
                    MenuItem::action(git_t(language, GitMsg::ViewStatus), ShowGitSync),
                    MenuItem::action(
                        git_t(language, GitMsg::VersionHistory),
                        ShowFileVersionHistory,
                    ),
                    MenuItem::action(t(language, Msg::ItemGitSyncNow), SyncNow),
                    MenuItem::action(t(language, Msg::ItemGitResolveConflict), ResolveGitConflict),
                    MenuItem::action(t(language, Msg::ItemGitSyncSetup), SetupGitSync),
                ]),
            ),
            MenuItem::submenu(
                Menu::new(git_t(language, GitMsg::AdvancedGitTools)).items(vec![
                    MenuItem::action(git_t(language, GitMsg::Commit), CommitLocally),
                    MenuItem::action(git_t(language, GitMsg::Fetch), CheckRemote),
                    MenuItem::action(git_t(language, GitMsg::Pull), PullUpdates),
                    MenuItem::action(git_t(language, GitMsg::Push), PushCommits),
                ]),
            ),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemNewTab), NewTab),
            MenuItem::action(t(language, Msg::ItemOpenInNewTab), OpenInNewTab),
            MenuItem::action(t(language, Msg::ItemCloseTab), CloseTab),
            MenuItem::action(t(language, Msg::ItemNextTab), NextTab),
            MenuItem::action(t(language, Msg::ItemPrevTab), PrevTab),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemPreferences), ShowPreferences),
            MenuItem::action(t(language, Msg::ItemResetPreferences), ResetPreferences),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemExit), Quit),
        ]),
        // Standard selectors let AppKit send editing commands to the focused
        // native file-panel field before falling back to the GPUI editor.
        Menu::new(t(language, Msg::MenuEdit)).items(vec![
            MenuItem::os_action(t(language, Msg::ItemUndo), Undo, gpui::OsAction::Undo),
            MenuItem::os_action(t(language, Msg::ItemRedo), Redo, gpui::OsAction::Redo),
            MenuItem::separator(),
            // Let native field editors (including Go to Folder in a file sheet)
            // handle clipboard commands before AppKit falls back to GPUI.
            MenuItem::os_action(t(language, Msg::ItemCopy), Copy, gpui::OsAction::Copy),
            MenuItem::os_action(t(language, Msg::ItemCut), Cut, gpui::OsAction::Cut),
            MenuItem::os_action(t(language, Msg::ItemPaste), Paste, gpui::OsAction::Paste),
            MenuItem::os_action(
                t(language, Msg::ItemPastePlain),
                PastePlainText,
                gpui::OsAction::Paste,
            ),
            MenuItem::separator(),
            MenuItem::os_action(
                t(language, Msg::ItemSelectAll),
                SelectAll,
                gpui::OsAction::SelectAll,
            ),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemFind), ShowFind),
            MenuItem::action(t(language, Msg::ItemReplace), ShowReplace),
            MenuItem::action(t(language, Msg::ItemFindNext), FindNext),
            MenuItem::action(t(language, Msg::ItemFindPrevious), FindPrevious),
        ]),
        Menu::new(t(language, Msg::MenuView)).items(vec![
            MenuItem::action(t(language, Msg::QuickOpen), QuickOpen),
            MenuItem::action(t(language, Msg::ItemToggleView), ToggleViewMode),
            MenuItem::action(
                t(language, Msg::ItemSourceSplitPreview),
                ToggleSourceSplitMode,
            ),
            MenuItem::action(t(language, Msg::ItemVisualEditMode), SetVisualEditMode),
            MenuItem::action(t(language, Msg::ItemReadMode), SetReadMode),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemToggleSidebar), ToggleSidebar),
            MenuItem::action(
                markion::ai_i18n::ai_t(language, markion::ai_i18n::AiMsg::Tab),
                ToggleAiPanel,
            ),
            MenuItem::action(t(language, Msg::ItemFiles), ToggleFileTree),
            MenuItem::action(t(language, Msg::ItemOutline), ToggleOutline),
            MenuItem::action(t(language, Msg::Immersive), ToggleImmersion),
            MenuItem::action(t(language, Msg::ItemFocusMode), ToggleFocusMode),
            MenuItem::action(t(language, Msg::ItemTypewriterMode), ToggleTypewriterMode),
            MenuItem::action(t(language, Msg::ItemCodeLineNumbers), ToggleCodeLineNumbers),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemCycleTheme), CycleTheme),
        ]),
        Menu::new(t(language, Msg::MenuParagraph)).items(
            vec![MenuItem::action(t(language, Msg::ItemParagraph), Paragraph)]
                .into_iter()
                .chain(heading_native_menu_items(language, heading_menu_max_level))
                .chain([
                    MenuItem::separator(),
                    MenuItem::action(t(language, Msg::ItemBullets), UnorderedList),
                    MenuItem::action(t(language, Msg::ItemNumbers), OrderedList),
                    MenuItem::action(t(language, Msg::ItemTask), TaskList),
                    MenuItem::action(t(language, Msg::ItemQuote), BlockQuote),
                    MenuItem::action(t(language, Msg::ItemCodeFence), CodeFence),
                    MenuItem::action(
                        markion::code_format_t(language, markion::CodeFormatMsg::FormatCodeBlock),
                        FormatCodeBlock,
                    ),
                    MenuItem::separator(),
                    MenuItem::action(t(language, Msg::ItemFormatTable), FormatTable),
                    MenuItem::action(t(language, Msg::ItemAddTableRow), TableAddRow),
                    MenuItem::action(t(language, Msg::ItemDeleteTableRow), TableDeleteRow),
                    MenuItem::action(t(language, Msg::ItemMoveRowUp), TableMoveRowUp),
                    MenuItem::action(t(language, Msg::ItemMoveRowDown), TableMoveRowDown),
                    MenuItem::action(t(language, Msg::ItemAddTableColumn), TableAddColumn),
                    MenuItem::action(t(language, Msg::ItemDeleteTableColumn), TableDeleteColumn),
                ]),
        ),
        Menu::new(t(language, Msg::MenuFormat)).items(vec![
            MenuItem::action(t(language, Msg::ItemBold), Bold),
            MenuItem::action(t(language, Msg::ItemItalic), Italic),
            MenuItem::action(t(language, Msg::ItemUnderline), Underline),
            MenuItem::action(t(language, Msg::ItemStrikethrough), Strikethrough),
            MenuItem::action(t(language, Msg::ItemInlineCode), InlineCode),
            MenuItem::action(t(language, Msg::ItemInlineMath), InlineMath),
            MenuItem::action(t(language, Msg::ItemSuperscript), Superscript),
            MenuItem::action(t(language, Msg::ItemSubscript), Subscript),
            MenuItem::action(t(language, Msg::ItemLink), InsertLink),
            MenuItem::submenu(Menu::new(image_t(language, ImageMsg::Tab)).items(vec![
                MenuItem::action(t(language, Msg::ItemImage), InsertImage),
                MenuItem::action(image_t(language, ImageMsg::InsertFile), InsertImageFile),
                MenuItem::action(image_t(language, ImageMsg::InsertUrl), InsertImageUrl),
                MenuItem::separator(),
                MenuItem::action(
                    image_t(language, ImageMsg::UploadSelected),
                    UploadSelectedImage,
                ),
                MenuItem::action(
                    image_t(language, ImageMsg::SaveSelected),
                    SaveSelectedImageLocally,
                ),
                MenuItem::separator(),
                MenuItem::action(
                    image_t(language, ImageMsg::UploadDocument),
                    UploadDocumentImages,
                ),
                MenuItem::action(
                    image_t(language, ImageMsg::SaveDocument),
                    SaveDocumentImagesLocally,
                ),
            ])),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemClearFormatting), ClearFormatting),
        ]),
        Menu::new(t(language, Msg::MenuExport)).items(vec![
            MenuItem::action(t(language, Msg::ItemExportMarkdown), ExportMarkdown),
            MenuItem::action(t(language, Msg::ItemExportHtml), ExportHtml),
            MenuItem::action(t(language, Msg::ItemExportPlainHtml), ExportPlainHtml),
            MenuItem::action(t(language, Msg::ItemExportPdf), ExportPdf),
            MenuItem::action(t(language, Msg::ItemExportLatex), ExportLatex),
            MenuItem::action(t(language, Msg::ItemExportDocx), ExportDocx),
            MenuItem::action(t(language, Msg::ItemExportPng), ExportPng),
            MenuItem::action(t(language, Msg::ItemExportJpeg), ExportJpeg),
            MenuItem::separator(),
            MenuItem::action(
                t(language, Msg::ItemOrganizeLocalImages),
                OrganizeLocalImages,
            ),
            MenuItem::action(t(language, Msg::ItemPublishWechat), PublishWechat),
        ]),
        Menu::new(t(language, Msg::MenuHelp)).items(vec![
            MenuItem::action(t(language, Msg::ItemCheckForUpdates), CheckForUpdates),
            MenuItem::separator(),
            MenuItem::action(
                t(language, Msg::ItemMarkdownReference),
                ShowMarkdownReference,
            ),
            MenuItem::action(
                t(language, Msg::ItemExamplesTemplates),
                ShowExamplesTemplates,
            ),
            MenuItem::action(t(language, Msg::ItemReportIssue), ReportIssue),
            MenuItem::action(t(language, Msg::ItemOnlineDocs), OpenOnlineDocs),
            MenuItem::separator(),
            MenuItem::action(t(language, Msg::ItemAboutMarkion), AboutMarkion),
        ]),
    ]
}

/// Build one registry/override keybinding through the platform keyboard
/// mapper. `KeyBinding::new` uses a dummy mapper, which leaves symbol
/// shortcuts written in the conventional form (`ctrl-shift-]`) unmatchable:
/// GPUI folds Shift into the shifted character on every platform, so
/// Ctrl+Shift+] actually arrives as `ctrl-}`. The mapper normalizes the
/// binding to that dispatched form while keeping letters, digits, and named
/// keys untouched.
fn registry_binding<A: gpui::Action>(cx: &App, keystroke: &str, action: A) -> KeyBinding {
    KeyBinding::load(keystroke, Box::new(action), None, false, None, cx)
        .expect("registered shortcut must parse")
}

/// Bind the complete application keymap: fixed core-editing keys, fixed
/// file-tree keys, and every registry action at its effective binding
/// (override when present and valid, else default). Callers that rebind at
/// runtime must `clear_key_bindings()` first; this function is the single
/// binding code path so a rebind restores the full set.
pub(super) fn bind_app_keys(cx: &mut App, overrides: &BTreeMap<String, String>) {
    let eff = |shortcut: &MenuShortcut| {
        shortcut
            .effective_binding(overrides)
            .expect("factory-bound shortcut must resolve to a keystroke")
    };
    let bindings = vec![
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("delete", Delete, None),
        KeyBinding::new("left", Left, None),
        KeyBinding::new("right", Right, None),
        KeyBinding::new("up", Up, None),
        KeyBinding::new("down", Down, None),
        KeyBinding::new("shift-left", SelectLeft, None),
        KeyBinding::new("shift-right", SelectRight, None),
        KeyBinding::new("shift-up", SelectUp, None),
        KeyBinding::new("shift-down", SelectDown, None),
        registry_binding(cx, "secondary-shift-up", MoveBlocksUp),
        registry_binding(cx, "secondary-shift-down", MoveBlocksDown),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-left"
            } else {
                "ctrl-left"
            },
            WordLeft,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-right"
            } else {
                "ctrl-right"
            },
            WordRight,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-shift-left"
            } else {
                "ctrl-shift-left"
            },
            SelectWordLeft,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-shift-right"
            } else {
                "ctrl-shift-right"
            },
            SelectWordRight,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-backspace"
            } else {
                "ctrl-backspace"
            },
            DeleteWordLeft,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "alt-delete"
            } else {
                "ctrl-delete"
            },
            DeleteWordRight,
            None,
        ),
        KeyBinding::new("shift-home", SelectHome, None),
        KeyBinding::new("shift-end", SelectEnd, None),
        KeyBinding::new("pageup", PageUp, None),
        KeyBinding::new("pagedown", PageDown, None),
        KeyBinding::new("shift-pageup", SelectPageUp, None),
        KeyBinding::new("shift-pagedown", SelectPageDown, None),
        // `secondary-` maps to `cmd` on macOS and `ctrl` on Windows/Linux,
        // so shortcuts match each platform's convention.
        registry_binding(cx, eff(&menu_shortcuts::SELECT_ALL), SelectAll),
        registry_binding(cx, eff(&menu_shortcuts::PASTE), Paste),
        registry_binding(cx, eff(&menu_shortcuts::COPY), Copy),
        registry_binding(cx, eff(&menu_shortcuts::CUT), Cut),
        registry_binding(cx, eff(&menu_shortcuts::UNDO), Undo),
        registry_binding(cx, eff(&menu_shortcuts::REDO), Redo),
        registry_binding(cx, "secondary-shift-z", Redo),
        registry_binding(cx, eff(&menu_shortcuts::BOLD), Bold),
        registry_binding(cx, eff(&menu_shortcuts::ITALIC), Italic),
        registry_binding(cx, eff(&menu_shortcuts::INLINE_CODE), InlineCode),
        registry_binding(cx, eff(&menu_shortcuts::INSERT_LINK), InsertLink),
        registry_binding(cx, eff(&menu_shortcuts::INSERT_IMAGE), InsertImage),
        registry_binding(cx, eff(&menu_shortcuts::PARAGRAPH), Paragraph),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_1), Heading1),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_2), Heading2),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_3), Heading3),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_4), Heading4),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_5), Heading5),
        registry_binding(cx, eff(&menu_shortcuts::HEADING_6), Heading6),
        registry_binding(cx, eff(&menu_shortcuts::UNORDERED_LIST), UnorderedList),
        registry_binding(cx, eff(&menu_shortcuts::ORDERED_LIST), OrderedList),
        registry_binding(cx, eff(&menu_shortcuts::TASK_LIST), TaskList),
        registry_binding(cx, eff(&menu_shortcuts::BLOCK_QUOTE), BlockQuote),
        registry_binding(cx, eff(&menu_shortcuts::CODE_FENCE), CodeFence),
        registry_binding(cx, eff(&menu_shortcuts::FORMAT_CODE_BLOCK), FormatCodeBlock),
        KeyBinding::new("home", Home, None),
        KeyBinding::new("end", End, None),
        KeyBinding::new("enter", InsertNewline, None),
        KeyBinding::new("shift-enter", SearchPreviousOrNewline, None),
        KeyBinding::new("shift-f10", ShowVisualBlockContextMenu, None),
        KeyBinding::new("tab", Indent, None),
        KeyBinding::new("shift-tab", Outdent, None),
        registry_binding(cx, eff(&menu_shortcuts::NEW_DOCUMENT), NewDocument),
        registry_binding(cx, eff(&menu_shortcuts::OPEN_DOCUMENT), OpenDocument),
        registry_binding(cx, eff(&menu_shortcuts::OPEN_FOLDER), OpenFolder),
        registry_binding(cx, eff(&menu_shortcuts::SAVE_DOCUMENT), SaveDocument),
        registry_binding(cx, eff(&menu_shortcuts::SAVE_DOCUMENT_AS), SaveDocumentAs),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_HTML), ExportHtml),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_PLAIN_HTML), ExportPlainHtml),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_PDF), ExportPdf),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_LATEX), ExportLatex),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_DOCX), ExportDocx),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_PNG), ExportPng),
        registry_binding(cx, eff(&menu_shortcuts::EXPORT_JPEG), ExportJpeg),
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_VIEW_MODE), ToggleViewMode),
        registry_binding(
            cx,
            eff(&menu_shortcuts::SOURCE_SPLIT_MODE),
            ToggleSourceSplitMode,
        ),
        registry_binding(
            cx,
            eff(&menu_shortcuts::SET_VISUAL_EDIT_MODE),
            SetVisualEditMode,
        ),
        registry_binding(cx, eff(&menu_shortcuts::SET_READ_MODE), SetReadMode),
        // NB: no `secondary-b` for the sidebar — that collides with Bold.
        // Use Ctrl/Cmd+Shift+B instead.
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_SIDEBAR), ToggleSidebar),
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_AI_PANEL), ToggleAiPanel),
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_FILE_TREE), ToggleFileTree),
        registry_binding(
            cx,
            eff(&menu_shortcuts::FOCUS_FILE_TREE_SEARCH),
            FocusFileTreeSearch,
        ),
        KeyBinding::new("escape", ClearFileTreeSearch, None),
        KeyBinding::new("f5", RefreshFileTree, None),
        registry_binding(cx, "secondary-alt-n", CreateTreeFile),
        registry_binding(cx, "secondary-alt-shift-n", CreateTreeFolder),
        KeyBinding::new("f2", RenameTreeEntry, None),
        registry_binding(cx, "secondary-shift-delete", DeleteTreeEntry),
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_OUTLINE), ToggleOutline),
        registry_binding(cx, eff(&menu_shortcuts::CYCLE_THEME), CycleTheme),
        registry_binding(cx, eff(&menu_shortcuts::TOGGLE_FOCUS_MODE), ToggleFocusMode),
        registry_binding(
            cx,
            eff(&menu_shortcuts::TOGGLE_TYPEWRITER_MODE),
            ToggleTypewriterMode,
        ),
        registry_binding(
            cx,
            eff(&menu_shortcuts::TOGGLE_CODE_LINE_NUMBERS),
            ToggleCodeLineNumbers,
        ),
        registry_binding(cx, eff(&menu_shortcuts::FORMAT_TABLE), FormatTable),
        registry_binding(cx, eff(&menu_shortcuts::TABLE_ADD_ROW), TableAddRow),
        registry_binding(cx, eff(&menu_shortcuts::TABLE_DELETE_ROW), TableDeleteRow),
        registry_binding(cx, eff(&menu_shortcuts::TABLE_MOVE_ROW_UP), TableMoveRowUp),
        registry_binding(
            cx,
            eff(&menu_shortcuts::TABLE_MOVE_ROW_DOWN),
            TableMoveRowDown,
        ),
        registry_binding(cx, eff(&menu_shortcuts::TABLE_ADD_COLUMN), TableAddColumn),
        registry_binding(
            cx,
            eff(&menu_shortcuts::TABLE_DELETE_COLUMN),
            TableDeleteColumn,
        ),
        registry_binding(cx, eff(&menu_shortcuts::SHOW_FIND), ShowFind),
        registry_binding(cx, eff(&menu_shortcuts::SHOW_REPLACE), ShowReplace),
        registry_binding(cx, eff(&menu_shortcuts::FIND_NEXT), FindNext),
        registry_binding(cx, eff(&menu_shortcuts::FIND_PREVIOUS), FindPrevious),
        registry_binding(cx, eff(&menu_shortcuts::SHOW_PREFERENCES), ShowPreferences),
        registry_binding(
            cx,
            eff(&menu_shortcuts::SHOW_MARKDOWN_REFERENCE),
            ShowMarkdownReference,
        ),
        registry_binding(cx, eff(&menu_shortcuts::QUIT), Quit),
        registry_binding(cx, eff(&menu_shortcuts::NEXT_TAB), NextTab),
        registry_binding(cx, eff(&menu_shortcuts::PREV_TAB), PrevTab),
        registry_binding(cx, eff(&menu_shortcuts::NEW_TAB), NewTab),
        registry_binding(cx, eff(&menu_shortcuts::OPEN_IN_NEW_TAB), OpenInNewTab),
        registry_binding(cx, eff(&menu_shortcuts::CLOSE_TAB), CloseTab),
        // Developer diagnostic — not listed in menus or the shortcut reference.
        KeyBinding::new("ctrl-shift-alt-m", ReportMemory, None),
    ];
    cx.bind_keys(bindings);
    if let Some(binding) = menu_shortcuts::QUICK_OPEN.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, QuickOpen)]);
    }
    if let Some(binding) = menu_shortcuts::PASTE_PLAIN.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, PastePlainText)]);
    }
    // Factory-unbound: install only when the user has assigned an override.
    if let Some(binding) = menu_shortcuts::SHOW_GIT_SYNC.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, ShowGitSync)]);
    }
    if let Some(binding) = menu_shortcuts::SYNC_NOW.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, SyncNow)]);
    }
    if let Some(binding) = menu_shortcuts::COMMIT_LOCALLY.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, CommitLocally)]);
    }
    if let Some(binding) = menu_shortcuts::CHECK_REMOTE.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, CheckRemote)]);
    }
    if let Some(binding) = menu_shortcuts::PULL_UPDATES.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, PullUpdates)]);
    }
    if let Some(binding) = menu_shortcuts::PUSH_COMMITS.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, PushCommits)]);
    }
    if let Some(binding) = menu_shortcuts::RESOLVE_GIT_CONFLICT.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, ResolveGitConflict)]);
    }
    if let Some(binding) = menu_shortcuts::SHOW_SHORTCUTS.effective_binding(overrides) {
        cx.bind_keys([registry_binding(cx, binding, ShowShortcuts)]);
    }
    // Install input bindings after editor defaults and customized bindings.
    ai_input::bind(cx);
    quick_open::bind(cx);
}

pub(super) fn run() {
    #[cfg(target_os = "linux")]
    match linux_renderer::start() {
        Ok(Some(code)) => std::process::exit(code),
        Ok(None) => {}
        Err(error) => eprintln!("Markion: Linux launch supervision unavailable ({error})"),
    }
    run_with_startup_intent(StartupOpenIntent::from_env_args());
}

pub(super) fn run_with_startup_intent(startup_intent: StartupOpenIntent) {
    let activation_token = take_launch_activation_token();
    // Diagnostic file logging (daily rotation in the Markion log dir). Failures
    // are non-fatal: the editor starts without file logging.
    let log_dir = markion::init_logging();
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        log_dir = ?log_dir,
        "Markion starting"
    );

    let preferences = load_app_preferences(default_preferences_path()).unwrap_or_default();
    let (incoming_tx, incoming_rx) = tokio::sync::mpsc::unbounded_channel();
    let register_after_native_launch =
        cfg!(target_os = "macos") && startup_intent == StartupOpenIntent::None;
    let registration = if register_after_native_launch {
        None
    } else {
        match register_external_open(
            &startup_intent,
            &preferences,
            &activation_token,
            &incoming_tx,
        ) {
            ControlFlow::Continue(registration) => registration,
            ControlFlow::Break(()) => return,
        }
    };

    renderer_fallback::prepare_startup();

    // Load the syntect grammar registry off the main thread so the first
    // highlighted code block never blocks the typing path (~100ms of grammar
    // parsing happens here instead of on first use).
    std::thread::spawn(markion::warm_highlighter);

    // A platform may panic before its event loop is running. Once it starts,
    // the asynchronous window task reports native window creation failures.
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        #[cfg(target_os = "linux")]
        renderer_fallback::record_pacman_renderer_phase("initializing");
        if std::env::var_os(startup_alert::SIMULATE_RENDERER_FAILURE_ENV).is_some() {
            panic!("{}", startup_alert::SIMULATED_RENDERER_FAILURE);
        }
        run_application(
            startup_intent,
            preferences,
            activation_token,
            (incoming_tx, incoming_rx),
            register_after_native_launch,
            registration,
            log_dir.clone(),
        );
    }));
    if let Err(payload) = outcome {
        #[cfg(target_os = "linux")]
        let awaiting_frame = linux_renderer::starting();
        #[cfg(not(target_os = "linux"))]
        let awaiting_frame = false;
        if STARTUP_COMPLETE.load(Ordering::Acquire) && !awaiting_frame {
            panic::resume_unwind(payload);
        }
        report_startup_failure(&startup_alert::panic_message(&*payload), log_dir.as_deref());
    }
}

static STARTUP_COMPLETE: AtomicBool = AtomicBool::new(false);

fn report_startup_failure(detail: &str, log_dir: Option<&std::path::Path>) -> ! {
    let kind = startup_alert::classify_failure(detail);
    tracing::error!(?kind, error = %detail, "Markion failed to start");
    #[cfg(target_os = "linux")]
    if linux_renderer::startup_error(kind, detail) {
        show_startup_failure(kind, false, detail, log_dir);
    }

    let mut software_fallback_failed = false;
    if kind == StartupFailureKind::Renderer {
        #[cfg(target_os = "linux")]
        if renderer_fallback::request_pacman_renderer_retry() {
            std::process::exit(1);
        }
        match renderer_fallback::restart_on_software_stack() {
            FallbackUnavailable::AlreadyActive => software_fallback_failed = true,
            FallbackUnavailable::ExecFailed(error) => {
                tracing::error!(%error, "could not restart on the bundled software Vulkan driver");
            }
            reason => tracing::info!(?reason, "software Vulkan fallback not used"),
        }
    }

    show_startup_failure(kind, software_fallback_failed, detail, log_dir)
}

pub(super) fn show_startup_failure(
    kind: StartupFailureKind,
    software_fallback_failed: bool,
    detail: &str,
    log_dir: Option<&std::path::Path>,
) -> ! {
    let language = Language::from_code(
        &load_app_preferences(default_preferences_path())
            .unwrap_or_default()
            .language,
    );
    let alert =
        startup_alert::compose_alert(language, kind, software_fallback_failed, detail, log_dir);
    startup_alert::show(&alert);
    std::process::exit(1);
}

fn take_launch_activation_token() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let token = env::var("XDG_ACTIVATION_TOKEN").ok();
        if token.is_some() {
            // This runs before we start logging, Tokio or GPUI.
            unsafe { env::remove_var("XDG_ACTIVATION_TOKEN") };
        }
        token
    }
    #[cfg(not(target_os = "linux"))]
    None
}

fn register_external_open(
    intent: &StartupOpenIntent,
    preferences: &AppPreferences,
    activation_token: &Option<String>,
    incoming: &tokio::sync::mpsc::UnboundedSender<OpenRequest>,
) -> ControlFlow<(), Option<Registration>> {
    let paths = intent.document_paths();
    let request = (preferences.single_instance && !paths.is_empty()).then(|| OpenRequest {
        paths: paths.to_vec(),
        activation_token: activation_token.clone(),
    });
    match external_open::route(&external_open::registry_dir(), request, incoming.clone()) {
        Ok(Route::Forwarded) => ControlFlow::Break(()),
        Ok(Route::Local(registration)) => ControlFlow::Continue(Some(registration)),
        Err(error) => {
            tracing::warn!(%error, "external document routing unavailable");
            ControlFlow::Continue(None)
        }
    }
}

fn run_application(
    startup_intent: StartupOpenIntent,
    preferences: AppPreferences,
    activation_token: Option<String>,
    (incoming_tx, incoming_rx): (
        tokio::sync::mpsc::UnboundedSender<OpenRequest>,
        tokio::sync::mpsc::UnboundedReceiver<OpenRequest>,
    ),
    register_after_native_launch: bool,
    mut registration: Option<Registration>,
    log_dir: Option<PathBuf>,
) {
    let application = gpui_platform::application().with_assets(crate::ui::icon::IconAssets);
    #[cfg(target_os = "linux")]
    let application = linux_renderer::windowing(application);
    let native_launch_paths = Rc::new(RefCell::new(Some(Vec::new())));
    #[cfg(target_os = "macos")]
    application.on_open_urls({
        let native_launch_paths = native_launch_paths.clone();
        let incoming_tx = incoming_tx.clone();
        move |urls| {
            let paths = external_open::file_url_paths(urls);
            if paths.is_empty() {
                return;
            }
            if let Some(pending) = native_launch_paths.borrow_mut().as_mut() {
                pending.extend(paths);
                return;
            }
            let preferences = load_app_preferences(default_preferences_path()).unwrap_or_default();
            let request = OpenRequest {
                paths,
                activation_token: None,
            };
            let request = if preferences.single_instance {
                match incoming_tx.send(request) {
                    Ok(()) => return,
                    // AppKit can deliver opens after the last window closed.
                    Err(error) => error.0,
                }
            } else {
                request
            };
            if let Err(error) = external_open::spawn_independent(&request.paths) {
                tracing::warn!(%error, "could not open an independent window");
                let _ = incoming_tx.send(request);
            }
        }
    });
    application.run(move |cx: &mut App| {
        let native_paths = native_launch_paths.borrow_mut().take().unwrap_or_default();
        let startup_intent = if native_paths.is_empty() {
            startup_intent
        } else {
            let mut paths = startup_intent.document_paths().to_vec();
            paths.extend(native_paths);
            StartupOpenIntent::from_paths(paths)
        };
        if register_after_native_launch {
            match register_external_open(
                &startup_intent,
                &preferences,
                &activation_token,
                &incoming_tx,
            ) {
                ControlFlow::Continue(local) => registration = local,
                ControlFlow::Break(()) => {
                    cx.quit();
                    return;
                }
            }
        }
        let startup_batch = if preferences.single_instance {
            startup_intent.document_paths().to_vec()
        } else {
            Vec::new()
        };
        if let Err(error) = network::install_http_client(cx) {
            tracing::error!(%error, "failed to initialize HTTP client; remote images are disabled");
        }

        let startup_intent = startup_intent.with_preference(&preferences.startup);
        let shortcuts = sanitized_shortcut_overrides(&preferences.shortcut_overrides);
        bind_app_keys(cx, &shortcuts);
        install_menus(
            Language::from_code(&preferences.language),
            preferences.heading_menu_max_level,
            cx,
        );

        let session = load_session_state(default_session_path()).unwrap_or_default();
        let window_bounds = startup_window_bounds(&session.layout, cx);
        #[cfg(target_os = "linux")]
        gpui::linux_graphics::report(gpui::linux_graphics::Phase::Rendering);
        let opening = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from(MARKION_WINDOW_TITLE)),
                    #[cfg(any(target_os = "macos", target_os = "linux"))]
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_bounds: Some(window_bounds),
                app_id: Some(MARKION_APP_ID.to_string()),
                window_decorations: window_controls::requested_decorations(),
                // Windows delivers wheel and input work to visible windows
                // without activating them. Allow a dirty main window to
                // follow a 60 Hz display. This schedules no frames itself,
                // and GPUI retains its low-power and thermal limits.
                #[cfg(target_os = "windows")]
                inactive_frame_interval: Some(std::time::Duration::from_micros(16_667)),
                ..Default::default()
            },
            {
                let startup_intent = startup_intent.clone();
                move |window, cx| {
                    cx.new(|cx| {
                        let mut app = MarkionApp::from_startup_state(
                            preferences,
                            session,
                            window.appearance(),
                            cx,
                        );
                        app.observe_system_appearance(window, cx);
                        window.set_content_zoom(f32::from(app.interface_zoom) / 100.);
                        app.apply_launch_layout(&startup_intent);
                        // GPUI paints once inside open_window. Its text input handler
                        // must already own focus when that first frame is painted.
                        window.focus(&app.focus_handle, cx);
                        app
                    })
                }
            },
        );
        cx.spawn(async move |cx| {
            let main_window = opening.await.unwrap_or_else(|error| {
                report_startup_failure(
                    &format!("failed to open the Markion main window: {error:#}"),
                    log_dir.as_deref(),
                )
            });
            #[cfg(target_os = "linux")]
            {
                // Some compositors submit the first frame after open_window
                // resolves. Keep document restoration and recovery prompts
                // outside the deadline for a disposable graphics attempt.
                while linux_renderer::starting() {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(10))
                        .await;
                }
                renderer_fallback::record_pacman_renderer_phase("ready");
            }

            if let Err(error) = main_window.update(cx, |app, window, cx| {
                install_window_close_guard(window, cx.entity(), cx);
                app.install_layout_persistence(window, cx);
                if startup_batch.is_empty() {
                    app.apply_startup_open_intent(startup_intent.clone(), cx);
                }
                app.external_open_task = Some(external_open::receive_in_window(
                    main_window,
                    incoming_rx,
                    startup_batch,
                    registration,
                    cx,
                ));
                if activation_token.is_some() {
                    window.activate_window_with_token(activation_token);
                }
                app.restore_session_on_startup(&startup_intent, cx);
                app.check_recovery_on_startup(window, cx);
                app.arm_ai_local_data(cx);
                app.arm_file_tree_watch(cx);
                app.arm_git_branch_poll(cx);
                app.arm_git_recovery(cx);
                app.arm_git_background_checks(cx);
                app.arm_git_details_refresh(window, cx);
                app.arm_external_file_poll(cx);
                app.start_native_visual_smoke(window, cx);
                app.arm_update_checks(window, cx);
                // File-tree scanning starts when a workspace or document opens.
                cx.activate(true);
            }) {
                report_startup_failure(
                    &format!("failed to initialize the Markion main window: {error:#}"),
                    log_dir.as_deref(),
                );
            }
            STARTUP_COMPLETE.store(true, Ordering::Release);
        })
        .detach();
    });
}
