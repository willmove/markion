use super::*;

pub(super) trait BrowserLauncher: Send + Sync {
    fn open(&self, url: &str) -> io::Result<()>;
}

pub(super) struct DefaultBrowserLauncher;

impl BrowserLauncher for DefaultBrowserLauncher {
    fn open(&self, url: &str) -> io::Result<()> {
        #[cfg(target_os = "windows")]
        let mut command = {
            let mut command = Command::new("rundll32.exe");
            command.args(["url.dll,FileProtocolHandler", url]);
            command
        };
        #[cfg(target_os = "macos")]
        let mut command = {
            let mut command = Command::new("open");
            command.arg(url);
            command
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        let mut command = {
            let mut command = Command::new("xdg-open");
            command.arg(url);
            command
        };
        command.spawn().map(|_| ())
    }
}

fn publishing_sheet(
    doc: &MarkdownDocument,
    snapshot: &wechat_workspace::PublishingSnapshot,
    l: Language,
) -> delivery::Sheet {
    use markion::i18n::delivery::{Label::*, label};
    let d = |key| label(l, key);
    let state = if snapshot.includes_unsaved {
        d(Dirty)
    } else {
        t(l, Msg::StatusSavedLocally)
    };
    let captured =
        time::OffsetDateTime::from_unix_timestamp((snapshot.captured_at_ms / 1000) as i64)
            .ok()
            .and_then(|ts| {
                ts.format(&time::format_description::well_known::Rfc3339)
                    .ok()
            })
            .unwrap_or_default();
    let mut local: HashMap<&str, &str> = snapshot
        .resources
        .iter()
        .map(|r| (r.authored_url(), d(Local)))
        .collect();
    for url in &snapshot.unresolved_local_images {
        local.insert(url, d(Missing));
    }
    let locations = doc
        .image_occurrence_scan()
        .occurrences
        .into_iter()
        .filter_map(|image| {
            let description = local.get(image.semantic_url.as_str())?;
            let name = markion::delivery::short_label(&image.semantic_url);
            Some((image.full_range.start, format!("{description} · {name}")))
        })
        .collect::<Vec<_>>();
    delivery::Sheet {
        title: "MarkNice".to_owned(),
        summary: format!(
            "{} · {captured}\n{state}\n{}\n{} · {}",
            d(Snapshot),
            d(Session),
            d(Local),
            locations.len()
        ),
        locations,
    }
}

impl MarkionApp {
    pub(super) fn publish_wechat(
        &mut self,
        _: &PublishWechat,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_application_menu();
        if !self.active_tab().is_document() || self.active_tab().marked_range.is_some() {
            return;
        }
        let doc = self.active_tab().document.clone();
        let language = self.language;
        cx.spawn_in(w, async move |this, cx| {
            let (doc, snapshot, sheet) = cx
                .background_spawn(async move {
                    let snapshot = build_publishing_snapshot(&doc, language.code());
                    let sheet = publishing_sheet(&doc, &snapshot, language);
                    (doc, snapshot, sheet)
                })
                .await;
            let _ = this.update_in(cx, |app, w, cx| {
                app.review_snapshot(doc, sheet, w, cx, move |app, _, _, cx| {
                    app.launch_reviewed_workspace(snapshot, cx)
                });
            });
        })
        .detach();
    }

    fn launch_reviewed_workspace(
        &mut self,
        snapshot: wechat_workspace::PublishingSnapshot,
        cx: &mut Context<Self>,
    ) {
        let service = match self.publishing_service.clone() {
            Some(service) => service,
            None => {
                let service = wechat_workspace::discover_workspace_assets()
                    .map_err(|error| error.to_string())
                    .and_then(|root| {
                        wechat_workspace::WorkspaceService::new(
                            wechat_workspace::WorkspaceConfig::new(root),
                        )
                        .map_err(|error| error.to_string())
                    });
                match service {
                    Ok(service) => {
                        self.publishing_service = Some(service.clone());
                        service
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, "publishing workspace setup failed");
                        self.status = self.trf(Msg::StatusPublishSetupFailed, &[&error]);
                        self.active_menu = None;
                        cx.notify();
                        return;
                    }
                }
            }
        };

