use std::io::{Cursor, Read};

use percent_encoding::percent_decode_str;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::DocImportError;

const MAX_ARCHIVE_ENTRIES: usize = 16_384;

pub(crate) fn open_validated_archive(
    bytes: &[u8],
) -> Result<ZipArchive<Cursor<&[u8]>>, DocImportError> {
    let archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| DocImportError::InvalidArchive(error.to_string()))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(DocImportError::LimitExceeded("archive entry count"));
    }
    for name in archive.file_names() {
        validate_archive_entry_path(name)?;
    }
    Ok(archive)
}

pub(crate) fn validate_archive_entry_path(raw: &str) -> Result<String, DocImportError> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(DocImportError::UnsafeArchivePath(raw.to_owned()));
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(DocImportError::UnsafeArchivePath(raw.to_owned()));
    }
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(DocImportError::UnsafeArchivePath(raw.to_owned()));
    }

    let mut normalized = Vec::new();
    for segment in raw.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err(DocImportError::UnsafeArchivePath(raw.to_owned()));
        }
        normalized.push(segment);
    }
    if normalized.is_empty() {
        return Err(DocImportError::UnsafeArchivePath(raw.to_owned()));
    }
    Ok(normalized.join("/"))
}

pub(crate) fn resolve_relative_archive_path(
    base_file: &str,
    href: &str,
) -> Result<String, DocImportError> {
    let without_fragment = href.split(['#', '?']).next().unwrap_or("");
    let decoded = percent_decode_str(without_fragment)
        .decode_utf8()
        .map_err(|_| DocImportError::UnsafeArchivePath(href.to_owned()))?;
    let trimmed = decoded.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(DocImportError::UnsafeArchivePath(href.to_owned()));
    }
    if trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return Err(DocImportError::UnsafeArchivePath(href.to_owned()));
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(DocImportError::UnsafeArchivePath(href.to_owned()));
    }

    let mut stack: Vec<&str> = base_file
        .rsplit_once('/')
        .map(|(dir, _)| dir.split('/').filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();

    for segment in trimmed.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            if stack.pop().is_none() {
                return Err(DocImportError::UnsafeArchivePath(href.to_owned()));
            }
            continue;
        }
        stack.push(segment);
    }

    if stack.is_empty() {
        return Err(DocImportError::UnsafeArchivePath(href.to_owned()));
    }
    Ok(stack.join("/"))
}

pub(crate) fn read_archive_entry_utf8(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut usize,
) -> Result<String, DocImportError> {
    let normalized = validate_archive_entry_path(name)?;
    let entry = match archive.by_name(&normalized) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => {
            return Err(DocImportError::MissingArchiveEntry(normalized));
        }
        Err(error) => return Err(DocImportError::InvalidArchive(error.to_string())),
    };

    if entry.size() > *budget as u64 {
        return Err(DocImportError::LimitExceeded("decompressed text bytes"));
    }

    let limit = (*budget as u64).saturating_add(1);
    let mut raw = Vec::new();
    entry
        .take(limit)
        .read_to_end(&mut raw)
        .map_err(|error| DocImportError::InvalidArchive(error.to_string()))?;

    if raw.len() > *budget {
        return Err(DocImportError::LimitExceeded("decompressed text bytes"));
    }
    *budget -= raw.len();

    let text = String::from_utf8(raw).map_err(|_| DocImportError::InvalidUtf8)?;
    Ok(strip_utf8_bom(&text).to_owned())
}

pub(crate) fn read_optional_archive_entry_utf8(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut usize,
) -> Result<Option<String>, DocImportError> {
    match read_archive_entry_utf8(archive, name, budget) {
        Ok(content) => Ok(Some(content)),
        Err(DocImportError::MissingArchiveEntry(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

pub(crate) fn strip_utf8_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

pub(crate) fn attr_local<'a>(node: roxmltree::Node<'a, 'a>, local_name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|attr| attr.name() == local_name)
        .map(|attr| attr.value())
}
