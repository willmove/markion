//! Lightweight, bounded, GUI-free HTML, ODT, and EPUB to Markdown importer.
//!
//! Built strictly on Markion's existing workspace dependencies
//! (`markion-html-import`, `zip`, `roxmltree`, `percent-encoding`, `thiserror`)
//! so adding multi-format rich-document import adds zero external crates.

mod archive;
mod epub;
mod html;
mod odt;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use thiserror::Error;

pub const DEFAULT_MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
pub const DEFAULT_MAX_TOTAL_TEXT_BYTES: usize = 32 * 1024 * 1024;
pub const DEFAULT_MAX_CHAPTERS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFormat {
    Html,
    Odt,
    Epub,
}

impl ImportFormat {
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        if ext.eq_ignore_ascii_case("html")
            || ext.eq_ignore_ascii_case("htm")
            || ext.eq_ignore_ascii_case("xhtml")
        {
            Some(Self::Html)
        } else if ext.eq_ignore_ascii_case("odt") {
            Some(Self::Odt)
        } else if ext.eq_ignore_ascii_case("epub") {
            Some(Self::Epub)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocImportLimits {
    pub max_file_bytes: usize,
    pub max_total_text_bytes: usize,
    pub max_chapters: usize,
}

impl Default for DocImportLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            max_total_text_bytes: DEFAULT_MAX_TOTAL_TEXT_BYTES,
            max_chapters: DEFAULT_MAX_CHAPTERS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedDocument {
    pub title: Option<String>,
    pub markdown: String,
}

#[derive(Debug, Error)]
pub enum DocImportError {
    #[error("unsupported document format")]
    UnsupportedFormat,
    #[error("could not read document: {0}")]
    Io(#[from] std::io::Error),
    #[error("document exceeds maximum size of {max_bytes} bytes")]
    SourceTooLarge { max_bytes: usize },
    #[error("document is not valid UTF-8")]
    InvalidUtf8,
    #[error("invalid document archive: {0}")]
    InvalidArchive(String),
    #[error("unsafe archive entry path: {0}")]
    UnsafeArchivePath(String),
    #[error("missing required archive entry: {0}")]
    MissingArchiveEntry(String),
    #[error("invalid XML structure: {0}")]
    InvalidXml(String),
    #[error("import limit exceeded: {0}")]
    LimitExceeded(&'static str),
    #[error("document contains no convertible text")]
    EmptyDocument,
}

pub fn import_document_bytes(
    format: ImportFormat,
    bytes: &[u8],
    limits: DocImportLimits,
) -> Result<ImportedDocument, DocImportError> {
    if bytes.len() > limits.max_file_bytes {
        return Err(DocImportError::SourceTooLarge {
            max_bytes: limits.max_file_bytes,
        });
    }
    match format {
        ImportFormat::Html => html::import_html(bytes, limits),
        ImportFormat::Odt => odt::import_odt(bytes, limits),
        ImportFormat::Epub => epub::import_epub(bytes, limits),
    }
}

pub fn import_document_path(
    path: &Path,
    limits: DocImportLimits,
) -> Result<ImportedDocument, DocImportError> {
    let format = ImportFormat::from_path(path).ok_or(DocImportError::UnsupportedFormat)?;
    let file = File::open(path)?;
    if file.metadata()?.len() > limits.max_file_bytes as u64 {
        return Err(DocImportError::SourceTooLarge {
            max_bytes: limits.max_file_bytes,
        });
    }
    let mut bytes = Vec::new();
    file.take(limits.max_file_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    import_document_bytes(format, &bytes, limits)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;

    fn build_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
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

    #[test]
    fn html_import_extracts_title_and_converts_structure() {
        let html = "\u{feff}<!doctype html><html><head><title>Spec &amp; Guide</title></head>\
            <body><h1>Welcome</h1><p>Hello <strong>Markion</strong> and \
            <a href=\"https://example.com\">links</a>.</p>\
            <ul><li>First</li><li>Second</li></ul></body></html>";

        let doc = import_document_bytes(
            ImportFormat::Html,
            html.as_bytes(),
            DocImportLimits::default(),
        )
        .unwrap();

        assert_eq!(doc.title.as_deref(), Some("Spec & Guide"));
        assert!(doc.markdown.contains("# Welcome"));
        assert!(doc.markdown.contains("**Markion**"));
        assert!(doc.markdown.contains("[links](https://example.com)"));
        assert!(doc.markdown.contains("- First"));
    }

    #[test]
    fn odt_import_converts_headings_styles_lists_links_and_tables() {
        let content_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content
    xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
    xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
    xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
    xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
    xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
    xmlns:xlink="http://www.w3.org/1999/xlink">
  <office:automatic-styles>
    <style:style style:name="T_bold" style:family="text">
      <style:text-properties fo:font-weight="bold"/>
    </style:style>
    <style:style style:name="T_italic" style:family="text">
      <style:text-properties fo:font-style="italic"/>
    </style:style>
    <style:style style:name="T_code" style:family="text">
      <style:text-properties style:font-name="JetBrains Mono"/>
    </style:style>
    <text:list-style style:name="L_num">
      <text:list-level-style-number text:level="1"/>
      <text:list-level-style-bullet text:level="2"/>
    </text:list-style>
  </office:automatic-styles>
  <office:body>
    <office:text>
      <text:h text:outline-level="1">Project Notes</text:h>
      <text:p>Read <text:span text:style-name="T_bold">carefully</text:span>, run <text:span text:style-name="T_code">cargo test</text:span>, visit <text:a xlink:href="https://markion.dev">Markion</text:a>.</text:p>
      <text:list text:style-name="L_num">
        <text:list-item>
          <text:p>Step one</text:p>
          <text:list>
            <text:list-item><text:p><text:span text:style-name="T_italic">Nested detail</text:span></text:p></text:list-item>
          </text:list>
        </text:list-item>
        <text:list-item><text:p>Step two</text:p></text:list-item>
      </text:list>
      <table:table>
        <table:table-header-rows>
          <table:table-row>
            <table:table-cell><text:p>Format</text:p></table:table-cell>
            <table:table-cell><text:p>Status</text:p></table:table-cell>
          </table:table-row>
        </table:table-header-rows>
        <table:table-row>
          <table:table-cell><text:p>ODT</text:p></table:table-cell>
          <table:table-cell><text:p>Ready</text:p></table:table-cell>
        </table:table-row>
      </table:table>
    </office:text>
  </office:body>
</office:document-content>"#;

        let meta_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta
    xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
    xmlns:dc="http://purl.org/dc/elements/1.1/">
  <office:meta><dc:title>Quarterly Spec</dc:title></office:meta>
</office:document-meta>"#;

        let odt = build_zip(&[
            ("mimetype", b"application/vnd.oasis.opendocument.text"),
            ("content.xml", content_xml.as_bytes()),
            ("meta.xml", meta_xml.as_bytes()),
        ]);

        let doc =
            import_document_bytes(ImportFormat::Odt, &odt, DocImportLimits::default()).unwrap();

        assert_eq!(doc.title.as_deref(), Some("Quarterly Spec"));
        assert!(doc.markdown.contains("# Project Notes"));
        assert!(doc.markdown.contains("**carefully**"));
        assert!(doc.markdown.contains("`cargo test`"));
        assert!(doc.markdown.contains("[Markion](https://markion.dev)"));
        assert!(doc.markdown.contains("1. Step one"));
        assert!(doc.markdown.contains("  - *Nested detail*"));
        assert!(doc.markdown.contains("2. Step two"));
        assert!(
            doc.markdown
                .contains("| Format | Status |\n| --- | --- |\n| ODT | Ready |")
        );
    }

    #[test]
    fn epub_import_reads_spine_order_and_percent_encoded_chapters() {
        let container = r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;

        let opf = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Handbook</dc:title>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="Text/Chapter%201.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="Text/chapter2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="nav"/>
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;

        let nav = "<html><body><nav><h1>TOC</h1></nav></body></html>";
        let ch1 = "<html><body><h1>Chapter One</h1><p>Opening paragraph.</p></body></html>";
        let ch2 = "<html><body><h2>Chapter Two</h2><p>Closing paragraph.</p></body></html>";

        let epub = build_zip(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", container.as_bytes()),
            ("OEBPS/content.opf", opf.as_bytes()),
            ("OEBPS/nav.xhtml", nav.as_bytes()),
            ("OEBPS/Text/Chapter 1.xhtml", ch1.as_bytes()),
            ("OEBPS/Text/chapter2.xhtml", ch2.as_bytes()),
        ]);

        let doc =
            import_document_bytes(ImportFormat::Epub, &epub, DocImportLimits::default()).unwrap();

        assert_eq!(doc.title.as_deref(), Some("Handbook"));
        assert!(!doc.markdown.contains("TOC"));
        let ch1_pos = doc.markdown.find("# Chapter One").unwrap();
        let sep_pos = doc.markdown.find("\n\n---\n\n").unwrap();
        let ch2_pos = doc.markdown.find("## Chapter Two").unwrap();
        assert!(ch1_pos < sep_pos && sep_pos < ch2_pos);
    }

    #[test]
    fn archives_reject_path_traversal_corrupt_zip_and_decompression_limits() {
        let traversal = build_zip(&[("../evil.xml", b"<root/>")]);
        assert!(matches!(
            import_document_bytes(ImportFormat::Odt, &traversal, DocImportLimits::default()),
            Err(DocImportError::UnsafeArchivePath(_))
        ));

        assert!(matches!(
            import_document_bytes(ImportFormat::Epub, b"not a zip", DocImportLimits::default()),
            Err(DocImportError::InvalidArchive(_))
        ));

        let big_body = "x".repeat(4096);
        let content_xml = format!(
            "<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\"><office:body><office:text><text:p>{big_body}</text:p></office:text></office:body></office:document-content>"
        );
        let odt = build_zip(&[("content.xml", content_xml.as_bytes())]);
        let tight_limits = DocImportLimits {
            max_file_bytes: 64 * 1024,
            max_total_text_bytes: 512,
            max_chapters: 16,
        };
        assert!(matches!(
            import_document_bytes(ImportFormat::Odt, &odt, tight_limits),
            Err(DocImportError::LimitExceeded(_))
        ));
    }

    #[test]
    fn empty_html_returns_empty_document_error() {
        assert!(matches!(
            import_document_bytes(
                ImportFormat::Html,
                b"<html><head><title>Only Head</title></head><body>   </body></html>",
                DocImportLimits::default()
            ),
            Err(DocImportError::EmptyDocument)
        ));
    }

    #[test]
    fn odt_strips_unsafe_links_and_epub_handles_parent_relative_hrefs() {
        let odt_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content
    xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
    xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
    xmlns:xlink="http://www.w3.org/1999/xlink">
  <office:body><office:text>
    <text:p>Safe <text:a xlink:href="javascript:alert(1)">label</text:a></text:p>
  </office:text></office:body>
</office:document-content>"#;
        let odt = build_zip(&[("content.xml", odt_xml.as_bytes())]);
        let doc =
            import_document_bytes(ImportFormat::Odt, &odt, DocImportLimits::default()).unwrap();
        assert_eq!(doc.markdown, "Safe label");

        let container = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book/opf/content.opf"/></rootfiles></container>"#;
        let opf = r#"<package xmlns="http://www.idpf.org/2007/opf"><manifest><item id="c1" href="../text/ch1.xhtml#top" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
        let ch1 = "<html><body><h1>Nested</h1></body></html>";
        let epub = build_zip(&[
            ("META-INF/container.xml", container.as_bytes()),
            ("book/opf/content.opf", opf.as_bytes()),
            ("book/text/ch1.xhtml", ch1.as_bytes()),
        ]);
        let epub_doc =
            import_document_bytes(ImportFormat::Epub, &epub, DocImportLimits::default()).unwrap();
        assert_eq!(epub_doc.markdown, "# Nested");

        let escaping_opf = r#"<package xmlns="http://www.idpf.org/2007/opf"><manifest><item id="c1" href="../../../etc/passwd" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
        let bad_epub = build_zip(&[
            ("META-INF/container.xml", container.as_bytes()),
            ("book/opf/content.opf", escaping_opf.as_bytes()),
        ]);
        assert!(matches!(
            import_document_bytes(ImportFormat::Epub, &bad_epub, DocImportLimits::default()),
            Err(DocImportError::UnsafeArchivePath(_))
        ));
    }
}