        let task_service = service.clone();
        let launch_task = network::runtime_handle()
            .spawn(async move { task_service.create_session(snapshot).await });
        self.status = self.tr(Msg::StatusPublishingOpening).into();
        self.active_menu = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let outcome = launch_task.await;
            let _ = this.update(cx, |app, cx| {
                match outcome {
                    Ok(Ok(launch)) => match app.browser_launcher.open(launch.url()) {
                        Ok(()) => {
                            app.status = app.tr(Msg::StatusPublishingOpened).into();
                        }
                        Err(error) => {
                            service.revoke(&launch);
                            tracing::warn!(error = %error, "default browser dispatch failed");
                            app.status =
                                app.trf(Msg::StatusPublishLaunchFailed, &[&error.to_string()]);
                        }
                    },
                    Ok(Err(error)) => {
                        tracing::warn!(error = %error, "publishing workspace startup failed");
                        app.status = app.trf(Msg::StatusPublishSetupFailed, &[&error.to_string()]);
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, "publishing workspace task failed");
                        app.status = app.trf(Msg::StatusPublishSetupFailed, &[&error.to_string()]);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn organize_local_images(
        &mut self,
        _: &OrganizeLocalImages,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        let Some(document_path) = self.active_tab().document.path().map(Path::to_path_buf) else {
            self.status = self.tr(Msg::StatusOrganizeRequiresSave).into();
            cx.notify();
            return;
        };
        let references = self.active_tab().document.publishing_image_references();
        let candidates = organize_candidates(&document_path, &references);
        if candidates.is_empty() {
            self.status = self.tr(Msg::StatusOrganizeNothingToDo).into();
            cx.notify();
            return;
        }

        let count = candidates.len().to_string();
        let detail = self.trf(Msg::DialogOrganizeImagesDetail, &[&count]);
        let answer = window.prompt(
            PromptLevel::Info,
            self.tr(Msg::DialogOrganizeImagesTitle),
            Some(&detail),
            &[
                PromptButton::ok(self.tr(Msg::DialogButtonOrganize)),
                PromptButton::cancel(self.tr(Msg::DialogButtonCancel)),
            ],
            cx,
        );
        self.status = self.tr(Msg::StatusOrganizeWaitingConfirm).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let confirmed = matches!(answer.await, Ok(0));
            let _ = this.update(cx, |app, cx| {
                if confirmed {
                    let candidate_urls: HashSet<_> = candidates
                        .iter()
                        .map(|candidate| candidate.authored_url.as_str())
                        .collect();
                    let occurrences = app
                        .active_tab()
                        .document
                        .image_occurrence_scan()
                        .occurrences
                        .into_iter()
                        .filter(|occurrence| {
                            candidate_urls.contains(occurrence.semantic_url.as_str())
                        })
                        .map(|occurrence| occurrence.id)
                        .collect();
                    app.start_existing_image_operation(
                        markion::ImagePlanSelection::Occurrences(occurrences),
                        markion::ImageOperationKind::OrganizeDocumentImages,
                        cx,
                    );
                } else {
                    app.status = app.tr(Msg::StatusOrganizeCanceled).into();
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Applies a confirmed organize plan: copies each candidate into the
    /// document's asset directory through the standard import path, rewrites
    /// the referencing destinations as one undoable edit, and reports the
    /// outcome. Candidates that fail to copy are left untouched. Separated
    /// from the prompt flow so tests can drive it directly.
    #[cfg(test)]
    pub(super) fn apply_organize_candidates(
        &mut self,
        document_path: &Path,
        candidates: &[OrganizeCandidate],
        cx: &mut Context<Self>,
    ) {
        let mut staged = Vec::new();
        let mut failed = 0usize;
        for candidate in candidates {
            match markion::stage_image_file(
                document_path,
                &self.image_preferences.directory,
                &candidate.source_path,
            ) {
                Ok(publication) => staged.push((candidate, publication)),
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        source = %candidate.source_path.display(),
                        "organize staging failed"
                    );
                    failed += 1;
                }
            }
        }
        if staged.is_empty() {
            self.status = self.trf(Msg::StatusOrganizePartial, &["0", &failed.to_string()]);
            cx.notify();
            return;
        }
        if self.active_tab().document.path() != Some(document_path) {
            self.status = self.trf(
                Msg::StatusOrganizePartial,
                &["0", &(failed + staged.len()).to_string()],
            );
            cx.notify();
            return;
        }
        let _admission = match self.git_operations.try_write(document_path) {
            Ok(admission) => admission,
            Err(error) => {
                self.status = self.git_admission_message(document_path, &error);
                cx.notify();
                return;
            }
        };
        let mut replacements = Vec::new();
        for (candidate, publication) in staged {
            match markion::publish_staged_image(&publication, document_path) {
                Ok(imported) => {
                    replacements.push((candidate.authored_url.clone(), imported.relative_url));
                }
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        source = %candidate.source_path.display(),
                        "organize copy failed"
                    );
                    failed += 1;
                }
            }
        }
        let organized = if replacements.is_empty() {
            0
        } else {
            self.active_tab_mut().finish_undo_capture();
            let snapshot = self.snapshot();
            let tab = self.active_tab_mut();
            let rewritten = tab.document.rewrite_image_destinations(&replacements);
            if rewritten > 0 {
                self.commit_undo_snapshot(snapshot);
                self.after_document_changed(cx);
            }
            rewritten
        };
        self.status = if failed > 0 {
            self.trf(
                Msg::StatusOrganizePartial,
                &[&organized.to_string(), &failed.to_string()],
            )
        } else {
            self.trf(Msg::StatusOrganizeCompleted, &[&organized.to_string()])
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeBrowserLauncher {
        urls: Mutex<Vec<String>>,
        failure: Option<io::ErrorKind>,
    }

    impl BrowserLauncher for FakeBrowserLauncher {
        fn open(&self, url: &str) -> io::Result<()> {
            if let Some(kind) = self.failure {
                return Err(io::Error::new(kind, "scripted browser failure"));
            }
            self.urls.lock().unwrap().push(url.to_owned());
            Ok(())
        }
    }

    #[test]
    fn browser_launcher_is_injectable_and_reports_dispatch_failure() {
        let success = FakeBrowserLauncher::default();
        success.open("http://127.0.0.1:1/#claim=secret").unwrap();
        assert_eq!(success.urls.lock().unwrap().len(), 1);

        let failure = FakeBrowserLauncher {
            failure: Some(io::ErrorKind::NotFound),
            ..Default::default()
        };
        assert_eq!(
            failure.open("http://127.0.0.1:1/").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
