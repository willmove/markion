//! The picker is a sibling of the document's action scope. Text input,
//! composition, undo and shortcuts inside the picker never target the source.
use super::*;
use crate::ui::icon::{Icon, icon};
use ai_input::{AiInput, InputDown, InputEnter, InputUp};

const SCOPES: [(&str, Msg); 3] = [
    ("", Msg::ItemFiles),
    (">", Msg::QuickCommands),
    ("#", Msg::QuickHeadings),
];

actions!(quick_open, [FilesScope, CommandsScope, HeadingsScope]);

pub(super) fn bind(cx: &mut App) {
    let context = Some("QuickOpenPicker > AiInput");
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-1", FilesScope, context),
            KeyBinding::new("cmd-2", CommandsScope, context),
            KeyBinding::new("cmd-3", HeadingsScope, context),
        ]);
    } else {
        cx.bind_keys([
            KeyBinding::new("ctrl-1", FilesScope, context),
            KeyBinding::new("ctrl-2", CommandsScope, context),
            KeyBinding::new("ctrl-3", HeadingsScope, context),
        ]);
    }
}

// Keep typed and clicked scopes in sync, including full-width IME input.
fn scope_query(query: &str) -> (&'static str, &str) {
    let query = query.trim_start();
    if let Some(term) = query.strip_prefix(['>', '＞', '》']) {
        (">", term)
    } else if let Some(term) = query.strip_prefix(['#', '＃']) {
        ("#", term)
    } else {
        ("", query)
    }
}

#[derive(Clone)]
enum Target {
    Action(Rc<dyn gpui::Action>),
    Tab(TabContextTarget),
    Recent(PathBuf),
    File(PathBuf),
    Heading(usize),
    Back,
    ToggleReading,
    ClearReading,
    Workspace(PathBuf),
    Pin(PathBuf),
    Unpin(PathBuf),
}

struct Entry {
    title: String,
    detail: String,
    keywords: String,
    target: Target,
}

impl Entry {
    fn new(title: String, detail: String, target: Target) -> Self {
        let keywords = format!("{title} {detail}").to_lowercase();
        Self {
            title,
            detail,
            keywords,
            target,
        }
    }
}

pub(super) struct Picker {
    pub(super) open: bool,
    input: Entity<AiInput>,
    previous: Option<FocusHandle>,
    rows: gpui::UniformListScrollHandle,
    query: String,
    commands: Vec<Entry>,
    files: Option<Vec<Entry>>,
    headings: Option<((DocumentInstanceId, u64), Vec<Entry>)>,
    matches: Vec<usize>,
    selected: usize,
}

impl Picker {
    pub(super) fn new(cx: &mut Context<MarkionApp>) -> Self {
        let input = cx.new(|cx| AiInput::new("", false, false, cx));
        cx.observe(&input, |app, input, cx| {
            let query = input.read(cx).text();
            if app.picker.open && query != app.picker.query {
                app.picker.query = query.to_owned();
                app.filter_picker();
                cx.notify();
            }
        })
        .detach();
        Self {
            open: false,
            input,
            previous: None,
            rows: gpui::UniformListScrollHandle::new(),
            query: String::new(),
            commands: Vec::new(),
            files: None,
            headings: None,
            matches: Vec::new(),
            selected: 0,
        }
    }

    fn composing(&self, cx: &App) -> bool {
        self.input.read(cx).field.marked_range.is_some()
    }
    fn entries(&self) -> &[Entry] {
        match scope_query(&self.query).0 {
            ">" => &self.commands,
            "#" => self
                .headings
                .as_ref()
                .map_or(&[], |(_, rows)| rows.as_slice()),
            _ => self.files.as_deref().unwrap_or_default(),
        }
    }
    pub(super) fn invalidate_files(&mut self) {
        self.files = None;
    }
    fn entry(&self, index: usize) -> Option<&Entry> {
        self.entries().get(*self.matches.get(index)?)
    }
    fn select(&mut self, index: usize) {
        if !self.matches.is_empty() {
            self.selected = index.min(self.matches.len() - 1);
            self.rows
                .scroll_to_item(self.selected, gpui::ScrollStrategy::Center);
        }
    }
}

