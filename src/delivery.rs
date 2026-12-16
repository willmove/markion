//! On-demand checks for a single, immutable delivery snapshot.
use std::{collections::HashMap, fs, io, path::Path};

use crate::{
    MarkdownDocument, parse::markdown_options, storage::resources::resolve_local_reference,
};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    HeadingGap,
    LargeTable,
    MissingImage,
    RemoteImage,
    InvalidImage,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub risk: Risk,
    pub offset: usize,
    pub detail: String,
}

#[derive(Default, Debug)]
pub struct Review {
    pub headings: usize,
    pub images: usize,
    pub equations: usize,
    pub notes: usize,
    pub diagrams: usize,
    pub tables: usize,
    pub findings: Vec<Finding>,
}

fn image_risk(document: &MarkdownDocument, url: &str) -> Option<Risk> {
    if url.starts_with("http://") || url.starts_with("https://") {
        return Some(Risk::RemoteImage);
    }
    // Keep a bounded inspection budget. Never open special files during review.
    if !url.starts_with("data:") {
        let path = document
            .path()
            .and_then(Path::parent)
            .and_then(|dir| resolve_local_reference(dir, url));
        let Some(meta) = path
            .and_then(|p| fs::metadata(p).ok())
            .filter(|m| m.is_file())
        else {
            return Some(Risk::MissingImage);
        };
        if meta.len() > 32 * 1024 * 1024 {
            return Some(Risk::InvalidImage);
        }
    }
    let base = document.path().and_then(Path::parent).map(Path::to_owned);
    let Some(bytes) = crate::export::resolve_image_bytes(url, &base, &HashMap::new()) else {
        return Some(Risk::InvalidImage);
    };
    crate::export::normalize_embedded_image(&bytes)
        .is_none()
        .then_some(Risk::InvalidImage)
}

pub fn inspect(document: &MarkdownDocument) -> Review {
    let mut review = Review::default();
    let (body, base) = document.body_text_and_offset();
    let mut prior = 0;
    for (event, span) in Parser::new_ext(body, markdown_options()).into_offset_iter() {
        let offset = base + span.start;
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let level = level as usize;
                if level > prior + 1 {
                    review.findings.push(Finding {
                        risk: Risk::HeadingGap,
                        offset,
                        detail: format!("H{level}"),
                    });
                }
                prior = level;
                review.headings += 1;
            }
            Event::Start(Tag::Table(columns)) => {
                review.tables += 1;
                let rows = body[span].lines().count().saturating_sub(1);
                if columns.len() >= 6 || rows >= 25 {
                    review.findings.push(Finding {
                        risk: Risk::LargeTable,
                        offset,
                        detail: format!("{} × {rows}", columns.len()),
                    });
                }
            }
            Event::InlineMath(_) | Event::DisplayMath(_) => review.equations += 1,
            Event::Start(Tag::FootnoteDefinition(_)) => review.notes += 1,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                match info.split_whitespace().next() {
                    Some("mermaid") => review.diagrams += 1,
                    Some("math" | "latex" | "tex") => review.equations += 1,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let mut checked = HashMap::new();
    for image in document.image_occurrence_scan().occurrences {
        review.images += 1;
        let url = image.semantic_url;
        if let Some(risk) = *checked
            .entry(url.clone())
            .or_insert_with(|| image_risk(document, &url))
        {
            review.findings.push(Finding {
                risk,
                offset: image.full_range.start,
                detail: short_label(&url),
            });
        }
    }
    review.findings.sort_by_key(|f| f.offset);
    review
}

/// Do not show embedded payloads, URL tokens or control characters in prompts.
pub fn short_label(url: &str) -> String {
    if url.starts_with("data:") {
        return "data:…".to_owned();
    }
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
    name.chars()
        .filter(|ch| !ch.is_control())
        .take(60)
        .collect()
}

pub(crate) fn check_destination(document: &MarkdownDocument, path: &Path) -> io::Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    if !meta.is_file()
        || meta.permissions().readonly()
        || document.path().is_some_and(|source| {
            source == path
                || dunce::canonicalize(source)
                    .is_ok_and(|s| dunce::canonicalize(path).is_ok_and(|p| p == s))
        })
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExportFormat, ExportPreferences};
    #[test]
    fn delivery_checks_structural_offsets_without_mutating_markdown() {
        let source = "---\ntitle: Example\n---\n# 一\n\n### Gap\n\n![失效](lost.png) ![img](https://host/p.png?secret)\n\n$x$ [^a]\n\n[^a]: Note\n\n```mermaid\ngraph TD\nA-->B\n```\n\n|a|b|c|d|e|f|\n|-|-|-|-|-|-|\n|1|2|3|4|5|6|\n";
        let doc = MarkdownDocument::from_text(source);
        let r = inspect(&doc);
        assert_eq!(
            (
                r.headings,
                r.equations,
                r.notes,
                r.diagrams,
                r.images,
                r.tables
            ),
            (2, 1, 1, 1, 2, 1)
        );
        assert_eq!(
            r.findings.iter().map(|f| f.risk).collect::<Vec<_>>(),
            [
                Risk::HeadingGap,
                Risk::MissingImage,
                Risk::RemoteImage,
                Risk::LargeTable
            ]
        );
        assert_eq!(r.findings[0].offset, source.find("###").unwrap());
        assert_eq!(r.findings[1].offset, source.find("![").unwrap());
        assert_eq!(r.findings[2].detail, "p.png");
        assert_eq!(doc.text(), source);
    }

    #[test]
    fn delivery_refuses_source_and_read_only_destinations_then_retries() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("article.md");
        fs::write(&source, "# Hello\r\n").unwrap();
        let mut doc = MarkdownDocument::open(&source).unwrap();
        doc.insert(0, "unsaved\n");
        for format in [ExportFormat::Docx, ExportFormat::Pdf] {
            let run = |path: &Path| {
                doc.export_to_with(path, format, &ExportPreferences::default(), &HashMap::new())
            };
            assert!(run(&source).is_err());
            let path = tmp.path().join("blocked");
            fs::write(&path, b"previous").unwrap();
            let old = fs::metadata(&path).unwrap().permissions();
            let mut ro = old.clone();
            ro.set_readonly(true);
            fs::set_permissions(&path, ro).unwrap();
            assert!(run(&path).is_err());
            assert_eq!(fs::read(&path).unwrap(), b"previous");
            fs::set_permissions(&path, old).unwrap();
            run(&path).unwrap();
            assert!(
                fs::read(&path)
                    .unwrap()
                    .starts_with(if format == ExportFormat::Pdf {
                        b"%PDF"
                    } else {
                        b"PK"
                    })
            );
        }
        assert_eq!(fs::read(&source).unwrap(), b"# Hello\r\n");
        assert!(doc.is_dirty());
    }
}
