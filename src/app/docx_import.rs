use super::*;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use markion_docx_import::{
    CancellationToken, DiagnosticCode, DiagnosticSeverity, ImportError, ImportLimits,
    MarkdownChunk, PreparedImport,
};

#[derive(Default)]
pub(super) struct DocxImportCoordinator {
    generation: u64,
    cancellation: Option<CancellationToken>,
    active: bool,
    saving: bool,
}

impl DocxImportCoordinator {
    fn begin(&mut self) -> Option<u64> {
        if self.saving {
            return None;
        }
        self.cancel_worker();
        self.generation = self.generation.wrapping_add(1);
        self.active = true;
        Some(self.generation)
    }

    fn install_worker(&mut self, generation: u64, token: CancellationToken) -> bool {
        if !self.accepts(generation) || self.saving {
            token.cancel();
            return false;
        }
        self.cancellation = Some(token);
        true
    }

    fn accepts(&self, generation: u64) -> bool {
        self.active && self.generation == generation
    }

    fn finish_conversion(&mut self, generation: u64) -> bool {
        if !self.accepts(generation) {
            return false;
        }
        self.cancellation = None;
        true
    }

    fn start_saving(&mut self, generation: u64) -> bool {
        if !self.accepts(generation) || self.saving {
            return false;
        }
        self.cancellation = None;
        self.saving = true;
        true
    }

    fn complete(&mut self, generation: u64) -> bool {
        if !self.accepts(generation) || self.saving {
            return false;
        }
        self.cancellation = None;
        self.active = false;
        true
    }

    fn finish_saving(&mut self, generation: u64) -> bool {
        if self.generation != generation || !self.saving {
            return false;
        }
        self.saving = false;
        true
    }

    fn cancel(&mut self) -> bool {
        if !self.active || self.saving {
            return false;
        }
        self.cancel_worker();
        self.active = false;
        self.generation = self.generation.wrapping_add(1);
        true
    }

    fn cancel_worker(&mut self) -> bool {
        let Some(token) = self.cancellation.take() else {
            return false;
        };
        token.cancel();
        true
    }

    pub(super) fn is_running(&self) -> bool {
        self.active && !self.saving
    }
}

impl Drop for DocxImportCoordinator {
    fn drop(&mut self) {
        self.cancel_worker();
    }
}

enum DocxImportFailure {
    Read(String),
    Convert(ImportError),
}

impl MarkionApp {
    pub(super) fn import_docx(
        &mut self,
        _: &ImportDocx,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_docx_import(window, cx, |window, language| {
            let picker = prompt_for_open_file(
                window,
                language,
                Msg::PromptImportDocx,
                Some((Msg::FileTypeDocx, &["docx"])),
            );
            async move { picker.await.into_iter().collect() }
        });
    }

    pub(super) fn import_dropped_docx(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_docx_import(window, cx, |_, _| std::future::ready(paths));
    }