impl MarkionApp {
    pub(super) fn pin_workspace(&mut self, root: PathBuf, pinned: bool, cx: &mut Context<Self>) {
        self.session.pinned_workspaces.retain(|p| p != &root);
        if pinned {
            self.session.pinned_workspaces.insert(0, root);
        }
        self.close_workspace_switcher();
        self.persist_session();
        cx.notify();
    }

    fn collect_commands(&self, menu: Menu, w: &Window, cx: &App, entries: &mut Vec<Entry>) {
        if menu.disabled {
            return;
        }
        for item in menu.items {
            match item {
                MenuItem::Submenu(sub) => self.collect_commands(sub, w, cx, entries),
                MenuItem::Action {
                    name,
                    action,
                    disabled: false,
                    ..
                } if !action.partial_eq(&QuickOpen)
                    && (!action.partial_eq(&CancelDocxImport) || self.docx_import.is_running())
                    && w.is_action_available_in(action.as_ref(), &self.focus_handle, cx) =>
                {
                    let key = w
                        .bindings_for_action_in(action.as_ref(), &self.focus_handle)
                        .first()
                        .and_then(|b| b.keystrokes().first())
                        .map(|k| k.display(cx.platform_info().os).to_string())
                        .unwrap_or_default();
                    let detail = if key.is_empty() {
                        menu.name.to_string()
                    } else {
                        format!("{}   {key}", menu.name)
                    };
                    let alias = action.name().to_lowercase();
                    let mut entry =
                        Entry::new(name.to_string(), detail, Target::Action(Rc::from(action)));
                    entry.keywords.push(' ');
                    entry.keywords.push_str(&alias);
                    entries.push(entry);
                }
                _ => {}
            }
        }
    }

    pub(super) fn quick_open(&mut self, _: &QuickOpen, w: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_application_menu();
        if self.picker.open
            || self.preferences_panel_open
            || self.has_text_input_focus()
            || self.input_marked_len > 0
            || self.search_visible
            || self.confirming_close
            || self
                .active_tab()
                .document_tab()
                .is_some_and(|tab| tab.marked_range.is_some())
            || self.recovery_manager.is_some()
            || self.about_dialog_open
            || self.markdown_reference_open
            || self.examples_gallery.is_some()
            || self.diagram_zoom.is_some()
            || self.slash_commands.is_some()
            || self.emoji_completer.is_some()
            || self.file_tree_context_menu.is_some()
            || self.editor_context_menu.is_some()
            || self.preview_context_menu.is_some()
            || self.tab_context_menu.is_some()
            || self.link_editor.is_some()
            || self.token_editor.is_some()
            || self.git_ui.center_open
            || self.git_ui.settings.is_some()
            || self.git_ui.onboarding.is_some()
            || self.git_ui.inspection.is_some()
            || self.git_ui.conflict_surface_open
            || self.block_menu.is_some()
            || self.visual_table_menu.is_some()
            || self.code_language_menu.is_some()
        {
            return;
        }
        let mut commands = Vec::new();
        for menu in bootstrap::application_menus(self.language, self.heading_menu_max_level) {
            self.collect_commands(menu, w, cx, &mut commands);
        }
        self.close_workspace_switcher();
        if self
            .reading_history
            .iter()
            .any(|(t, _)| self.tabs.iter().any(|tab| t.matches_document_identity(tab)))
        {
            commands.push(Entry::new(
                self.tr(Msg::ReturnToPlace).to_string(),
                String::new(),
                Target::Back,
            ));
        }
        commands.push(Entry::new(
            self.tr(Msg::RememberReading).to_string(),
            if self.session.reading_disabled {
                "○"
            } else {
                "✓"
            }
            .into(),
            Target::ToggleReading,
        ));
        commands.push(Entry::new(
            self.tr(Msg::ForgetReading).to_string(),
            String::new(),
            Target::ClearReading,
        ));
        if self.file_tree.is_some()
            && !self
                .session
                .pinned_workspaces
                .contains(&self.workspace_root)
        {
            commands.push(Entry::new(
                self.tr(Msg::QuickPin).to_string(),
                self.workspace_root.display().to_string(),
                Target::Pin(self.workspace_root.clone()),
            ));
        }
        for root in &self.session.pinned_workspaces {
            commands.push(Entry::new(
                self.tr(Msg::QuickUnpin).to_string(),
                root.display().to_string(),
                Target::Unpin(root.clone()),
            ));
        }
        self.picker.commands = commands;
        self.picker.previous = w.focused(cx);
        self.picker.open = true;
        self.picker.query.clear();
        self.picker.input.update(cx, |input, cx| input.set("", cx));
        self.filter_picker();
        w.focus(&self.picker.input.read(cx).focus.clone(), cx);
        cx.notify();
    }

