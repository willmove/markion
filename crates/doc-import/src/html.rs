use crate::archive::strip_utf8_bom;
use crate::{DocImportError, DocImportLimits, ImportedDocument};

pub(crate) fn import_html(
    bytes: &[u8],
    limits: DocImportLimits,
) -> Result<ImportedDocument, DocImportError> {
    let raw = std::str::from_utf8(bytes).map_err(|_| DocImportError::InvalidUtf8)?;
    let html = strip_utf8_bom(raw);
    let title = extract_html_title(html);
    let markdown = markion_html_import::html_to_markdown(html);
    let markdown = markdown.trim().to_owned();
    if markdown.is_empty() {
        return Err(DocImportError::EmptyDocument);
    }
    if markdown.len() > limits.max_total_text_bytes {
        return Err(DocImportError::LimitExceeded("generated Markdown bytes"));
    }
    Ok(ImportedDocument { title, markdown })
}

fn extract_html_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = lower.find("<title")?;
    let after_open = html.get(open..)?;
    let tag_end = after_open.find('>')?;
    let rest = after_open.get(tag_end + 1..)?;
    let rest_lower = rest.to_ascii_lowercase();
    let close = rest_lower.find("</title>")?;
    let raw_title = rest.get(..close)?.trim();
    if raw_title.is_empty() {
        return None;
    }
    let decoded = decode_basic_entities(raw_title);
    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    (!collapsed.is_empty()).then_some(collapsed)
}

fn decode_basic_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
}