    fn start_docx_import<F: std::future::Future<Output = Vec<PathBuf>> + 'static>(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        sources: impl FnOnce(&Window, Language) -> F,
    ) {
        self.active_menu = None;
        let Some(generation) = self.docx_import.begin() else {
            self.status = self.tr(Msg::StatusDocxImportSaving).into();
            cx.notify();
            return;
        };
        let sources = sources(window, self.language);
        let window_handle = window.window_handle();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let sources = sources.await;
            if sources.is_empty() {
                let _ = this.update(cx, |app, cx| {
                    if app.docx_import.complete(generation) {
                        app.show_docx_import_canceled(cx);
                    }
                });
                return;
            }

            for source in sources {
                let cancellation = CancellationToken::default();
                let worker_token = cancellation.clone();
                let accepted = this
                    .update(cx, |app, cx| {
                        if !app.docx_import.install_worker(generation, cancellation) {
                            return false;
                        }
                        app.status = app.tr(Msg::StatusDocxImportReading).into();
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !accepted {
                    return;
                }

                let worker_source = source.clone();
                let outcome = cx
                    .background_executor()
                    .spawn(async move { prepare_docx_import(&worker_source, worker_token) })
                    .await;
                let Ok(Ok(review)) = window_handle.update(cx, |_, window, cx| {
                    this.update(cx, |app, cx| {
                        if !app.docx_import.finish_conversion(generation) {
                            return None;
                        }
                        match &outcome {
                            Ok((prepared, markdown)) => Some(app.prompt_docx_import_report(
                                &source,
                                prepared,
                                markdown.is_some(),
                                window,
                                cx,
                            )),
                            Err(error) => {
                                let detail = localized_import_error(app.language, error);
                                app.status = app.trf(Msg::StatusDocxImportFailed, &[&detail]);
                                cx.notify();
                                None
                            }
                        }
                    })
                }) else {
                    return;
                };
                let (Some((answer, accepted_index)), Ok((prepared, markdown))) = (review, outcome)
                else {
                    continue;
                };

                if let Some(markdown) = markdown {
                    drop(prepared);
                    let accept = answer.await == Some(accepted_index);
                    let _ = this.update(cx, |app, cx| {
                        if app.docx_import.accepts(generation) {
                            if accept {
                                app.open_docx_draft(&source, markdown, cx);
                            } else {
                                app.show_docx_import_canceled(cx);
                            }
                        }
                    });
                } else if answer.await == Some(accepted_index) {
                    Self::save_oversized_docx_import(
                        &this,
                        cx,
                        window_handle,
                        generation,
                        &source,
                        prepared,
                    )
                    .await;
                } else {
                    let _ = this.update(cx, |app, cx| {
                        if app.docx_import.accepts(generation) {
                            app.show_docx_import_canceled(cx);
                        }
                    });
                }
            }

            let _ = this.update(cx, |app, cx| {
                if app.docx_import.complete(generation) {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn cancel_docx_import(
        &mut self,
        _: &CancelDocxImport,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.docx_import.cancel() {
            self.show_docx_import_canceled(cx);
        }
    }

    fn show_docx_import_canceled(&mut self, cx: &mut Context<Self>) {
        self.status = self.tr(Msg::StatusDocxImportCanceled).into();
        self.active_menu = None;
        cx.notify();
    }

    fn prompt_docx_import_report(
        &mut self,
        source: &Path,
        prepared: &PreparedImport,
        opens_draft: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (
        impl std::future::Future<Output = Option<usize>> + use<>,
        usize,
    ) {
        let has_content_loss = prepared.has_content_loss();
        let mut detail = docx_import_report(self.language, prepared);
        if !opens_draft {
            detail.push_str("\n\n");
            detail.push_str(self.tr(Msg::DocxImportDraftTooLarge));
        }
        let (buttons, accepted_index) =
            docx_report_buttons(self.language, has_content_loss, opens_draft);
        let source_name = source
            .file_name()
            .unwrap_or(source.as_os_str())
            .to_string_lossy();
        let title = format!("{} — {source_name}", self.tr(Msg::DialogDocxImportTitle));
        let answer = window.prompt(
            if has_content_loss {
                PromptLevel::Warning
            } else {
                PromptLevel::Info
            },
            &title,
            Some(&detail),
            &buttons,
            cx,
        );
        (async move { answer.await.ok() }, accepted_index)
    }

    fn open_docx_draft(&mut self, source: &Path, markdown: String, cx: &mut Context<Self>) {
        let title = source.with_extension("md");
        let title = title_from_path(Some(&title)).to_string();
        let mut tab = self.editor_tab_for_document(MarkdownDocument::recovered(markdown, None));
        tab.draft_title = Some(title.clone());
        self.open_tab_in_new_tab(tab, cx);
        self.schedule_autosave(cx);
        self.status = self.trf(Msg::StatusOpened, &[&title]);
        cx.notify();
    }

    async fn save_oversized_docx_import(
        this: &gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        window_handle: gpui::AnyWindowHandle,
        generation: u64,
        source: &Path,
        prepared: PreparedImport,
    ) {
        let Ok(Ok(Some(picker))) = window_handle.update(cx, |_, window, cx| {
            this.update(cx, |app, cx| {
                if !app.docx_import.accepts(generation) {
                    return None;
                }
                let directory = source
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                    .unwrap_or(&app.workspace_root);
                let stem = source
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("imported");
                let target = SaveTarget::DocxImportMarkdown;
                let picker = prompt_for_save_path(
                    window,
                    directory,
                    &target.suggested_name(stem),
                    app.language,
                    target,
                );
                app.status = app.tr(Msg::StatusChoosingSaveLocation).into();
                cx.notify();
                Some(picker)
            })
        }) else {
            return;
        };
        let Some(destination) = picker.await else {
            let _ = this.update(cx, |app, cx| {
                if app.docx_import.accepts(generation) {
                    app.show_docx_import_canceled(cx);
                }
            });
            return;
        };
        let may_publish = this
            .update(cx, |app, cx| {
                if !app.docx_import.accepts(generation) {
                    return false;
                }
                if find_tab_with_document_path(&app.tabs, &destination).is_some() {
                    let display = destination.display().to_string();
                    app.status = app.trf(Msg::StatusDocxImportDestinationOpen, &[&display]);
                    cx.notify();
                    return false;
                }
                if !app.docx_import.start_saving(generation) {
                    return false;
                }
                app.status = app.tr(Msg::StatusDocxImportSaving).into();
                cx.notify();
                true
            })
            .unwrap_or(false);
        if !may_publish {
            return;
        }
        let outcome = cx
            .background_executor()
            .spawn(async move { markion::publish_docx_import(&prepared, &destination) })
            .await;
        let _ = this.update(cx, |app, cx| {
            if !app.docx_import.finish_saving(generation) {
                return;
            }
            app.status = match outcome {
                Ok(published) => {
                    let display = published.markdown_path.display().to_string();
                    if let Err(error) = app.open_supported_path(
                        published.markdown_path,
                        OpenPathIntent::OpenInNewTab,
                        cx,
                    ) {
                        app.trf(Msg::StatusDocxImportSavedOpenFailed, &[&display, &error])
                    } else if published.retained_paths.is_empty() {
                        app.trf(Msg::StatusSaved, &[&display])
                    } else {
                        let retained = published
                            .retained_paths
                            .iter()
                            .map(|path| path.display().to_string())
                            .collect::<Vec<_>>()
                            .join(", ");
                        app.trf(
                            Msg::StatusDocxImportSavedWithRemnants,
                            &[&display, &retained],
                        )
                    }
                }
                Err(error) => app.trf(Msg::StatusDocxImportFailed, &[&error.to_string()]),
            };
            cx.notify();
        });
    }
}

fn prepare_docx_import(
    source: &Path,
    cancellation: CancellationToken,
) -> Result<(PreparedImport, Option<String>), DocxImportFailure> {
    use io::Read as _;

    let limits = ImportLimits::default();
    let read_error = |error: io::Error| DocxImportFailure::Read(error.to_string());
    let file = fs::File::open(source).map_err(read_error)?;
    if file.metadata().map_err(read_error)?.len() > limits.max_source_bytes as u64 {
        return Err(DocxImportFailure::Convert(ImportError::SourceTooLarge));
    }
    let mut bytes = Vec::new();
    file.take(limits.max_source_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    let prepared = markion_docx_import::import_docx(&bytes, limits, cancellation.clone())
        .map_err(DocxImportFailure::Convert)?;
    let markdown = match render_docx_draft(&prepared, &cancellation) {
        Ok(markdown) => Some(markdown),
        Err(ImportError::LimitExceeded(_)) => None,
        Err(error) => return Err(DocxImportFailure::Convert(error)),
    };
    Ok((prepared, markdown))
}

fn render_docx_draft(
    prepared: &PreparedImport,
    cancellation: &CancellationToken,
) -> Result<String, ImportError> {
    const DATA_PREFIX: &str = "data:image/";
    const BASE64_SUFFIX: &str = ";base64,";

    let assets: HashMap<_, _> = prepared
        .assets
        .iter()
        .map(|asset| (asset.id, asset))
        .collect();
    let limit = prepared.package.limits.max_markdown_bytes;
    let mut output = String::new();
    let check_size = |current: usize, additional: usize| {
        if additional > limit.saturating_sub(current) {
            return Err(ImportError::LimitExceeded("generated Markdown bytes"));
        }
        Ok(())
    };
    for chunk in &prepared.chunks {
        if cancellation.is_cancelled() {
            return Err(ImportError::Cancelled);
        }
        match chunk {
            MarkdownChunk::Text(text) => {
                check_size(output.len(), text.len())?;
                output.push_str(text);
            }
            MarkdownChunk::AssetUrl(id) => {
                let asset = assets
                    .get(id)
                    .ok_or(ImportError::MissingAssetReference(id.0))?;
                let mime_subtype = if asset.extension == "jpg" {
                    "jpeg"
                } else {
                    &asset.extension
                };
                let encoded_len = base64::encoded_len(asset.bytes.len(), true)
                    .ok_or(ImportError::LimitExceeded("generated Markdown bytes"))?;
                let prefix_len = DATA_PREFIX.len() + mime_subtype.len() + BASE64_SUFFIX.len();
                check_size(output.len(), prefix_len.saturating_add(encoded_len))?;
                output.push_str(DATA_PREFIX);
                output.push_str(mime_subtype);
                output.push_str(BASE64_SUFFIX);
                STANDARD.encode_string(&asset.bytes, &mut output);
            }
        }
    }
    Ok(output)
}

fn docx_import_report(language: Language, prepared: &PreparedImport) -> String {
    let mut info = 0usize;
    let mut formatting = 0usize;
    let mut content = 0usize;
    let mut lines = Vec::new();
    for diagnostic in &prepared.diagnostics {
        let severity = match diagnostic.severity {
            DiagnosticSeverity::Info => {
                info += 1;
                Msg::DiagnosticInfo
            }
            DiagnosticSeverity::FormattingLoss => {
                formatting += 1;
                Msg::DiagnosticFormattingLoss
            }
            DiagnosticSeverity::ContentLoss => {
                content += 1;
                Msg::DiagnosticContentLoss
            }
        };
        let mut line = format!(
            "• {}: {}",
            t(language, severity),
            t(language, diagnostic_message(diagnostic.code))
        );
        let location = match (diagnostic.part.as_deref(), diagnostic.location.as_deref()) {
            (Some(part), Some(location)) => Some(format!("{part}; {location}")),
            (Some(part), None) => Some(part.to_owned()),
            (None, Some(location)) => Some(location.to_owned()),
            (None, None) => None,
        };
        if let Some(location) = location {
            line.push_str(" [");
            line.push_str(&location);
            line.push(']');
        }
        if let Some(context) = diagnostic.context.as_deref() {
            let context = context.split_whitespace().collect::<Vec<_>>().join(" ");
            if !context.is_empty() {
                line.push_str(": ");
                line.extend(context.chars().take(120));
            }
        }
        lines.push(line);
    }
    if lines.is_empty() {
        lines.push(format!("• {}", t(language, Msg::DiagnosticInfo)));
    }

    tf(
        language,
        Msg::DialogDocxImportSummary,
        &[
            &prepared.summary.paragraphs.to_string(),
            &prepared.summary.tables.to_string(),
            &prepared.summary.images.to_string(),
            &prepared.summary.footnotes.to_string(),
            &info.to_string(),
            &formatting.to_string(),
            &content.to_string(),
            &lines.join("\n"),
        ],
    )
}

fn docx_report_buttons(
    language: Language,
    has_content_loss: bool,
    opens_draft: bool,
) -> (Vec<PromptButton>, usize) {
    if has_content_loss {
        (
            vec![
                PromptButton::cancel(t(language, Msg::DialogButtonCancel)),
                PromptButton::ok(t(language, Msg::DialogButtonContinueImport)),
            ],
            1,
        )
    } else {
        (
            vec![
                PromptButton::ok(t(
                    language,
                    if opens_draft {
                        Msg::DialogButtonOpenImportedDraft
                    } else {
                        Msg::DialogButtonSaveImport
                    },
                )),
                PromptButton::cancel(t(language, Msg::DialogButtonCancel)),
            ],
            0,
        )
    }
}

const fn diagnostic_message(code: DiagnosticCode) -> Msg {
    match code {
        DiagnosticCode::LayoutNormalized => Msg::DocxDiagLayoutNormalized,
        DiagnosticCode::HeadingDepthReduced => Msg::DocxDiagHeadingDepthReduced,
        DiagnosticCode::NumberingNormalized => Msg::DocxDiagNumberingNormalized,
        DiagnosticCode::UnsafeHyperlink => Msg::DocxDiagUnsafeHyperlink,
        DiagnosticCode::MissingBookmark => Msg::DocxDiagMissingBookmark,
        DiagnosticCode::MergedTableHtml => Msg::DocxDiagMergedTableHtml,
        DiagnosticCode::ComplexTableSimplified => Msg::DocxDiagComplexTableSimplified,
        DiagnosticCode::FloatingImageNormalized => Msg::DocxDiagFloatingImageNormalized,
        DiagnosticCode::MissingImage => Msg::DocxDiagMissingImage,
        DiagnosticCode::UnsupportedImage => Msg::DocxDiagUnsupportedImage,
        DiagnosticCode::UnsupportedEquation => Msg::DocxDiagUnsupportedEquation,
        DiagnosticCode::RevisionsAccepted => Msg::DocxDiagRevisionsAccepted,
        DiagnosticCode::AmbiguousRevision => Msg::DocxDiagAmbiguousRevision,
        DiagnosticCode::UnsupportedContent => Msg::DocxDiagUnsupportedContent,
        DiagnosticCode::ExternalResourceBlocked => Msg::DocxDiagExternalResourceBlocked,
        DiagnosticCode::FieldResultPreserved => Msg::DocxDiagFieldResultPreserved,
    }
}

fn localized_import_error(language: Language, error: &DocxImportFailure) -> String {
    match error {
        DocxImportFailure::Read(detail) => tf(language, Msg::DocxErrorRead, &[detail]),
        DocxImportFailure::Convert(ImportError::SourceTooLarge) => {
            t(language, Msg::DocxErrorSourceTooLarge).to_owned()
        }
        DocxImportFailure::Convert(ImportError::MacroEnabled) => {
            t(language, Msg::DocxErrorMacroEnabled).to_owned()
        }
        DocxImportFailure::Convert(ImportError::Encrypted) => {
            t(language, Msg::DocxErrorEncrypted).to_owned()
        }
        DocxImportFailure::Convert(ImportError::LimitExceeded(_)) => {
            t(language, Msg::DocxErrorLimitExceeded).to_owned()
        }
        DocxImportFailure::Convert(ImportError::DeadlineExceeded) => {
            t(language, Msg::DocxErrorDeadline).to_owned()
        }
        DocxImportFailure::Convert(ImportError::EmptyDocument) => {
            t(language, Msg::DocxErrorEmpty).to_owned()
        }
        DocxImportFailure::Convert(ImportError::Cancelled) => {
            t(language, Msg::StatusDocxImportCanceled).to_owned()
        }
        DocxImportFailure::Convert(
            ImportError::InvalidPackage(_)
            | ImportError::MissingPart(_)
            | ImportError::InvalidRelationship(_)
            | ImportError::InvalidXml { .. }
            | ImportError::MissingAssetReference(_),
        ) => t(language, Msg::DocxErrorInvalidDocument).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use markion_docx_import::{Diagnostic, ImportSummary, PackageStats};

    fn png_data_url() -> String {
        let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
        let mut output = io::Cursor::new(Vec::new());
        image
            .write_to(&mut output, image::ImageFormat::Png)
            .unwrap();
        format!(
            "data:image/png;base64,{}",
            STANDARD.encode(output.into_inner())
        )
    }

    #[gpui::test]
    fn dropped_docx_batch_reviews_each_file_and_opens_an_unsaved_draft(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let skipped = temp.path().join("Skipped.docx");
        let source = temp.path().join("Imported notes.DOCX");
        let ignored_directory = temp.path().join("Directory.docx");
        fs::create_dir(&ignored_directory).unwrap();
        MarkdownDocument::from_text("# Skipped")
            .export_to(&skipped, ExportFormat::Docx)
            .unwrap();
        let png_url = png_data_url();
        MarkdownDocument::from_text(format!("# Imported notes\n\n![Tiny]({png_url})"))
            .export_to(&source, ExportFormat::Docx)
            .unwrap();
        let original = fs::read(&source).unwrap();
        let destination = temp.path().join("Imported notes.md");
        let assets = markion::document_asset_dir(&destination);
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.language = Language::En;
                app.active_tab_mut().document.set_text("Existing edits");
                app.handle_external_drop_paths(
                    &[ignored_directory.clone(), skipped.clone(), source.clone()],
                    window,
                    cx,
                );
            });
        });

        cx.run_until_parked();
        assert!(cx.pending_prompt().unwrap().0.contains("Skipped.docx"));
        cx.simulate_prompt_answer(t(Language::En, Msg::DialogButtonCancel));
        cx.run_until_parked();
        assert!(
            cx.pending_prompt()
                .unwrap()
                .0
                .contains("Imported notes.DOCX")
        );
        cx.simulate_prompt_answer(t(Language::En, Msg::DialogButtonOpenImportedDraft));
        cx.run_until_parked();

        app.update(cx, |app, _| {
            assert_eq!(app.tabs.len(), 2);
            assert_eq!(app.tabs[0].document.text(), "Existing edits");
            assert!(app.tabs[0].is_dirty());
            assert!(!app.docx_import.is_running());
            let draft = app.active_tab_mut();
            assert_eq!(draft.title(), "Imported notes.md");
            assert!(draft.requires_discard_confirmation());
            assert_eq!(draft.path(), None);
            assert!(draft.document.text().contains(&png_url));
            assert!(!destination.exists());
            assert!(!assets.exists());

            draft.document.insert(0, "Edited\n\n");
            draft
                .save_explicitly(|document| document.save_as(&destination))
                .unwrap();
            assert!(!draft.is_dirty());
            assert_eq!(draft.path(), Some(destination.as_path()));
        });
        assert_eq!(fs::read(&source).unwrap(), original);
        let saved = fs::read_to_string(&destination).unwrap();
        assert!(saved.starts_with("Edited\n\n"));
        assert!(saved.contains(&png_url));
        assert!(!assets.exists());
    }

    #[test]
    fn draft_image_expansion_is_bounded_and_can_save_with_sidecar_images() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("With image.docx");
        let png_url = png_data_url();
        MarkdownDocument::from_text(format!("![Tiny]({png_url})"))
            .export_to(&source, ExportFormat::Docx)
            .unwrap();
        let token = CancellationToken::default();
        let (mut prepared, markdown) = prepare_docx_import(&source, token.clone()).ok().unwrap();
        let markdown = markdown.unwrap();
        assert!(markdown.contains(&png_url));
        prepared.package.limits.max_markdown_bytes = markdown.len() - 1;
        assert!(matches!(
            render_docx_draft(&prepared, &token),
            Err(ImportError::LimitExceeded(_))
        ));

        let destination = temp.path().join("notes.md");
        markion::publish_docx_import(&prepared, &destination).unwrap();
        assert!(temp.path().join("notes.assets").is_dir());
        assert!(
            fs::read_to_string(destination)
                .unwrap()
                .contains("notes.assets/")
        );
    }

    #[test]
    fn report_counts_diagnostics_and_localizes_labels() {
        let prepared = PreparedImport {
            chunks: vec![MarkdownChunk::Text("hello".into())],
            assets: Vec::new(),
            diagnostics: vec![Diagnostic {
                code: DiagnosticCode::UnsupportedContent,
                severity: DiagnosticSeverity::ContentLoss,
                part: Some("word/document.xml".into()),
                location: None,
                context: Some("drawing canvas".into()),
            }],
            summary: ImportSummary {
                paragraphs: 1,
                tables: 0,
                images: 0,
                footnotes: 0,
                revisions_accepted: false,
            },
            package: PackageStats {
                entries: 1,
                decompressed_bytes: 1,
                limits: ImportLimits::default(),
            },
        };

        let report = docx_import_report(Language::ZhHans, &prepared);
        assert!(report.contains("可能的内容丢失"));
        assert!(report.contains("已省略不支持的文档内容"));
        assert!(report.contains("drawing canvas"));
    }

    #[test]
    fn coordinator_cancels_previous_worker_and_rejects_stale_results() {
        let mut coordinator = DocxImportCoordinator::default();
        let first_generation = coordinator.begin().unwrap();
        let first_token = CancellationToken::default();
        assert!(coordinator.install_worker(first_generation, first_token.clone()));
        let second_generation = coordinator.begin().unwrap();
        assert!(first_token.is_cancelled());
        assert!(!coordinator.finish_conversion(first_generation));
        let second_token = CancellationToken::default();
        assert!(coordinator.install_worker(second_generation, second_token));
        assert!(coordinator.finish_conversion(second_generation));
        assert!(coordinator.is_running());
        assert!(coordinator.complete(second_generation));
        assert!(!coordinator.is_running());
    }

    #[test]
    fn dropping_coordinator_cancels_worker() {
        let token = CancellationToken::default();
        {
            let mut coordinator = DocxImportCoordinator::default();
            let generation = coordinator.begin().unwrap();
            assert!(coordinator.install_worker(generation, token.clone()));
        }
        assert!(token.is_cancelled());
    }

    #[test]
    fn coordinator_cancels_review_and_picker_states_but_not_publication() {
        let mut coordinator = DocxImportCoordinator::default();
        let review_generation = coordinator.begin().unwrap();
        assert!(coordinator.is_running());
        assert!(coordinator.cancel());
        assert!(!coordinator.accepts(review_generation));

        let saving_generation = coordinator.begin().unwrap();
        assert!(coordinator.start_saving(saving_generation));
        assert!(!coordinator.is_running());
        assert!(!coordinator.cancel());
        assert!(coordinator.begin().is_none());
        assert!(coordinator.finish_saving(saving_generation));
        assert!(coordinator.begin().is_some());
    }

    #[test]
    fn fatal_import_categories_are_localized() {
        assert_eq!(
            localized_import_error(
                Language::ZhHans,
                &DocxImportFailure::Convert(ImportError::MacroEnabled)
            ),
            "不支持启用宏的 Word 文档"
        );
        assert_eq!(
            localized_import_error(
                Language::De,
                &DocxImportFailure::Convert(ImportError::Encrypted)
            ),
            "Verschlüsselte Word-Dokumente werden nicht unterstützt"
        );
    }

    #[test]
    fn content_loss_report_requires_non_default_continue_action() {
        let (buttons, accepted) = docx_report_buttons(Language::En, true, true);
        assert!(matches!(buttons[0], PromptButton::Cancel(_)));
        assert!(matches!(buttons[1], PromptButton::Ok(_)));
        assert_eq!(accepted, 1);

        let (buttons, accepted) = docx_report_buttons(Language::En, false, true);
        assert!(matches!(&buttons[0], PromptButton::Ok(label) if label == "Open as Draft"));
        assert_eq!(accepted, 0);

        let (buttons, accepted) = docx_report_buttons(Language::En, false, false);
        assert!(matches!(&buttons[0], PromptButton::Ok(label) if label == "Save as Markdown"));
        assert_eq!(accepted, 0);
    }
}