    // The full scanned tree includes collapsed folders. Build its searchable
    // projection once per open, sharing invalidation with the Files panel.
    // No filesystem probes, canonicalization or text derivation during filtering.
    fn picker_files(&self) -> Vec<Entry> {
        // Only resolve open tabs on projection creation. The tree and recents
        // already carry normalized paths, including macOS /private aliases.
        let identities: Vec<_> = self.tabs.iter().map(EditorTab::focus_identity).collect();
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        let root = &self.workspace_root;
        let folder = |path: &Path| {
            let parent = path.parent().unwrap_or(path);
            if parent == root {
                return String::new();
            }
            parent
                .strip_prefix(root)
                .unwrap_or(parent)
                .to_string_lossy()
                .into_owned()
        };
        for (ix, tab) in self.tabs.iter().enumerate() {
            let detail = if let Some(path) = identities[ix].as_deref() {
                seen.insert(path);
                folder(path)
            } else {
                format!("{} {}", self.tr(Msg::ItemNewTab), ix + 1)
            };
            let mut row = Entry::new(
                tab.title(),
                if tab.is_dirty() {
                    format!("●  {detail}")
                } else {
                    detail
                },
                Target::Tab(TabContextTarget::capture(ix, tab)),
            );
            if let Some(path) = &identities[ix] {
                row.keywords.push(' ');
                row.keywords
                    .push_str(&path.to_string_lossy().replace('\\', "/").to_lowercase());
            }
            rows.push(row);
        }
        for root in &self.session.pinned_workspaces {
            rows.push(Entry::new(
                format!("★ {}", title_from_path(Some(root))),
                format!("{}  {}", self.tr(Msg::QuickPinned), root.display()),
                Target::Workspace(root.clone()),
            ));
        }
        for path in &self.session.recent_files {
            if seen.insert(path) {
                let mut row = Entry::new(
                    title_from_path(Some(path)).to_string(),
                    format!("{}  {}", self.tr(Msg::ItemOpenRecent), folder(path)),
                    Target::Recent(path.clone()),
                );
                row.keywords.push(' ');
                row.keywords
                    .push_str(&path.to_string_lossy().replace('\\', "/").to_lowercase());
                rows.push(row);
            }
        }
        if let Some(tree) = &self.file_tree {
            for file in &tree.entries {
                if file.kind == FileTreeEntryKind::File && seen.insert(&file.path) {
                    let mut row = Entry::new(
                        file.name.clone(),
                        folder(&file.path),
                        Target::File(file.path.clone()),
                    );
                    row.keywords = file
                        .path
                        .strip_prefix(root)
                        .unwrap_or(&file.path)
                        .to_string_lossy()
                        .replace('\\', "/")
                        .to_lowercase();
                    rows.push(row);
                }
            }
        }
        rows
    }

    fn heading_key(&self) -> Option<(DocumentInstanceId, u64)> {
        self.active_tab()
            .document_kind()
            .filter(|kind| !kind.bypasses_markdown_pipeline())
            .map(|_| self.active_document_target())
    }

    pub(super) fn refresh_picker_if_needed(&mut self) {
        if !self.picker.open {
            return;
        }
        let refresh = match scope_query(&self.picker.query).0 {
            ">" => false,
            "#" => self.picker.headings.as_ref().map(|h| h.0) != self.heading_key(),
            _ => self.picker.files.is_none(),
        };
        if refresh {
            self.filter_picker();
        }
    }

