use super::*;

/// Keep unopened paths in the session until read completion or an explicit open.
/// The shared order also identifies the restore job across async callbacks.
pub(super) struct StartupRestore {
    order: Arc<Vec<PathBuf>>,
    pending: HashSet<PathBuf>,
}

impl StartupRestore {
    fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            pending: paths.iter().cloned().collect(),
            order: Arc::new(paths),
        }
    }

    pub(super) fn consume(&mut self, path: &Path) {
        self.pending.remove(path);
    }

    pub(super) fn include_pending(&self, root: &Path, paths: &mut Vec<PathBuf>) {
        paths.extend(
            self.pending
                .iter()
                .filter(|path| path.starts_with(root))
                .cloned(),
        );
        let ranks: HashMap<_, _> = self.order.iter().enumerate().map(|(i, p)| (p, i)).collect();
        paths.sort_by_key(|path| ranks.get(path).copied().unwrap_or(usize::MAX));
        paths.dedup();
    }
}

enum RestoredFile {
    Text(String, DiskIdentity),
    Image,
}

impl RestoredFile {
    fn read(path: &Path) -> io::Result<Self> {
        if !path.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "unavailable session file",
            ));
        }
        if is_openable_text_path(path) {
            let (text, identity) = read_document_source(path)?;
            Ok(Self::Text(text, identity))
        } else if image_extension_supported(path) {
            Ok(Self::Image)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unavailable session path",
            ))
        }
    }

    fn into_tab(self, path: PathBuf, app: &MarkionApp) -> EditorTab {
        match self {
            Self::Text(text, identity) => {
                app.editor_tab_for_document(MarkdownDocument::from_loaded(text, path, identity))
            }
            Self::Image => app.editor_tab_for_image(path),
        }
    }
}

impl MarkionApp {
    fn restoring(&self, order: &std::sync::Weak<Vec<PathBuf>>) -> bool {
        self.startup_restore
            .as_ref()
            .is_some_and(|restore| Arc::downgrade(&restore.order).ptr_eq(order))
    }

