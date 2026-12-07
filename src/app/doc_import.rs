use super::*;

use markion_doc_import::{DocImportError, DocImportLimits};

const IMPORTABLE_DOC_EXTENSIONS: &[&str] = &["html", "htm", "xhtml", "odt", "epub"];

impl MarkionApp {
    pub(super) fn import_document(
        &mut self,
        _: &ImportDocument,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        let picker = prompt_for_open_file(
            window,
            self.language,
            Msg::PromptImportDocument,
            Some((Msg::FileTypeImportableDocument, IMPORTABLE_DOC_EXTENSIONS)),
        );
        cx.notify();
        self.start_document_import(cx, async move { picker.await.into_iter().collect() });
    }

    pub(super) fn import_dropped_documents(
        &mut self,
        paths: Vec<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        self.start_document_import(cx, std::future::ready(paths));
    }

    fn start_document_import<F: std::future::Future<Output = Vec<PathBuf>> + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        sources: F,
    ) {
        cx.spawn(async move |this, cx| {
            let sources = sources.await;
            if sources.is_empty() {
                return;
            }

            for source in sources {
                let _ = this.update(cx, |app, cx| {
                    app.status = app.tr(Msg::StatusDocImportReading).into();
                    cx.notify();
                });

                let worker_source = source.clone();
                let outcome = cx
                    .background_executor()
                    .spawn(async move {
                        markion_doc_import::import_document_path(
                            &worker_source,
                            DocImportLimits::default(),
                        )
                    })
                    .await;

                let _ = this.update(cx, |app, cx| match outcome {
                    Ok(imported) => {
                        app.open_imported_markdown_draft(&source, imported.markdown, cx);
                    }
                    Err(DocImportError::EmptyDocument) => {
                        app.status = app.tr(Msg::StatusDocImportEmpty).into();
                        cx.notify();
                    }
                    Err(error) => {
                        let detail = error.to_string();
                        app.status = app.trf(Msg::StatusDocImportFailed, &[&detail]);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    fn open_imported_markdown_draft(
        &mut self,
        source: &Path,
        markdown: String,
        cx: &mut Context<Self>,
    ) {
        let title_path = source.with_extension("md");
        let title = title_from_path(Some(&title_path)).to_string();
        let mut tab = self.editor_tab_for_document(MarkdownDocument::recovered(markdown, None));
        tab.draft_title = Some(title.clone());
        self.open_tab_in_new_tab(tab, cx);
        self.schedule_autosave(cx);
        self.status = self.trf(Msg::StatusOpened, &[&title]);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::{CompressionMethod, ZipWriter};

    fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let options = FileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, data) in entries {
                writer.start_file(*name, options).unwrap();
                writer.write_all(data).unwrap();
            }
            writer.finish().unwrap();
        }
        cursor.into_inner()
    }

    #[gpui::test]
    fn importing_html_odt_and_epub_opens_markdown_drafts_without_touching_existing_tabs(
        cx: &mut TestAppContext,
    ) {
        let temp = tempfile::tempdir().unwrap();
        let html_path = temp.path().join("article.html");
        fs::write(
            &html_path,
            "<html><body><h1>Article</h1><p>Body text.</p></body></html>",
        )
        .unwrap();

        let odt_path = temp.path().join("memo.odt");
        let odt_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content
    xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
    xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0">
  <office:body><office:text>
    <text:h text:outline-level="1">Memo</text:h>
    <text:p>ODT body.</text:p>
  </office:text></office:body>
</office:document-content>"#;
        fs::write(&odt_path, zip_bytes(&[("content.xml", odt_xml.as_bytes())])).unwrap();

        let epub_path = temp.path().join("book.epub");
        let container = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#;
        let opf = r#"<package xmlns="http://www.idpf.org/2007/opf"><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
        let ch1 = "<html><body><h1>Book Chapter</h1><p>EPUB body.</p></body></html>";
        fs::write(
            &epub_path,
            zip_bytes(&[
                ("META-INF/container.xml", container.as_bytes()),
                ("OEBPS/content.opf", opf.as_bytes()),
                ("OEBPS/ch1.xhtml", ch1.as_bytes()),
            ]),
        )
        .unwrap();

        let corrupt_odt = temp.path().join("broken.odt");
        fs::write(&corrupt_odt, b"not a zip archive").unwrap();

        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        cx.update(|_, cx| {
            app.update(cx, |app, cx| {
                app.language = Language::En;
                app.active_tab_mut().document.set_text("Original note");
                app.import_dropped_documents(
                    vec![html_path.clone(), odt_path.clone(), epub_path.clone()],
                    cx,
                );
            });
        });

        cx.run_until_parked();

        app.update(cx, |app, _| {
            assert_eq!(app.tabs.len(), 4);
            assert_eq!(app.tabs[0].document.text(), "Original note");
            assert_eq!(app.tabs[1].title(), "article.md");
            assert_eq!(app.tabs[1].path(), None);
            assert!(app.tabs[1].document.text().contains("# Article"));
            assert_eq!(app.tabs[2].title(), "memo.md");
            assert!(app.tabs[2].document.text().contains("# Memo"));
            assert_eq!(app.tabs[3].title(), "book.md");
            assert!(app.tabs[3].document.text().contains("# Book Chapter"));
        });

        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.handle_external_drop_paths(&[corrupt_odt.clone()], window, cx);
            });
        });

        cx.run_until_parked();

        app.update(cx, |app, _| {
            assert_eq!(app.tabs.len(), 4);
            assert!(app.status.contains("Import failed"));
        });
    }

    #[test]
    fn external_drop_routes_odt_and_epub_to_import_while_html_opens_as_code() {
        assert_eq!(
            classify_external_drop_path(Path::new("/tmp/notes.odt")),
            ExternalDropIntent::ImportDocument
        );
        assert_eq!(
            classify_external_drop_path(Path::new("/tmp/book.EPUB")),
            ExternalDropIntent::ImportDocument
        );
        assert_eq!(
            classify_external_drop_path(Path::new("/tmp/index.html")),
            ExternalDropIntent::OpenDocument
        );
        assert_eq!(
            classify_external_drop_path(Path::new("/tmp/diagram.mmd")),
            ExternalDropIntent::OpenDocument
        );
    }
}