    fn filter_picker(&mut self) {
        let (scope, filter) = scope_query(&self.picker.query);
        let needle = if scope == ">" {
            filter.to_lowercase()
        } else if scope == "#" {
            let key = self.heading_key();
            if self.picker.headings.as_ref().map(|h| h.0) != key {
                self.picker.headings = key.map(|key| {
                    let mut parents: Vec<(u8, String)> = Vec::new();
                    let mut rows = Vec::new();
                    for (i, heading) in self.active_tab().document.outline().into_iter().enumerate()
                    {
                        while parents.last().is_some_and(|p| p.0 >= heading.level) {
                            parents.pop();
                        }
                        let parent = parents.last().map_or("", |p| p.1.as_str());
                        let detail = format!("H{} · {}  {parent}", heading.level, i + 1);
                        parents.push((heading.level, heading.title.clone()));
                        rows.push(Entry::new(
                            heading.title,
                            detail,
                            Target::Heading(heading.offset),
                        ));
                    }
                    (key, rows)
                });
            }
            filter.to_lowercase()
        } else {
            if self.picker.files.is_none() {
                self.picker.files = Some(self.picker_files());
            }
            filter.replace('\\', "/").to_lowercase()
        };
        let terms: Vec<_> = needle.split_whitespace().collect();
        self.picker.matches = self
            .picker
            .entries()
            .iter()
            .enumerate()
            .filter(|(_, row)| terms.iter().all(|s| row.keywords.contains(s)))
            .map(|(i, _)| i)
            .collect();
        self.picker.selected = 0;
        self.picker.select(0);
    }

    fn leave_picker(&mut self, cancel: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.picker.open = false;
        let previous = self.picker.previous.take();
        let focus = if cancel {
            previous.as_ref().unwrap_or(&self.focus_handle)
        } else {
            &self.focus_handle
        };
        w.focus(focus, cx);
        self.picker.query.clear();
        self.picker.commands.clear();
        self.picker.files = None;
        self.picker.headings = None;
        self.picker.matches.clear();
        self.picker.input.update(cx, |input, cx| input.set("", cx));
        cx.notify();
    }