    pub(super) fn restore_session_on_startup(
        &mut self,
        intent: &StartupOpenIntent,
        cx: &mut Context<Self>,
    ) {
        if !should_restore_session(intent) {
            return;
        }
        let snapshot = self.session.current_workspace();
        let root = snapshot
            .map(|s| s.root.clone())
            .or_else(|| self.session.workspace_root.clone());
        let paths = snapshot
            .map(|s| &s.open_files)
            .unwrap_or(&self.session.open_files);
        if paths.is_empty() && root.is_none() {
            return;
        }
        let preferred = snapshot
            .and_then(|s| s.active_file.as_ref())
            .or(self.session.active_file.as_ref());
        let restore = StartupRestore::new(paths.clone());
        let order = Arc::downgrade(&restore.order);
        let mut remaining = paths.clone();
        if let Some(index) =
            preferred.and_then(|p| remaining.iter().position(|candidate| candidate == p))
        {
            let active = remaining.remove(index);
            remaining.push(active);
        }
        let original = self.active_document_target();
        self.startup_restore = Some(restore);
        cx.spawn(async move |this, cx| {
            let (root, first, remaining) = cx
                .background_spawn(async move {
                    // Try the selected file before even probing its siblings. The
                    // old fallback when the active path is missing was the last valid tab.
                    let first = std::iter::from_fn(|| remaining.pop())
                        .find_map(|path| RestoredFile::read(&path).ok().map(|file| (path, file)));
                    let root = root.filter(|p| p.is_dir()).or_else(|| {
                        first
                            .as_ref()
                            .and_then(|(p, _)| p.parent().map(Path::to_path_buf))
                    });
                    (root, first, remaining)
                })
                .await;
            let accepted = this.update(cx, |app, cx| {
                if !app.restoring(&order) {
                    return false;
                }
                if let Some((path, file)) = first {
                    let replace = app.tabs.len() == 1
                        && app.active_tab().is_document()
                        && app.active_document_target() == original
                        && !app.active_tab().is_dirty()
                        && app.active_tab().path().is_none();
                    app.install_first_restored_tab(path, file, replace, cx);
                }
                if let Some(root) = root {
                    app.install_workspace_root(root, cx);
                    app.schedule_file_tree_scan(None, cx);
                }
                cx.notify();
                true
            });
            if !matches!(accepted, Ok(true)) {
                return;
            }
            let job = order.clone();
            let siblings = cx
                .background_spawn(async move {
                    remaining
                        .into_iter()
                        .take_while(|_| job.strong_count() > 0)
                        .filter_map(|path| {
                            RestoredFile::read(&path).ok().map(|file| {
                                let identity = comparable_document_path(&path);
                                (path, identity, file)
                            })
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if !app.restoring(&order) {
                    return;
                }
                let restore = app.startup_restore.take().expect("matched restore job");
                app.install_restored_siblings(restore, siblings);
                app.reveal_active_tab_in_strip();
                app.sync_and_persist_session();
                cx.notify();
            });
        })
        .detach();
    }

    fn install_first_restored_tab(
        &mut self,
        path: PathBuf,
        file: RestoredFile,
        replace: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(restore) = &mut self.startup_restore else {
            return;
        };
        if !restore.pending.remove(&path)
            || find_tab_with_document_path(&self.tabs, &path).is_some()
        {
            return;
        }
        let tab = file.into_tab(path, self);
        if replace {
            self.replace_active_with_tab(tab, cx);
        } else {
            self.tabs.push(tab);
        }
    }

    fn install_restored_siblings(
        &mut self,
        restore: StartupRestore,
        siblings: Vec<(PathBuf, PathBuf, RestoredFile)>,
    ) {
        if siblings.is_empty() {
            return;
        }
        let mut open: HashSet<_> = self
            .tabs
            .iter()
            .filter_map(EditorTab::focus_identity)
            .collect();
        let active = TabContextTarget::capture(self.active_tab, self.active_tab());
        let ranks: HashMap<_, _> = restore
            .order
            .iter()
            .enumerate()
            .map(|(i, p)| (p.as_path(), i))
            .collect();
        for (path, identity, file) in siblings {
            if restore.pending.contains(&path) && open.insert(identity) {
                self.tabs.push(file.into_tab(path, self));
            }
        }
        // Stable sorting keeps newly opened unrelated tabs in their relative order.
        // No tab activation or dormancy transition occurs during this reorder.
        self.tabs.sort_by_key(|t| {
            t.path()
                .and_then(|p| ranks.get(p))
                .copied()
                .unwrap_or(usize::MAX)
        });
        if let Some(menu) = &mut self.tab_context_menu
            && let Some(index) = self.tabs.iter().position(|t| menu.target.matches(t))
        {
            menu.target.index = index;
        }
        self.active_tab = self
            .tabs
            .iter()
            .position(|t| active.matches_document_identity(t))
            .expect("active tab retained");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn finishing_restore_keeps_edits_focus_and_pending_session_order(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let root = comparable_document_path(dir.path());
        let a = root.join("a.md");
        let b = root.join("b.md");
        let c = root.join("c.md");
        for path in [&a, &b, &c] {
            fs::write(path, "original").unwrap();
        }
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            let order = vec![a.clone(), b.clone(), c.clone()];
            app.startup_restore = Some(StartupRestore::new(order.clone()));
            app.install_first_restored_tab(b.clone(), RestoredFile::read(&b).unwrap(), true, cx);
            app.install_workspace_root(root.clone(), cx);
            assert_eq!(app.session.open_files, order);
            assert_eq!(app.session.active_file.as_ref(), Some(&b));
            app.active_tab_mut()
                .document
                .set_text("edited during restore");

            // Manually open and close C before its in-flight read returns.
            app.open_in_new_tab(MarkdownDocument::open(&c).unwrap(), cx);
            app.close_tab_confirmed(cx);
            assert_eq!(app.session.open_files, vec![a.clone(), b.clone()]);
            let restore = app.startup_restore.take().unwrap();
            app.install_restored_siblings(
                restore,
                vec![
                    (a.clone(), a.clone(), RestoredFile::read(&a).unwrap()),
                    (c.clone(), c.clone(), RestoredFile::read(&c).unwrap()),
                ],
            );
            assert_eq!(app.tabs.len(), 2);
            assert_eq!(app.tabs[0].path(), Some(a.as_path()));
            assert_eq!(app.active_tab().path(), Some(b.as_path()));
            assert_eq!(app.active_tab().document.text(), "edited during restore");
            assert!(app.active_tab().is_dirty());
        });
    }
}
