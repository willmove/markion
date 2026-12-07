use std::collections::HashMap;

use roxmltree::{Document, ParsingOptions};

use crate::archive::{
    attr_local, open_validated_archive, read_archive_entry_utf8, resolve_relative_archive_path,
};
use crate::{DocImportError, DocImportLimits, ImportedDocument};

struct ManifestItem {
    href: String,
    media_type: String,
    is_nav: bool,
}

pub(crate) fn import_epub(
    bytes: &[u8],
    limits: DocImportLimits,
) -> Result<ImportedDocument, DocImportError> {
    let mut archive = open_validated_archive(bytes)?;
    let mut budget = limits.max_total_text_bytes;

    let container_xml =
        read_archive_entry_utf8(&mut archive, "META-INF/container.xml", &mut budget)?;
    let opf_path = parse_container_opf_path(&container_xml)?;

    let opf_xml = read_archive_entry_utf8(&mut archive, &opf_path, &mut budget)?;
    let (title, manifest, spine) = parse_opf(&opf_xml)?;

    if spine.len() > limits.max_chapters {
        return Err(DocImportError::LimitExceeded("EPUB chapters"));
    }

    let has_non_nav_chapter = spine.iter().any(|item_ref| {
        manifest
            .get(&item_ref.idref)
            .is_some_and(|item| is_html_manifest_item(item) && !item.is_nav && item_ref.linear)
    });

    let mut chapters = Vec::new();
    let mut total_markdown_bytes = 0usize;

    for item_ref in &spine {
        let Some(item) = manifest.get(&item_ref.idref) else {
            continue;
        };
        if !is_html_manifest_item(item) {
            continue;
        }
        if has_non_nav_chapter && (item.is_nav || !item_ref.linear) {
            continue;
        }

        let chapter_path = resolve_relative_archive_path(&opf_path, &item.href)?;
        let chapter_html = read_archive_entry_utf8(&mut archive, &chapter_path, &mut budget)?;
        let converted = markion_html_import::html_to_markdown(&chapter_html);
        let trimmed = converted.trim();
        if trimmed.is_empty() {
            continue;
        }
        total_markdown_bytes = total_markdown_bytes.saturating_add(trimmed.len() + 7);
        if total_markdown_bytes > limits.max_total_text_bytes {
            return Err(DocImportError::LimitExceeded("generated Markdown bytes"));
        }
        chapters.push(trimmed.to_owned());
    }

    if chapters.is_empty() {
        return Err(DocImportError::EmptyDocument);
    }

    let markdown = chapters.join("\n\n---\n\n");
    Ok(ImportedDocument { title, markdown })
}

struct SpineRef {
    idref: String,
    linear: bool,
}

fn parse_container_opf_path(container_xml: &str) -> Result<String, DocImportError> {
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(container_xml, options)
        .map_err(|error| DocImportError::InvalidXml(error.to_string()))?;

    doc.descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "rootfile")
        .and_then(|node| attr_local(node, "full-path"))
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| DocImportError::InvalidXml("missing rootfile full-path".into()))
}

fn parse_opf(
    opf_xml: &str,
) -> Result<(Option<String>, HashMap<String, ManifestItem>, Vec<SpineRef>), DocImportError> {
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(opf_xml, options)
        .map_err(|error| DocImportError::InvalidXml(error.to_string()))?;

    let mut title = None;
    let mut manifest = HashMap::new();
    let mut spine = Vec::new();

    for node in doc.descendants().filter(|node| node.is_element()) {
        match node.tag_name().name() {
            "title" if title.is_none() => {
                if let Some(text) = node.text().map(str::trim).filter(|text| !text.is_empty()) {
                    title = Some(text.to_owned());
                }
            }
            "item" => {
                let (Some(id), Some(href)) = (attr_local(node, "id"), attr_local(node, "href"))
                else {
                    continue;
                };
                let media_type = attr_local(node, "media-type")
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                let is_nav = attr_local(node, "properties")
                    .is_some_and(|props| props.split_whitespace().any(|prop| prop == "nav"));
                manifest.insert(
                    id.to_owned(),
                    ManifestItem {
                        href: href.to_owned(),
                        media_type,
                        is_nav,
                    },
                );
            }
            "itemref" => {
                let Some(idref) = attr_local(node, "idref") else {
                    continue;
                };
                let linear = attr_local(node, "linear")
                    .map(|value| !value.eq_ignore_ascii_case("no"))
                    .unwrap_or(true);
                spine.push(SpineRef {
                    idref: idref.to_owned(),
                    linear,
                });
            }
            _ => {}
        }
    }

    Ok((title, manifest, spine))
}

fn is_html_manifest_item(item: &ManifestItem) -> bool {
    if matches!(
        item.media_type.as_str(),
        "application/xhtml+xml" | "text/html" | "application/html+xml"
    ) {
        return true;
    }
    if item.media_type.is_empty() {
        let lower = item.href.to_ascii_lowercase();
        return lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm");
    }
    false
}