    fn picker_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.picker.matches.len();
        if n > 0 && !self.picker.composing(cx) {
            let next = (self.picker.selected as isize + delta).rem_euclid(n as isize);
            self.picker.select(next as usize);
            cx.notify();
        }
        cx.stop_propagation();
    }

    fn confirm_picker(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if !self.picker.open || self.picker.composing(cx) {
            return;
        }
        let Some(choice) = self.picker.entry(index).map(|e| e.target.clone()) else {
            return;
        };
        if matches!(choice, Target::Heading(_))
            && self.picker.headings.as_ref().map(|h| h.0) != self.heading_key()
        {
            self.filter_picker();
            cx.notify();
            return;
        }
        self.leave_picker(false, w, cx);
        match choice {
            Target::Tab(target) => {
                if let Some(index) = self.tabs.iter().position(|tab| target.matches(tab)) {
                    if index != self.active_tab {
                        self.record_return_place();
                    }
                    self.switch_active_tab(index, cx);
                }
            }
            Target::Recent(path) => {
                let origin = self.return_place();
                self.open_recent_path(path, cx);
                if let Some(p) = origin
                    && !p.0.matches_document_identity(self.active_tab())
                {
                    self.push_return_place(p);
                }
            }
            Target::File(path) => {
                let origin = self.return_place();
                self.open_tree_file_confirmed(path, cx);
                if let Some(p) = origin
                    && !p.0.matches_document_identity(self.active_tab())
                {
                    self.push_return_place(p);
                }
            }
            Target::Back => self.return_to_place(cx),
            Target::Workspace(path) => self.switch_to_workspace(path, cx),
            Target::Pin(path) => self.pin_workspace(path, true, cx),
            Target::Unpin(path) => self.pin_workspace(path, false, cx),
            Target::ToggleReading => {
                self.session.reading_disabled = !self.session.reading_disabled;
                self.persist_session();
            }
            Target::ClearReading => {
                self.session.reading_positions.clear();
                self.reading_history.clear();
                self.persist_session();
            }
            Target::Heading(offset) => self.navigate_to_outline_heading(offset, cx),
            Target::Action(action) => {
                if w.is_action_available_in(action.as_ref(), &self.focus_handle, cx) {
                    w.dispatch_action(action.boxed_clone(), cx);
                }
            }
        }
    }

    fn select_picker_scope(&mut self, prefix: &str, w: &mut Window, cx: &mut Context<Self>) {
        if !self.picker.open || self.picker.composing(cx) {
            return;
        }
        self.picker.input.update(cx, |input, cx| {
            let (current, term) = scope_query(input.text());
            if current != prefix {
                input.set(format!("{prefix}{term}"), cx);
            }
        });
        w.focus(&self.picker.input.read(cx).focus.clone(), cx);
    }

    fn picker_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.palette();
        let item = self.chrome_item_palette(p);
        let selected = self.picker.selected == index;
        let mut row = div()
            .id(("quick-result", index))
            .w_full()
            .h(px(40.))
            .px_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded_md()
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(if selected { item.active_text } else { p.text })
            .when(selected, |s| s.bg(item.active_bg))
            .hover(move |s| s.bg(item.active_bg).text_color(item.active_text));
        if let Some(entry) = self.picker.entry(index) {
            let glyph = match &entry.target {
                Target::Tab(t) if t.index == self.active_tab => Icon::Check,
                Target::File(_) | Target::Tab(_) => Icon::FileText,
                Target::Recent(_) | Target::Back => Icon::History,
                Target::Workspace(_) | Target::Unpin(_) => Icon::Folder,
                Target::Heading(_) => Icon::List,
                _ => Icon::ChevronRight,
            };
            row = row
                .child(icon(
                    glyph,
                    16.,
                    if selected { item.active_text } else { p.muted },
                ))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .child(entry.title.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .max_w(gpui::relative(0.55))
                        .truncate()
                        .text_size(px(11.))
                        .when(!selected, |s| s.text_color(p.muted))
                        .child(entry.detail.clone()),
                )
                .child(div().w(px(14.)).child(if selected { "↵" } else { "" }))
                .on_click(cx.listener(move |app, _, w, cx| app.confirm_picker(index, w, cx)));
        }
        row
    }
}

pub(super) fn overlay(app: &MarkionApp, w: &Window, cx: &mut Context<MarkionApp>) -> Div {
    let p = app.palette();
    let n = app.picker.matches.len();
    let entity = cx.entity();
    let height = (f32::from(w.viewport_size().height) - 180.).clamp(80., 360.);
    let input = app.picker.input.clone();
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000052))
        .px_4()
        .pt(px(56.))
        .flex()
        .items_start()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, _, w, cx| {
                if !app.picker.composing(cx) {
                    app.leave_picker(true, w, cx);
                }
                cx.stop_propagation();
            }),
        )
        .child(
            div()
                .id("quick-open-panel")
                .debug_selector(|| "quick-open-panel".into())
                .role(gpui::Role::Dialog)
                .aria_label(app.tr(Msg::QuickOpen))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .w_full()
                .max_w(px(610.))
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_lg()
                .shadow_lg()
                .bg(p.panel_bg)
                .border_1()
                .border_color(p.border)
                .text_color(p.text)
                .key_context("QuickOpenPicker")
                .capture_action(cx.listener(|app, _: &FilesScope, w, cx| {
                    cx.stop_propagation();
                    app.select_picker_scope("", w, cx);
                }))
                .capture_action(cx.listener(|app, _: &CommandsScope, w, cx| {
                    cx.stop_propagation();
                    app.select_picker_scope(">", w, cx);
                }))
                .capture_action(cx.listener(|app, _: &HeadingsScope, w, cx| {
                    cx.stop_propagation();
                    app.select_picker_scope("#", w, cx);
                }))
                .capture_action(cx.listener(|app, _: &InputDown, _, cx| app.picker_move(1, cx)))
                .capture_action(cx.listener(|app, _: &InputUp, _, cx| app.picker_move(-1, cx)))
                .on_action(cx.listener(|app, _: &Indent, _, cx| app.picker_move(1, cx)))
                .on_action(cx.listener(|app, _: &Outdent, _, cx| app.picker_move(-1, cx)))
                .on_action(cx.listener(|app, _: &PageDown, _, cx| app.picker_move(6, cx)))
                .on_action(cx.listener(|app, _: &PageUp, _, cx| app.picker_move(-6, cx)))
                .capture_action(cx.listener(|app, _: &InputEnter, w, cx| {
                    app.confirm_picker(app.picker.selected, w, cx)
                }))
                .on_action(cx.listener(|app, _: &ClearFileTreeSearch, w, cx| {
                    if !app.picker.composing(cx) {
                        app.leave_picker(true, w, cx);
                    }
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .rounded_md()
                        .border_1()
                        .border_color(p.active_text)
                        .bg(p.surface_bg)
                        .child(icon(Icon::Search, 17., p.active_text))
                        .child(
                            div()
                                .text_color(p.muted)
                                .text_size(px(12.))
                                .child(app.tr(Msg::QuickOpen)),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .h(px(38.))
                                .pt(px(8.))
                                .overflow_hidden()
                                .child(input),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.muted)
                                .child(n.to_string()),
                        ),
                )
                .when(n == 0, |panel| {
                    panel.child(
                        div()
                            .p_3()
                            .text_size(px(13.))
                            .text_color(p.muted)
                            .child(app.tr(Msg::QuickNoMatches)),
                    )
                })
                .when(n > 0, |panel| {
                    panel.child(
                        gpui::uniform_list("quick-results", n, move |range, _, cx| {
                            entity.update(cx, |app, cx| {
                                range
                                    .map(|index| app.picker_row(index, cx))
                                    .collect::<Vec<_>>()
                            })
                        })
                        .track_scroll(&app.picker.rows)
                        .w_full()
                        .h(px(height.min(40. * n as f32))),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(12.))
                        .text_color(p.muted)
                        .children(
                            SCOPES
                                .into_iter()
                                .enumerate()
                                .map(|(index, (prefix, msg))| {
                                    let modifier = if cfg!(target_os = "macos") {
                                        "⌘"
                                    } else {
                                        "Ctrl+"
                                    };
                                    let key = format!("{modifier}{}", index + 1);
                                    let selected = scope_query(&app.picker.query).0 == prefix;
                                    let label = app.tr(msg);
                                    let click = cx.listener(move |app, _: &(), w, cx| {
                                        app.select_picker_scope(prefix, w, cx)
                                    });
                                    div()
                                        .id(("picker-scope", msg as usize))
                                        .role(gpui::Role::Button)
                                        .aria_label(format!("{label} {key}"))
                                        .aria_selected(selected)
                                        .on_a11y_action(
                                            gpui::AccessibleAction::Click,
                                            move |_, w, cx| click(&(), w, cx),
                                        )
                                        .min_w_0()
                                        .truncate()
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .when(selected, |s| {
                                            s.bg(p.active_bg).text_color(p.active_text)
                                        })
                                        .hover(move |s| s.bg(p.active_bg).text_color(p.active_text))
                                        .on_click(cx.listener(move |app, _, w, cx| {
                                            app.select_picker_scope(prefix, w, cx)
                                        }))
                                        .child(
                                            format!("{prefix} {label}  {key}")
                                                .trim_start()
                                                .to_owned(),
                                        )
                                }),
                        )
                        .child(div().flex_1())
                        .when(w.viewport_size().width > px(510.), |footer| {
                            footer
                                .child(div().flex_none().text_size(px(11.)).child("↑ ↓   ↵   Esc"))
                        }),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_preserve_mixed_queries_and_use_full_width_prefixes() {
        for prefix in ["#", "＃", ">", "＞", "》", ""] {
            let query = format!("  {prefix}目录 alpha");
            let (canonical, term) = scope_query(&query);
            assert_eq!(term, "目录 alpha");
            assert_eq!(
                canonical,
                match prefix {
                    "#" | "＃" => "#",
                    "" => "",
                    _ => ">",
                }
            );
        }
    }

    #[gpui::test]
    fn pins_switch_empty_roots_and_remove_missing_folders_without_losing_drafts(
        cx: &mut gpui::TestAppContext,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let empty = dir.path().join("空目录");
        fs::create_dir_all(&empty).unwrap();
        let missing = dir.path().join("missing");
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            app.session = SessionState::default();
            app.active_tab_mut().document.insert(0, "draft");
            app.pin_workspace(empty.clone(), true, cx);
            app.pin_workspace(empty.clone(), true, cx);
            app.pin_workspace(missing.clone(), true, cx);
            assert_eq!(app.session.pinned_workspaces.len(), 2);
            assert!(
                app.picker_files()
                    .iter()
                    .any(|r| matches!(&r.target,Target::Workspace(p) if p==&empty))
            );
            app.switch_to_workspace(empty.clone(), cx);
            assert_eq!(
                comparable_document_path(&app.workspace_root),
                comparable_document_path(&empty)
            );
            app.switch_to_workspace(missing.clone(), cx);
            app.pin_workspace(missing, false, cx);
            assert_eq!(app.session.pinned_workspaces, vec![empty]);
            assert!(
                app.tabs
                    .iter()
                    .any(|t| t.is_dirty() && t.document.text().starts_with("draft"))
            );
        });
    }

    #[gpui::test]
    fn mixed_paths_are_indexed_once_and_last_entry_opens(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_owned();
        let last = root.join("项目10000/Spec中文.md");
        fs::create_dir_all(last.parent().unwrap()).unwrap();
        fs::write(&last, "last").unwrap();
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.workspace_root = root.clone();
            app.file_tree = Some(FileTree {
                root: root.clone(),
                show_hidden: false,
                show_code_files: false,
                entries: (1..=10000)
                    .map(|i| FileTreeEntry {
                        path: root.join(format!("项目{i}/Spec中文.md")),
                        name: "Spec中文.md".into(),
                        depth: 1,
                        kind: FileTreeEntryKind::File,
                        file_kind: Some(markion::FileTreeFileKind::Markdown),
                    })
                    .collect(),
            });
            app.view_mode = ViewMode::Edit;
            app.session = SessionState::default();
            app
        });
        cx.update(|w, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            app.update(cx, |app, cx| {
                w.focus(&app.focus_handle, cx);
                app.quick_open(&QuickOpen, w, cx);
                let ptr = app.picker.files.as_ref().unwrap().as_ptr();
                for query in ["spec", "Spec中文", "项目10000/spec", "中文"] {
                    app.picker.query = query.into();
                    app.filter_picker();
                    assert_eq!(app.picker.files.as_ref().unwrap().as_ptr(), ptr);
                }
                assert_eq!(app.picker.matches.len(), 10000);
                assert_eq!(app.picker.entry(9999).unwrap().detail, "项目10000");
                app.picker
                    .input
                    .update(cx, |input, cx| input.set("中文", cx));
            });
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("up");
        cx.run_until_parked();
        app.update(cx, |app, _| assert_eq!(app.picker.selected, 9999));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert_eq!(app.active_tab().document.text(), "last");
            assert!(app.picker.files.is_none());
        });
    }

    #[gpui::test]
    fn headings_follow_live_document_and_tree_invalidation(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                "# 一\n\n## 示例 Test",
            ))];
            app
        });
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                app.quick_open(&QuickOpen, w, cx);
                app.invalidate_tree_projection();
                assert!(app.picker.entry(0).is_none());
                app.picker.query = "#示例 test".into();
                app.filter_picker();
                assert!(app.picker.entry(0).unwrap().detail.contains('一'));
                app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                    "# 二\n\n中文\n\n## 示例 Test",
                ))];
                app.confirm_picker(0, w, cx);
                assert!(app.picker.open);
                assert_eq!(app.cursor_offset(), 0);
                app.confirm_picker(0, w, cx);
                assert_eq!(
                    app.cursor_offset(),
                    app.active_tab().document.text().find("##").unwrap()
                );
            })
        });
    }

    #[gpui::test]
    fn quick_open_actual_rebinding_respects_legacy_key_ownership(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        cx.update(|w, cx| {
            w.activate_window();
            let focus = app.read(cx).focus_handle.clone();
            w.focus(&focus, cx);
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            let focus = app.read(cx).focus_handle.clone();
            for (overrides, n) in [
                (BTreeMap::new(), 1),
                (BTreeMap::from([("bold".into(), "secondary-p".into())]), 0),
                (
                    BTreeMap::from([
                        ("bold".into(), "secondary-p".into()),
                        ("quick-open".into(), "secondary-alt-p".into()),
                    ]),
                    1,
                ),
            ] {
                cx.clear_key_bindings();
                bind_app_keys(cx, &overrides);
                let bound = w.bindings_for_action_in(&QuickOpen, &focus);
                assert_eq!(bound.len(), n);
                if let Some(binding) = bound.first() {
                    let key = binding.keystrokes().first().unwrap();
                    assert_eq!(key.key(), "p");
                    assert_eq!(key.modifiers().alt, overrides.contains_key("quick-open"));
                }
            }
        });
    }

    #[gpui::test]
    fn quick_open_keeps_ime_and_cancel_out_of_document(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| {
            let mut app = MarkionApp::new(cx);
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text(
                "中文 unchanged",
            ))];
            app.language = Language::En;
            app.view_mode = ViewMode::Edit;
            app
        });
        cx.update(|w, cx| {
            bind_app_keys(cx, &BTreeMap::new());
            w.activate_window();
            app.update(cx, |app, cx| {
                app.git_ui.center_open = true;
                app.quick_open(&QuickOpen, w, cx);
                assert!(!app.picker.open);
                app.git_ui.center_open = false;
                app.active_tab_mut().selected_range = 0..6;
                app.active_tab_mut().selection_reversed = true;
                w.focus(&app.focus_handle, cx);
                cx.notify();
            });
        });
        cx.run_until_parked();
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-p"
        } else {
            "ctrl-p"
        });
        cx.run_until_parked();
        let input = app.update(cx, |app, _| {
            assert!(app.picker.open);
            app.picker.input.clone()
        });
        cx.update(|w, cx| {
            input.update(cx, |i, cx| {
                EntityInputHandler::replace_and_mark_text_in_range(i, None, "zhong", None, w, cx)
            });
            app.update(cx, |app, cx| {
                app.select_picker_scope("#", w, cx);
                assert_eq!(input.read(cx).text(), "zhong");
                app.confirm_picker(0, w, cx);
                assert!(app.picker.open);
            });
            input.update(cx, |i, cx| {
                EntityInputHandler::replace_text_in_range(i, None, "中", w, cx)
            });
            app.update(cx, |app, cx| {
                for (scope, expected) in [("#", "#中"), (">", ">中"), ("", "中")] {
                    app.select_picker_scope(scope, w, cx);
                    assert_eq!(input.read(cx).text(), expected);
                }
            });
        });
        for (digit, expected) in [(3, "#中"), (2, ">中"), (1, "中")] {
            let modifier = if cfg!(target_os = "macos") {
                "cmd"
            } else {
                "ctrl"
            };
            cx.simulate_keystrokes(&format!("{modifier}-{digit}"));
            cx.run_until_parked();
            cx.update(|w, cx| {
                assert_eq!(input.read(cx).text(), expected);
                assert!(input.read(cx).focus.is_focused(w));
                assert_eq!(app.read(cx).active_tab().document.text(), "中文 unchanged");
            });
        }
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|w, cx| {
            app.update(cx, |app, cx| {
                assert!(!app.picker.open);
                assert!(app.focus_handle.is_focused(w));
                assert_eq!(app.active_tab().selected_range, 0..6);
                assert!(app.active_tab().selection_reversed);
                app.quick_open(&QuickOpen, w, cx);
            });
            input.update(cx, |i, cx| i.set(">read mode", cx));
        });
        cx.run_until_parked();
        app.update(cx, |app, _| assert!(!app.picker.matches.is_empty()));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(!app.picker.open);
            assert_eq!(app.view_mode, ViewMode::Read);
            assert_eq!(app.active_tab().document.text(), "中文 unchanged");
        });
    }
}
