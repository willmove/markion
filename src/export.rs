//! Document exporters: PDF, DOCX (with a hand-written deflate-compressed ZIP
//! container), and PNG/JPEG snapshots that re-render the layout IR through
//! `markion-pdf` (real fonts, CJK-aware shaping, headings/code/tables).
//!
//! PDF and DOCX follow the persisted backend preference: `pandoc` runs the
//! export engine absorbed from Typune (a pandoc subprocess wrapper,
//! `crates/export`) with the hand-written implementations below as the
//! fallback when pandoc is unavailable or fails; `builtin` (the default)
//! writes through the hand-written implementations directly, so export never
//! requires external tools.

mod word;
mod word_diagram;
use crate::i18n::WordLabel;

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

use markion_pdf::{
    Block as PdfBlock, Cell as PdfCell, ImageData as PdfImageData, InlineImage as PdfInlineImage,
    ListMarker, PdfDocument, PdfMetadata, PdfOptions, Rgb, Run as PdfRun, Style as PdfStyle,
};
use typune_export::{DocxExporter, ExportError, ExportOptions, Exporter, PdfExporter};
use typune_markdown::{MathRenderOptions, MathRenderer, Parser};

use crate::MarkdownDocument;
use crate::escape::escape_xml_text;
use crate::highlight::highlight_code;
use crate::i18n::Msg;
use crate::math::tex_to_omml;
use crate::model::{
    AlertKind, DocxExportOptions, DocxImagePolicy, DocxPageSize, EngineFailureCategory,
    ExportBackend, ExportPreferences, HighlightKind, InlineSpan, InlineStyle, PdfExportOptions,
    PdfPageSize, PreviewBlock, RichText, TableAlignment,
};
use crate::parse::{HtmlPreviewPart, HtmlTableGrid, html_preview_parts};

/// Maps an engine error to the failure category disclosed on the status bar
/// when the built-in writer takes over.
fn engine_failure_category(err: &ExportError) -> EngineFailureCategory {
    match err {
        ExportError::ToolNotFound(_) => EngineFailureCategory::BinaryMissing,
        _ => EngineFailureCategory::ConversionError,
    }
}

/// Runs a Typune exporter over the raw Markdown source. On any failure
/// (pandoc missing, conversion error) the failure category is returned so
/// callers can fall back to the built-in writers and disclose the category.
fn engine_export(
    source: &str,
    exporter: &dyn Exporter,
    options: &ExportOptions,
    prepare: impl FnOnce(&mut [typune_markdown::Block]),
) -> Result<Vec<u8>, EngineFailureCategory> {
    let mut document = Parser::default().parse(source).map_err(|err| {
        tracing::warn!(error = %err, "engine parser failed; using built-in exporter");
        EngineFailureCategory::ConversionError
    })?;
    prepare(&mut document.blocks);
    exporter.export(&document, options).map_err(|err| {
        let category = engine_failure_category(&err);
        tracing::info!(
            error = %err,
            format = %exporter.supported_format(),
            "export engine unavailable; using built-in exporter"
        );
        category
    })
}

pub(crate) fn engine_pdf(
    source: &str,
    settings: &ExportPreferences,
    document_dir: Option<&Path>,
) -> Result<Vec<u8>, EngineFailureCategory> {
    let exporter = match settings
        .pandoc_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        Some(path) => PdfExporter::with_pandoc_path(PathBuf::from(path)),
        None => PdfExporter::new(),
    }
    .with_pdf_engine(&settings.pdf_engine)
    .with_mainfont(settings.pdf_mainfont.as_deref())
    .with_cjk_font(settings.pdf_cjk_font.as_deref());
    let options = ExportOptions {
        page_size: match settings.pdf.page_size {
            PdfPageSize::A4 => typune_export::PageSize::A4,
            PdfPageSize::Letter => typune_export::PageSize::Letter,
            PdfPageSize::Legal => typune_export::PageSize::Legal,
        },
        toc: settings.pdf.toc,
        resource_path: document_dir.map(Path::to_path_buf),
        ..ExportOptions::default()
    };
    engine_export(source, &exporter, &options, |_| {})
}

// --- Built-in PDF IR builder -------------------------------------------------

#[derive(Clone, Copy)]
enum LayoutTarget {
    Pdf,
    Snapshot,
}

/// Builds the `markion_pdf` layout IR from the cached preview blocks.
///
/// Mirrors `render_docx_document_xml`: walks `preview_blocks_shared()` once,
/// resolves images against `base_dir` and the prefetched `remote_images`
/// map, converts every `PreviewBlock` variant into the corresponding
/// `PdfBlock`, and collects footnote bodies into `PdfDocument::footnotes`
/// so inline references can resolve to 1-based ids.
pub fn build_pdf_ir(
    document: &MarkdownDocument,
    options: &PdfExportOptions,
    base_dir: Option<&Path>,
    remote_images: &HashMap<String, Vec<u8>>,
) -> PdfDocument {
    build_layout_ir(
        document,
        options,
        base_dir,
        remote_images,
        LayoutTarget::Pdf,
    )
}

fn build_layout_ir(
    document: &MarkdownDocument,
    options: &PdfExportOptions,
    base_dir: Option<&Path>,
    remote_images: &HashMap<String, Vec<u8>>,
    target: LayoutTarget,
) -> PdfDocument {
    let metadata = document.front_matter().ok().flatten();
    let title = metadata
        .as_ref()
        .and_then(|metadata| metadata.title.as_deref())
        .or_else(|| {
            document
                .path()
                .and_then(Path::file_stem)
                .and_then(|stem| stem.to_str())
        })
        .map(str::to_string);
    let author = metadata
        .as_ref()
        .and_then(|metadata| metadata.author.as_deref())
        .map(str::to_string);
    let date = metadata
        .as_ref()
        .and_then(|metadata| metadata.date.as_deref())
        .map(str::to_string);

    let (page_width_mm, page_height_mm) = options.page_size.dimensions_mm();
    let pdf_options = PdfOptions {
        page_width_mm,
        page_height_mm,
        margin_mm: options.margin_mm as f32,
        toc: options.toc,
        page_numbers: options.page_numbers,
    };

    let blocks = document.preview_blocks_shared();
    let base_dir = base_dir.map(Path::to_path_buf);

    // Collect footnote definition labels in document order so in-text
    // superscript references can map to 1-based ids.
    let mut footnote_labels: Vec<String> = Vec::new();
    for block in blocks.iter() {
        if let PreviewBlock::FootnoteDefinition { label, .. } = block {
            footnote_labels.push(label.clone());
        }
    }

    let mut pdf_blocks: Vec<PdfBlock> = Vec::new();
    let mut footnotes: Vec<Vec<PdfRun>> = Vec::new();
    for block in blocks.iter() {
        match block {
            PreviewBlock::FootnoteDefinition { text, .. } => {
                footnotes.push(pdf_runs(text, &footnote_labels));
            }
            other => {
                pdf_blocks.extend(pdf_blocks_from_preview_block(
                    other,
                    &base_dir,
                    &footnote_labels,
                    remote_images,
                    target,
                ));
            }
        }
    }

    PdfDocument {
        metadata: PdfMetadata {
            title,
            author,
            date,
        },
        options: pdf_options,
        blocks: pdf_blocks,
        footnotes,
    }
}

fn pdf_blocks_from_preview_block(
    block: &PreviewBlock,
    base_dir: &Option<PathBuf>,
    footnotes: &[String],
    remote_images: &HashMap<String, Vec<u8>>,
    target: LayoutTarget,
) -> Vec<PdfBlock> {
    match block {
        PreviewBlock::Html { html, .. } => {
            pdf_html_blocks(html, base_dir, footnotes, remote_images)
        }
        _ => pdf_single_block(block, base_dir, footnotes, remote_images, target)
            .into_iter()
            .collect(),
    }
}

fn pdf_single_block(
    block: &PreviewBlock,
    base_dir: &Option<PathBuf>,
    footnotes: &[String],
    remote_images: &HashMap<String, Vec<u8>>,
    target: LayoutTarget,
) -> Option<PdfBlock> {
    match block {
        PreviewBlock::Heading { level, text, .. } => Some(PdfBlock::Heading {
            level: *level,
            content: pdf_runs(text, footnotes),
        }),
        PreviewBlock::Paragraph { text, .. } | PreviewBlock::DefinitionDetail { text, .. } => {
            Some(PdfBlock::Paragraph {
                content: pdf_runs(text, footnotes),
            })
        }
        PreviewBlock::DefinitionTerm { text, .. } => Some(PdfBlock::Paragraph {
            content: pdf_runs(&text.emboldened(), footnotes),
        }),
        PreviewBlock::ListItem {
            level,
            ordered,
            index,
            checked,
            text,
            ..
        } => {
            let indent_level = (*level).saturating_sub(1).min(u8::MAX as usize) as u8;
            let marker = match checked {
                Some(done) => ListMarker::Task { checked: *done },
                None if *ordered => ListMarker::Number(index.unwrap_or(1)),
                None => ListMarker::Bullet,
            };
            Some(PdfBlock::ListItem {
                indent_level,
                marker,
                content: pdf_runs(text, footnotes),
            })
        }
        PreviewBlock::BlockQuote {
            children,
            alert,
            alert_title,
            ..
        } => {
            let children: Vec<PdfBlock> = children
                .iter()
                .flat_map(|child| {
                    pdf_blocks_from_preview_block(child, base_dir, footnotes, remote_images, target)
                })
                .collect();
            if let Some(kind) = alert {
                Some(PdfBlock::Alert {
                    kind: pdf_alert_kind(*kind),
                    title: alert_title.clone(),
                    children,
                })
            } else {
                Some(PdfBlock::Quote { children })
            }
        }
        PreviewBlock::CodeBlock { language, code, .. } => {
            if let LayoutTarget::Pdf = target
                && let Some(diagram) = export_diagram(language.as_deref(), code)
                && let Some(size) = diagram.intrinsic_size()
            {
                return Some(PdfBlock::Image {
                    data: PdfImageData::Svg(diagram.into_svg()),
                    alt: "Mermaid".into(),
                    width_px: size.width.round().max(1.0) as u32,
                    height_px: size.height.round().max(1.0) as u32,
                });
            }
            Some(PdfBlock::CodeBlock {
                language: language.clone(),
                lines: pdf_code_lines(code, language.as_deref()),
            })
        }
        PreviewBlock::MathBlock {
            latex, authored, ..
        } => Some(pdf_math_block(latex, authored)),
        PreviewBlock::Image { alt, url, .. } => pdf_image_block(alt, url, base_dir, remote_images)
            .or_else(|| Some(pdf_image_fallback_block(alt, url))),
        PreviewBlock::Rule { .. } => Some(PdfBlock::Rule),
        PreviewBlock::Table {
            rows, alignments, ..
        } => pdf_table_block(rows, alignments, footnotes),
        PreviewBlock::FootnoteDefinition { .. } | PreviewBlock::TableOfContents { .. } => None,
        PreviewBlock::Html { .. } => {
            unreachable!("Html blocks are handled by pdf_blocks_from_preview_block")
        }
    }
}

fn pdf_html_blocks(
    html: &str,
    base_dir: &Option<PathBuf>,
    footnotes: &[String],
    remote_images: &HashMap<String, Vec<u8>>,
) -> Vec<PdfBlock> {
    let mut blocks = Vec::new();
    for part in html_preview_parts(html) {
        match part {
            HtmlPreviewPart::Text { text, .. } => {
                if !text.is_empty() {
                    blocks.push(PdfBlock::Paragraph {
                        content: pdf_runs(&text, footnotes),
                    });
                }
            }
            HtmlPreviewPart::Image { alt, url, .. } => {
                if let Some(block) = pdf_image_block(&alt, &url, base_dir, remote_images) {
                    blocks.push(block);
                } else {
                    blocks.push(pdf_image_fallback_block(&alt, &url));
                }
            }
            HtmlPreviewPart::Table { grid } => {
                if let Some(block) = pdf_html_table_block(&grid, footnotes) {
                    blocks.push(block);
                }
            }
        }
    }
    blocks
}

fn pdf_image_fallback_block(alt: &str, url: &str) -> PdfBlock {
    let label = if alt.is_empty() { "Image" } else { alt };
    PdfBlock::Paragraph {
        content: vec![PdfRun {
            text: format!("{label}: {url}"),
            ..PdfRun::default()
        }],
    }
}

fn pdf_table_block(
    rows: &[Vec<RichText>],
    alignments: &[TableAlignment],
    footnotes: &[String],
) -> Option<PdfBlock> {
    if rows.is_empty() {
        return None;
    }
    let mut row_iter = rows.iter();
    let header = row_iter
        .next()?
        .iter()
        .map(|cell| PdfCell {
            content: pdf_runs(cell, footnotes),
        })
        .collect();
    let body_rows = row_iter
        .map(|row| {
            row.iter()
                .map(|cell| PdfCell {
                    content: pdf_runs(cell, footnotes),
                })
                .collect()
        })
        .collect();
    Some(PdfBlock::Table {
        header,
        rows: body_rows,
        alignments: alignments.iter().map(pdf_alignment).collect(),
    })
}

fn pdf_html_table_block(grid: &HtmlTableGrid, footnotes: &[String]) -> Option<PdfBlock> {
    if grid.rows.is_empty() {
        return None;
    }
    let columns = grid.columns.max(1);
    let mut row_iter = grid.rows.iter();
    let first_row = row_iter.next().unwrap();
    let first_is_header = first_row.iter().any(|cell| cell.is_header);
    let (header, rows) = if first_is_header {
        let header = first_row
            .iter()
            .map(|cell| PdfCell {
                content: pdf_runs(&cell.content, footnotes),
            })
            .collect();
        let rows = row_iter
            .map(|row| {
                row.iter()
                    .map(|cell| PdfCell {
                        content: pdf_runs(&cell.content, footnotes),
                    })
                    .collect()
            })
            .collect();
        (header, rows)
    } else {
        let header = vec![PdfCell::default(); columns];
        let mut rows: Vec<Vec<PdfCell>> = vec![
            first_row
                .iter()
                .map(|cell| PdfCell {
                    content: pdf_runs(&cell.content, footnotes),
                })
                .collect(),
        ];
        rows.extend(row_iter.map(|row| {
            row.iter()
                .map(|cell| PdfCell {
                    content: pdf_runs(&cell.content, footnotes),
                })
                .collect()
        }));
        (header, rows)
    };
    Some(PdfBlock::Table {
        header,
        rows,
        alignments: vec![markion_pdf::Alignment::Left; columns],
    })
}

fn pdf_alignment(alignment: &TableAlignment) -> markion_pdf::Alignment {
    match alignment {
        TableAlignment::Left => markion_pdf::Alignment::Left,
        TableAlignment::Center => markion_pdf::Alignment::Center,
        TableAlignment::Right => markion_pdf::Alignment::Right,
        TableAlignment::Default => markion_pdf::Alignment::Left,
    }
}

fn pdf_alert_kind(kind: AlertKind) -> markion_pdf::AlertKind {
    match kind {
        AlertKind::Note => markion_pdf::AlertKind::Note,
        AlertKind::Tip => markion_pdf::AlertKind::Tip,
        AlertKind::Important => markion_pdf::AlertKind::Important,
        AlertKind::Warning => markion_pdf::AlertKind::Warning,
        AlertKind::Caution => markion_pdf::AlertKind::Caution,
    }
}

fn pdf_runs(rich: &RichText, footnotes: &[String]) -> Vec<PdfRun> {
    if rich.spans.is_empty() {
        if rich.text.is_empty() {
            return Vec::new();
        }
        return vec![PdfRun {
            text: rich.text.clone(),
            ..PdfRun::default()
        }];
    }
    rich.spans
        .iter()
        .filter_map(|span| pdf_run(span, footnotes))
        .collect()
}

fn pdf_run(span: &InlineSpan, footnotes: &[String]) -> Option<PdfRun> {
    if let Some(math) = &span.math {
        return Some(pdf_inline_math(math, span.link.as_deref()));
    }
    if let Some(image) = &span.image {
        let label = if image.alt.is_empty() {
            image.url.clone()
        } else {
            image.alt.clone()
        };
        return Some(PdfRun {
            text: label,
            ..PdfRun::default()
        });
    }
    if span.text.is_empty() {
        return None;
    }
    if span.style.superscript {
        if let Some(id) = footnote_id(&span.text, footnotes) {
            return Some(PdfRun {
                text: span.text.clone(),
                style: PdfStyle {
                    superscript: true,
                    ..PdfStyle::default()
                },
                footnote: Some(id),
                ..PdfRun::default()
            });
        }
    }
    Some(PdfRun {
        text: span.text.clone(),
        style: pdf_style(&span.style),
        link: span.link.clone(),
        ..PdfRun::default()
    })
}

fn footnote_id(label: &str, footnotes: &[String]) -> Option<u32> {
    footnotes
        .iter()
        .position(|known| known == label)
        .map(|index| index as u32 + 1)
}

fn pdf_style(style: &InlineStyle) -> PdfStyle {
    PdfStyle {
        bold: style.bold,
        italic: style.italic,
        strikethrough: style.strikethrough,
        highlight: style.highlight,
        superscript: style.superscript,
        subscript: style.subscript,
        code: style.code,
        color: None,
    }
}

fn pdf_code_lines(code: &str, language: Option<&str>) -> Vec<Vec<PdfRun>> {
    let highlighted = highlight_code(code, language);
    highlighted
        .into_iter()
        .map(|line| {
            line.into_iter()
                .map(|span| PdfRun {
                    text: span.text,
                    style: PdfStyle {
                        code: true,
                        color: pdf_highlight_color(span.kind),
                        ..PdfStyle::default()
                    },
                    ..PdfRun::default()
                })
                .collect()
        })
        .collect()
}

fn pdf_highlight_color(kind: HighlightKind) -> Option<Rgb> {
    // Light-theme palette so exported code stays readable on white paper.
    match kind {
        HighlightKind::Plain => None,
        HighlightKind::Keyword => Some(Rgb(0xcf, 0x22, 0x2e)),
        HighlightKind::String => Some(Rgb(0x0f, 0x76, 0x2b)),
        HighlightKind::Command | HighlightKind::Number => Some(Rgb(0x09, 0x55, 0xa5)),
        HighlightKind::Comment => Some(Rgb(0x6e, 0x77, 0x80)),
        HighlightKind::Type => Some(Rgb(0x00, 0x70, 0x90)),
    }
}

fn pdf_inline_math(math: &crate::model::MathSource, link: Option<&str>) -> PdfRun {
    match MathRenderer::new().render_inline(&math.latex) {
        Ok(rendered) => PdfRun {
            text: String::new(),
            link: link.map(str::to_string),
            inline_image: Some(PdfInlineImage {
                data: PdfImageData::Svg(rendered.svg),
                width_px: rendered.dimensions.width,
                height_px: rendered.dimensions.height,
                ascent_px: rendered.ascent,
                alt: math.authored.clone(),
            }),
            ..PdfRun::default()
        },
        Err(_) => PdfRun {
            text: math.authored.clone(),
            style: PdfStyle {
                code: true,
                ..PdfStyle::default()
            },
            link: link.map(str::to_string),
            ..PdfRun::default()
        },
    }
}

fn pdf_math_block(latex: &str, authored: &str) -> PdfBlock {
    match MathRenderer::new().render_block(latex) {
        Ok(rendered) => {
            let width_px = rendered.dimensions.width.round() as u32;
            let height_px = rendered.dimensions.height.round() as u32;
            PdfBlock::Image {
                data: PdfImageData::Svg(rendered.svg),
                alt: authored.to_string(),
                width_px,
                height_px,
            }
        }
        Err(_) => PdfBlock::CodeBlock {
            language: Some("latex".to_string()),
            lines: vec![vec![PdfRun {
                text: authored.to_string(),
                style: PdfStyle {
                    code: true,
                    ..PdfStyle::default()
                },
                ..PdfRun::default()
            }]],
        },
    }
}

fn pdf_image_block(
    alt: &str,
    url: &str,
    base_dir: &Option<PathBuf>,
    remote_images: &HashMap<String, Vec<u8>>,
) -> Option<PdfBlock> {
    let bytes = resolve_image_bytes(url, base_dir, remote_images)?;
    let (data, width_px, height_px) = match normalize_embedded_image(&bytes)? {
        EmbeddableImage::Png {
            bytes,
            width_px,
            height_px,
        } => (PdfImageData::Png(bytes), width_px, height_px),
        EmbeddableImage::Jpeg {
            bytes,
            width_px,
            height_px,
        } => (PdfImageData::Jpeg(bytes), width_px, height_px),
        EmbeddableImage::Svg(svg) => {
            let (w, h) = svg_dimensions(&svg).unwrap_or((300, 100));
            (PdfImageData::Svg(svg), w, h)
        }
    };
    Some(PdfBlock::Image {
        data,
        alt: alt.to_string(),
        width_px,
        height_px,
    })
}

/// Resolves an image URL to raw bytes for either built-in writer: remote
/// (`http(s)`) URLs resolve from the prefetched map (a missing entry means
/// the fetch failed, so the caller keeps the text fallback), `data:` URIs
/// decode inline with no network access, and anything else reads a local
/// file against the document directory.
pub(crate) fn resolve_image_bytes(
    url: &str,
    base_dir: &Option<PathBuf>,
    remote_images: &HashMap<String, Vec<u8>>,
) -> Option<Vec<u8>> {
    if url.starts_with("http://") || url.starts_with("https://") {
        return remote_images.get(url).cloned();
    }
    if url.starts_with("data:") {
        return decode_data_url_bytes(url);
    }
    let path = crate::storage::resources::resolve_local_reference(base_dir.as_deref()?, url)?;
    fs::read(path).ok()
}

/// An image payload reduced to one of the embeddable forms shared by the
/// built-in DOCX and PDF writers.
pub(crate) enum EmbeddableImage {
    Png {
        bytes: Vec<u8>,
        width_px: u32,
        height_px: u32,
    },
    Jpeg {
        bytes: Vec<u8>,
        width_px: u32,
        height_px: u32,
    },
    /// Vector markup; consumers either embed it natively (the PDF writer) or
    /// rasterize it (the DOCX writer).
    Svg(String),
}

/// Populates missing generic font family bindings (`sans-serif`, `serif`,
/// `monospace`) when `fontdb`'s platform defaults (for example, `FreeSans` on
/// Linux) are not installed. Preserves any generic family that already
/// resolves to a loaded face.
pub fn configure_generic_font_families(db: &mut usvg::fontdb::Database) {
    let has_family = |db: &usvg::fontdb::Database, family: usvg::fontdb::Family<'_>| {
        db.query(&usvg::fontdb::Query {
            families: &[family],
            ..usvg::fontdb::Query::default()
        })
        .is_some()
    };
    let pick_installed = |db: &usvg::fontdb::Database, candidates: &[&str]| -> Option<String> {
        for &name in candidates {
            if has_family(db, usvg::fontdb::Family::Name(name)) {
                return Some(name.to_owned());
            }
        }
        db.faces()
            .find_map(|face| face.families.first().map(|(name, _)| name.clone()))
    };

    if !has_family(db, usvg::fontdb::Family::SansSerif)
        && let Some(family) = pick_installed(
            db,
            &[
                "Source Han Sans SC",
                "Noto Sans CJK SC",
                "思源黑体",
                "PingFang SC",
                "Microsoft YaHei",
                "Noto Sans",
                "DejaVu Sans",
                "Liberation Sans",
                "WenQuanYi Micro Hei",
                "WenQuanYi Zen Hei",
                "Ubuntu",
                "Helvetica",
                "Arial",
                "Segoe UI",
            ],
        )
    {
        db.set_sans_serif_family(family);
    }

    if !has_family(db, usvg::fontdb::Family::Serif)
        && let Some(family) = pick_installed(
            db,
            &[
                "Source Han Serif SC",
                "Noto Serif CJK SC",
                "Noto Serif",
                "DejaVu Serif",
                "Liberation Serif",
                "Times New Roman",
                "Georgia",
            ],
        )
    {
        db.set_serif_family(family);
    }

    if !has_family(db, usvg::fontdb::Family::Monospace)
        && let Some(family) = pick_installed(
            db,
            &[
                "DejaVu Sans Mono",
                "Noto Sans Mono",
                "Noto Mono",
                "Liberation Mono",
                "Ubuntu Mono",
                "SF Mono",
                "Consolas",
                "Courier New",
            ],
        )
    {
        db.set_monospace_family(family);
    }
}

/// System-font database shared across diagram, preview SVG, and export SVG
/// rasterization — usvg drops `<text>` nodes when no fonts or generic families
/// match, which would strip labels from vector illustrations.
static EXPORT_FONT_DB: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    configure_generic_font_families(&mut db);
    Arc::new(db)
});

/// Returns the shared process-wide system font database with resolved generic
/// family fallbacks.
pub fn system_fontdb() -> Arc<usvg::fontdb::Database> {
    EXPORT_FONT_DB.clone()
}

/// Supersampling factor for export-time SVG rasterization (DOCX embedding):
/// the raster doubles in resolution while the reported size stays natural.
const EXPORT_SVG_SUPERSAMPLE: f32 = 2.0;
/// Long-edge cap for SVG rasters so pathological vectors cannot exhaust
/// memory during export.
const EXPORT_SVG_MAX_EDGE: u32 = 4096;

/// Normalizes a resolved image payload for embedding: PNG/JPEG pass through
/// with sniffed dimensions, SVG payloads (detected and validated by content)
/// pass through as vector text, and every other decodable raster family
/// (GIF, WebP, …) is decoded and re-encoded as in-memory PNG. `None`
/// (undecodable input) keeps the caller's text fallback.
pub(crate) fn normalize_embedded_image(bytes: &[u8]) -> Option<EmbeddableImage> {
    if let Some((kind, width_px, height_px)) = docx_image_dimensions(bytes) {
        let bytes = bytes.to_vec();
        return Some(match kind {
            DocxImageKind::Png => EmbeddableImage::Png {
                bytes,
                width_px,
                height_px,
            },
            DocxImageKind::Jpeg => EmbeddableImage::Jpeg {
                bytes,
                width_px,
                height_px,
            },
        });
    }
    if looks_like_svg_bytes(bytes)
        && let Ok(svg) = std::str::from_utf8(bytes)
        && usvg::Tree::from_str(svg, &usvg::Options::default()).is_ok()
    {
        return Some(EmbeddableImage::Svg(svg.to_string()));
    }
    let decoded = image::load_from_memory(bytes).ok()?;
    let width_px = decoded.width();
    let height_px = decoded.height();
    let mut png = Vec::new();
    decoded
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    Some(EmbeddableImage::Png {
        bytes: png,
        width_px,
        height_px,
    })
}

/// Cheap leading-bytes heuristic for SVG payloads, mirroring the preview
/// loader's detector but scanning a wider prefix (remote SVGs commonly
/// carry an XML prolog before the root element).
fn looks_like_svg_bytes(bytes: &[u8]) -> bool {
    bytes
        .windows(4)
        .take(512)
        .any(|window| window == b"<svg" || window == b"<SVG")
}

/// Rasterizes one SVG payload to PNG bytes plus its natural pixel size. The
/// raster is supersampled (and capped) for crispness; the returned size is
/// the SVG's intrinsic size, so callers embed at natural dimensions.
fn rasterize_svg_png(svg: &str) -> Option<(Vec<u8>, u32, u32)> {
    rasterize_svg_png_at(svg, EXPORT_SVG_SUPERSAMPLE)
}

fn rasterize_svg_png_at(svg: &str, supersample: f32) -> Option<(Vec<u8>, u32, u32)> {
    let options = usvg::Options {
        fontdb: EXPORT_FONT_DB.clone(),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_str(svg, &options).ok()?;
    let size = tree.size();
    let width = size.width().ceil().max(1.0) as u32;
    let height = size.height().ceil().max(1.0) as u32;
    let max_edge = EXPORT_SVG_MAX_EDGE as f32 * EXPORT_SVG_SUPERSAMPLE;
    let raster_scale = supersample.min(max_edge / width.max(height) as f32);
    let raster_width = ((width as f32) * raster_scale).ceil().max(1.0) as u32;
    let raster_height = ((height as f32) * raster_scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(raster_width, raster_height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(raster_scale, raster_scale),
        &mut pixmap.as_mut(),
    );
    let buffer = image::RgbaImage::from_raw(raster_width, raster_height, pixmap.take())?;
    let mut png = Vec::new();
    buffer
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    Some((png, width, height))
}

fn svg_dimensions(svg: &str) -> Option<(u32, u32)> {
    let start = svg.find("<svg").or_else(|| svg.find("<SVG"))?;
    let tag_end = svg[start..].find('>')? + start;
    let tag = &svg[start..=tag_end];
    let lower = tag.to_ascii_lowercase();

    if let (Some(width), Some(height)) = (
        extract_svg_attr(&lower, "width").and_then(|v| parse_svg_length(&v)),
        extract_svg_attr(&lower, "height").and_then(|v| parse_svg_length(&v)),
    ) {
        if width > 0.0 && height > 0.0 {
            return Some((width as u32, height as u32));
        }
    }

    if let Some(viewbox) = extract_svg_attr(&lower, "viewbox") {
        let parts: Vec<&str> = viewbox.split_whitespace().collect();
        if parts.len() >= 4 {
            let w: f32 = parts[2].parse().ok()?;
            let h: f32 = parts[3].parse().ok()?;
            if w > 0.0 && h > 0.0 {
                return Some((w as u32, h as u32));
            }
        }
    }

    Some((300, 100))
}

fn extract_svg_attr(tag_lower: &str, name: &str) -> Option<String> {
    let prefix = format!("{}=\"", name);
    let start = tag_lower.find(&prefix)? + prefix.len();
    let end = tag_lower[start..].find('"')?;
    Some(tag_lower[start..start + end].to_string())
}

fn parse_svg_length(value: &str) -> Option<f32> {
    let value = value.trim();
    let numeric: String = value
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    numeric.parse().ok().filter(|v: &f32| *v > 0.0)
}

/// Bundled pandoc reference document used to style engine-produced DOCX files.
/// Packaged builds carry `assets/` next to the binary (`packager.toml`
/// `resources`); development builds resolve the repository copy via the
/// compile-time manifest dir.
fn bundled_reference_doc_path() -> Option<PathBuf> {
    crate::paths::bundled_resource_path("assets/templates/reference.docx")
}

/// Reference document for the DOCX engine: the configured path when it names
/// an existing file, otherwise the bundled default when resolvable.
fn resolve_reference_doc(configured: Option<&str>) -> Option<PathBuf> {
    if let Some(path) = configured.map(str::trim).filter(|path| !path.is_empty()) {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
        tracing::warn!(
            path = %path.display(),
            "configured export.reference_doc not found; using the bundled template"
        );
    }
    bundled_reference_doc_path()
}

pub(crate) fn engine_docx(
    source: &str,
    settings: &ExportPreferences,
    document_dir: Option<&Path>,
) -> Result<Vec<u8>, EngineFailureCategory> {
    let exporter = match settings
        .pandoc_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        Some(path) => DocxExporter::with_pandoc_path(path),
        None => DocxExporter::new(),
    };
    let docx = &settings.docx;
    let options = docx_engine_options(settings, document_dir);
    // Pandoc always embeds resolvable local images; the text-fallback policy
    // is honored by rewriting image syntax to `alt: url` text up front.
    let stripped;
    let source = if docx.image_policy == DocxImagePolicy::TextFallback {
        stripped = strip_local_images(source);
        &stripped
    } else {
        source
    };
    engine_export(source, &exporter, &options, |blocks| {
        if docx.image_policy == DocxImagePolicy::Embed {
            prepare_pandoc_diagrams(blocks, docx.page_size);
        }
    })
}

fn export_diagram(language: Option<&str>, code: &str) -> Option<markion_diagram::DiagramRender> {
    let registry = crate::builtin_diagram_registry();
    let backend = registry.backend_id_for_info(language?)?;
    registry
        .render(backend, code, markion_diagram::DiagramTheme::Light)
        .ok()
}

fn docx_diagram(language: Option<&str>, code: &str) -> Option<(Vec<u8>, u32, u32)> {
    rasterize_svg_png(export_diagram(language, code)?.svg())
}

/// Pandoc understands data images but has no built-in Mermaid filter. Work on
/// the export AST so quoted fences work and literal code stays untouched.
fn prepare_pandoc_diagrams(blocks: &mut [typune_markdown::Block], page: DocxPageSize) {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use typune_markdown::{Block, Inline};

    for block in blocks {
        match block {
            Block::CodeBlock { lang, code, id } => {
                if let Some((png, width, height)) = docx_diagram(lang.as_deref(), code) {
                    // A blank label avoids Pandoc's implicit figure caption.
                    // Size the diagram by logical pixels, not the 2x raster.
                    let (w, h) = page.dimensions_twips();
                    let scale = docx_image_scale(width, height, w, h);
                    let width_pt = f64::from(width) * scale * 0.75;
                    *block = Block::Paragraph {
                        id: *id,
                        content: vec![
                            Inline::Image {
                                alt: String::new(),
                                url: format!("data:image/png;base64,{}", STANDARD.encode(png)),
                                title: None,
                            },
                            Inline::Text(format!("{{width={width_pt:.2}pt}}")),
                        ],
                    };
                }
            }
            Block::BlockQuote { content, .. } | Block::FootnoteDefinition { content, .. } => {
                prepare_pandoc_diagrams(content, page);
            }
            Block::List { items, .. } => {
                for item in items {
                    prepare_pandoc_diagrams(&mut item.blocks, page);
                }
            }
            _ => {}
        }
    }
}

/// Maps the persisted DOCX export options (plus the reference-doc and
/// resource-path resolution) onto the engine's `ExportOptions`.
fn docx_engine_options(settings: &ExportPreferences, document_dir: Option<&Path>) -> ExportOptions {
    ExportOptions {
        page_size: match settings.docx.page_size {
            DocxPageSize::A4 => typune_export::PageSize::A4,
            DocxPageSize::Letter => typune_export::PageSize::Letter,
            DocxPageSize::Legal => typune_export::PageSize::Legal,
        },
        toc: settings.docx.toc,
        reference_doc: resolve_reference_doc(settings.reference_doc.as_deref()),
        resource_path: document_dir.map(Path::to_path_buf),
        ..ExportOptions::default()
    }
}

/// Rewrites local `![alt](url)` image syntax to `alt: url` plain text so the
/// pandoc engine exports images as text instead of embedding them. Remote and
/// data-URI sources are left untouched (they never embed locally anyway).
fn strip_local_images(source: &str) -> String {
    let mut output = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("![") {
        output.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        let Some(close) = after_open.find("](") else {
            output.push_str(&rest[start..]);
            return output;
        };
        let alt = &after_open[..close];
        let after_paren = &after_open[close + 2..];
        let Some(end) = after_paren.find(')') else {
            output.push_str(&rest[start..]);
            return output;
        };
        let url = after_paren[..end].trim();
        if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("data:") {
            output.push_str(&rest[start..start + 2 + close + 2 + end + 1]);
        } else if alt.is_empty() {
            output.push_str(&format!("Image: {url}"));
        } else {
            output.push_str(&format!("{alt}: {url}"));
        }
        rest = &after_paren[end + 1..];
    }
    output.push_str(rest);
    output
}

/// Whether the pandoc engine binary can be launched (system PATH or the
/// configured explicit path). Drives the availability line on the
/// Preferences panel Export tab.
pub fn pandoc_available(pandoc_path: Option<&str>) -> bool {
    match pandoc_path.map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) => DocxExporter::with_pandoc_path(path).check_pandoc_available(),
        None => DocxExporter::new().check_pandoc_available(),
    }
}

/// Status-bar message for a completed PDF/DOCX export, disclosing the
/// backend and, when the built-in writer took over from the pandoc
/// preference, the engine failure category. An export under the explicit
/// built-in preference reports neutrally — the user already declined pandoc,
/// so no install hint is owed.
pub fn backend_status_msg(
    backend: ExportBackend,
    engine_failure: Option<EngineFailureCategory>,
) -> Msg {
    match (backend, engine_failure) {
        (ExportBackend::PandocEngine, _) => Msg::StatusExportedEngine,
        (ExportBackend::BuiltIn, None) => Msg::StatusExportedBuiltin,
        (ExportBackend::BuiltIn, Some(EngineFailureCategory::BinaryMissing)) => {
            Msg::StatusExportedBuiltinPandocMissing
        }
        (ExportBackend::BuiltIn, Some(EngineFailureCategory::ConversionError)) => {
            Msg::StatusExportedBuiltinConversionFailed
        }
    }
}

// --- Built-in DOCX fallback --------------------------------------------------
// The fallback writer emits a complete OOXML package by hand: static
// styles/settings/fontTable/theme templates plus per-document
// document.xml / document.xml.rels / numbering.xml parts rendered from the
// cached preview blocks. The container is a deflate-compressed ZIP (method 8,
// via the already-vendored miniz_oxide crate).

/// A4 page width in twips (210 mm); the built-in writer's default page size.
const DOCX_PAGE_WIDTH_TWIPS: u32 = 11906;
/// A4 page height in twips (297 mm).
const DOCX_PAGE_HEIGHT_TWIPS: u32 = 16838;
/// Default page margin in twips (2.54 cm).
const DOCX_PAGE_MARGIN_TWIPS: u32 = 1440;

/// `w:numId` shared by every bulleted list item; nesting depth is carried by
/// `w:ilvl` alone.
const DOCX_BULLET_NUM_ID: u32 = 1;
/// First `w:numId` handed out to contiguous ordered-list groups; each group
/// gets its own concrete numbering instance so numbering restarts per list.
const DOCX_FIRST_ORDERED_NUM_ID: u32 = 2;
/// Hyperlink relationship ids start well above the fixed style/settings
/// relationships in `word/_rels/document.xml.rels`.
const DOCX_FIRST_HYPERLINK_RID: u32 = 100;

const DOCX_CODE_FONT: &str = "Consolas";
/// Image relationship ids start above the hyperlink range.
const DOCX_FIRST_IMAGE_RID: u32 = 1000;
/// Fixed relationship id for `word/footnotes.xml` (emitted only when the
/// document has footnote definitions).
const DOCX_FOOTNOTES_RID: u32 = 6;
/// EMU per pixel at the assumed 96 DPI (914400 EMU per inch).
const DOCX_EMU_PER_PIXEL: u64 = 914400 / 96;
const DOCX_CODE_EAST_ASIA_FONT: &str = "DengXian";

pub(crate) fn write_docx(
    path: &Path,
    document: &MarkdownDocument,
    options: &DocxExportOptions,
    remote_images: &HashMap<String, Vec<u8>>,
) -> io::Result<()> {
    crate::storage::atomic_write(path, build_docx_bytes(document, options, remote_images)?)
}

pub(crate) fn build_docx_bytes(
    document: &MarkdownDocument,
    options: &DocxExportOptions,
    remote_images: &HashMap<String, Vec<u8>>,
) -> io::Result<Vec<u8>> {
    let metadata = document.front_matter().ok().flatten();
    let title = metadata
        .as_ref()
        .and_then(|metadata| metadata.title.as_deref())
        .or_else(|| {
            document
                .path()
                .and_then(Path::file_stem)
                .and_then(|stem| stem.to_str())
        })
        .unwrap_or("Untitled");
    let author = metadata
        .as_ref()
        .and_then(|metadata| metadata.author.as_deref())
        .unwrap_or("Markion");
    let date = metadata
        .as_ref()
        .and_then(|metadata| metadata.date.as_deref())
        .unwrap_or("1970-01-01T00:00:00Z");

    let front_matter_title = metadata
        .as_ref()
        .and_then(|metadata| metadata.title.as_deref());
    // Relative image paths resolve against the document's directory; image
    // files are read once per export, here in the render pass.
    let base_dir = document
        .path()
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let mut options = options.clone();
    options.layout = options.layout.normalized();
    let rendered = render_docx_document_xml(
        document,
        front_matter_title,
        title,
        base_dir,
        &options,
        remote_images,
    )?;

    let mut entries: Vec<(String, Vec<u8>)> = vec![
        (
            "[Content_Types].xml".to_string(),
            docx_content_types(&rendered).into_bytes(),
        ),
        (
            "_rels/.rels".to_string(),
            docx_root_relationships().into_bytes(),
        ),
        (
            "docProps/core.xml".to_string(),
            docx_core_properties(&rendered.title, author, date).into_bytes(),
        ),
        (
            "word/document.xml".to_string(),
            rendered.document_xml.clone().into_bytes(),
        ),
        (
            "word/_rels/document.xml.rels".to_string(),
            docx_relationships(&rendered, false).into_bytes(),
        ),
        (
            "word/styles.xml".to_string(),
            docx_styles_xml(&options).into_bytes(),
        ),
        (
            "word/numbering.xml".to_string(),
            docx_numbering_xml(&rendered.ordered_groups).into_bytes(),
        ),
        (
            "word/settings.xml".to_string(),
            if options.toc {
                DOCX_SETTINGS_XML
                    .replace(
                        "</w:settings>",
                        r#"<w:updateFields w:val="true"/></w:settings>"#,
                    )
                    .into_bytes()
            } else {
                DOCX_SETTINGS_XML.as_bytes().to_vec()
            },
        ),
        (
            "word/fontTable.xml".to_string(),
            DOCX_FONT_TABLE_XML.as_bytes().to_vec(),
        ),
        (
            "word/theme/theme1.xml".to_string(),
            DOCX_THEME_XML.as_bytes().to_vec(),
        ),
    ];
    for (name, _, xml) in &rendered.running_parts {
        entries.push((format!("word/{name}.xml"), xml.as_bytes().to_vec()));
    }
    if let Some(footnotes) = &rendered.footnotes_xml {
        entries.push((
            "word/footnotes.xml".to_string(),
            footnotes.clone().into_bytes(),
        ));
        if footnotes.contains("r:embed=") || footnotes.contains("r:id=") {
            entries.push((
                "word/_rels/footnotes.xml.rels".to_string(),
                docx_relationships(&rendered, true).into_bytes(),
            ));
        }
    }
    for image in &rendered.images {
        entries.push((format!("word/{}", image.part_name), image.bytes.clone()));
    }
    zip_deflate_entries(entries)
}

fn docx_content_types(rendered: &DocxRenderResult) -> String {
    let mut extras = String::new();
    for (extension, mime) in rendered.image_content_types() {
        extras.push_str(&format!(
            "<Default Extension=\"{extension}\" ContentType=\"{mime}\"/>"
        ));
    }
    for (name, _, _) in &rendered.running_parts {
        extras.push_str(&format!(r#"<Override PartName="/word/{name}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{name}+xml"/>"#));
    }
    if rendered.footnotes_xml.is_some() {
        extras.push_str("<Override PartName=\"/word/footnotes.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml\"/>");
    }
    docx_content_types_base().replace("</Types>", &format!("{extras}</Types>"))
}

fn docx_content_types_base() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>
<Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
<Override PartName="/word/fontTable.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml"/>
<Override PartName="/word/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
</Types>"#
        .to_string()
}

fn docx_root_relationships() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#
        .to_string()
}

fn docx_core_properties(title: &str, author: &str, date: &str) -> String {
    let title = escape_xml_text(title);
    let author = escape_xml_text(author);
    let date = escape_xml_text(&docx_normalized_datetime(date));
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><dc:title>{title}</dc:title><dc:creator>{author}</dc:creator><cp:lastModifiedBy>{author}</cp:lastModifiedBy><dcterms:created xsi:type=\"dcterms:W3CDTF\">{date}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{date}</dcterms:modified></cp:coreProperties>"
    )
}

fn docx_normalized_datetime(date: &str) -> String {
    let trimmed = date.trim();
    if trimmed.len() == 10
        && trimmed.as_bytes().get(4) == Some(&b'-')
        && trimmed.as_bytes().get(7) == Some(&b'-')
    {
        format!("{trimmed}T00:00:00Z")
    } else if trimmed.ends_with('Z') && trimmed.contains('T') {
        trimmed.to_string()
    } else {
        "1970-01-01T00:00:00Z".to_string()
    }
}

/// Relationship ids are part-local. A formula drawing inside a footnote
/// needs its own relationship even though the media directory is shared.
fn docx_relationships(rendered: &DocxRenderResult, footnotes: bool) -> String {
    let mut rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
"#,
    );
    if !footnotes {
        rels.push_str(r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/>
<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>
<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/fontTable" Target="fontTable.xml"/>
<Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>"#);
    }
    if !footnotes {
        for (name, rid, _) in &rendered.running_parts {
            rels.push_str(&format!(r#"<Relationship Id="rId{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{name}" Target="{name}.xml"/>"#));
        }
    }
    for (index, target) in rendered.links.iter().enumerate() {
        rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>",
            DOCX_FIRST_HYPERLINK_RID + index as u32,
            escape_xml_text(target)
        ));
    }
    if !footnotes && rendered.footnotes_xml.is_some() {
        rels.push_str(&format!(
            "<Relationship Id=\"rId{DOCX_FOOTNOTES_RID}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes\" Target=\"footnotes.xml\"/>"
        ));
    }
    for image in &rendered.images {
        rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"{}\"/>",
            image.rid, image.part_name
        ));
    }
    rels.push_str("</Relationships>");
    rels
}

/// Everything the package builder needs from one render pass over the
/// preview blocks.
struct DocxRenderResult {
    title: String,
    running_parts: Vec<(&'static str, u32, String)>,
    document_xml: String,
    links: Vec<String>,
    ordered_groups: Vec<DocxOrderedGroup>,
    images: Vec<DocxImage>,
    footnotes_xml: Option<String>,
}

impl DocxRenderResult {
    /// Deduplicated (extension, MIME) pairs declared for embedded images.
    fn image_content_types(&self) -> Vec<(&str, &str)> {
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        for image in &self.images {
            if !pairs.iter().any(|(ext, _)| *ext == image.extension) {
                pairs.push((image.extension, image.content_type));
            }
        }
        pairs
    }
}

/// One local image copied into `word/media/` during the render pass.
struct DocxImage {
    rid: u32,
    part_name: String,
    content_type: &'static str,
    extension: &'static str,
    bytes: Vec<u8>,
}

/// Mutable state for the `word/document.xml` render pass: accumulates body
/// XML, the deduplicated external hyperlink targets, ordered-list grouping so
/// each contiguous ordered list gets a fresh numbering instance, embedded
#[derive(Clone)]
struct DocxOrderedGroup {
    starts: [u64; 9],
    seen_levels: [bool; 9],
}

/// images, and footnote definitions collected in a pre-pass.
struct DocxRenderState {
    layout: crate::WordLayout,
    language: crate::i18n::Language,
    wide: bool,
    first_body_section: bool,
    heading_shift: u8,
    headings: Vec<(u8, String)>,
    last_heading: Option<std::ops::Range<usize>>,
    wide_heading: bool,
    authored_widths: HashMap<usize, Vec<u8>>,
    figures: usize,
    next_shape_id: u32,
    tables: usize,
    equations: usize,
    body: String,
    links: Vec<String>,
    ordered_group: Option<u32>,
    ordered_groups: Vec<DocxOrderedGroup>,
    base_dir: Option<PathBuf>,
    images: Vec<DocxImage>,
    /// Remote (`http(s)`) image bytes prefetched by the export flow, keyed by
    /// the exact source URL. A URL missing from the map failed to fetch and
    /// keeps the text fallback.
    remote_images: HashMap<String, Vec<u8>>,
    /// (label, text) pairs; the `w:footnote` id is the 1-based position.
    footnotes: Vec<(String, RichText)>,
    /// Length of the prefix already assigned IDs in first-reference order.
    referenced_footnotes: usize,
    /// Page geometry from the export options (drives `w:sectPr` and the text
    /// column width tables/images are sized against).
    page_width_twips: u32,
    page_height_twips: u32,
    /// When false, images keep the `alt: url` text fallback.
    embed_images: bool,
}

impl Default for DocxRenderState {
    fn default() -> Self {
        Self {
            layout: Default::default(),
            language: Default::default(),
            wide: false,
            first_body_section: true,
            heading_shift: 0,
            headings: Vec::new(),
            last_heading: None,
            wide_heading: false,
            authored_widths: HashMap::new(),
            figures: 0,
            next_shape_id: 1_000_000,
            tables: 0,
            equations: 0,
            body: String::new(),
            links: Vec::new(),
            ordered_group: None,
            ordered_groups: Vec::new(),
            base_dir: None,
            images: Vec::new(),
            remote_images: HashMap::new(),
            footnotes: Vec::new(),
            referenced_footnotes: 0,
            page_width_twips: DOCX_PAGE_WIDTH_TWIPS,
            page_height_twips: DOCX_PAGE_HEIGHT_TWIPS,
            embed_images: true,
        }
    }
}

fn docx_image_scale(width: u32, height: u32, page_width: u32, page_height: u32) -> f64 {
    // 15 twips per CSS pixel at 96 dpi. Reserve one line below a tall drawing.
    let column = f64::from(page_width - 2 * DOCX_PAGE_MARGIN_TWIPS) / 15.0;
    let body = f64::from(page_height - 2 * DOCX_PAGE_MARGIN_TWIPS - 480) / 15.0;
    1.0_f64
        .min(column / f64::from(width))
        .min(body / f64::from(height))
}

impl DocxRenderState {
    /// Text column width (page width minus both margins) in twips.
    fn text_column_twips(&self) -> u32 {
        self.page_width_twips - 2 * DOCX_PAGE_MARGIN_TWIPS
    }

    fn link_rid(&mut self, target: &str) -> u32 {
        if let Some(index) = self.links.iter().position(|known| known == target) {
            return DOCX_FIRST_HYPERLINK_RID + index as u32;
        }
        self.links.push(target.to_string());
        DOCX_FIRST_HYPERLINK_RID + self.links.len() as u32 - 1
    }

    /// Some readers display notes in part order. Keep IDs and definitions
    /// in reading order even when Markdown defines them in a different order.
    fn footnote_reference(&mut self, label: &str) -> Option<String> {
        let index = self
            .footnotes
            .iter()
            .position(|(known, _)| known == label)?;
        if index < self.referenced_footnotes {
            // Writer allocates another note for every native mark, even if the
            // ID is reused. Link to the first mark and cache its visible number.
            let id = index + 1;
            return Some(format!(
                r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> NOTEREF _MarkionNote{id} \h \f </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:t>{id}</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#
            ));
        }
        self.footnotes.swap(index, self.referenced_footnotes);
        self.referenced_footnotes += 1;
        let id = self.referenced_footnotes;
        Some(format!(
            r#"<w:bookmarkStart w:id="{id}" w:name="_MarkionNote{id}"/><w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:footnoteReference w:id="{id}"/></w:r><w:bookmarkEnd w:id="{id}"/>"#
        ))
    }

    /// Embeds a normalized image into the package and returns its `w:drawing`
    /// run XML. Bytes resolve from three sources — local files (relative to
    /// the document directory), prefetched remote (`http(s)`) images, and
    /// decoded `data:` URIs — then pass through the shared normalizer: PNG
    /// and JPEG embed as-is, other raster payloads (GIF, WebP, …) re-encode
    /// as PNG, and SVG rasterizes to PNG. Unresolvable or undecodable
    /// sources and the text-fallback image policy return `None` so callers
    /// keep the text fallback.
    fn embed_image(&mut self, alt: &str, url: &str) -> Option<String> {
        if !self.embed_images {
            return None;
        }
        let bytes = self.image_bytes(url)?;
        let (kind, bytes, width_px, height_px) = match normalize_embedded_image(&bytes)? {
            EmbeddableImage::Png {
                bytes,
                width_px,
                height_px,
            } => (DocxImageKind::Png, bytes, width_px, height_px),
            EmbeddableImage::Jpeg {
                bytes,
                width_px,
                height_px,
            } => (DocxImageKind::Jpeg, bytes, width_px, height_px),
            EmbeddableImage::Svg(svg) => {
                let (bytes, width_px, height_px) = rasterize_svg_png(&svg)?;
                (DocxImageKind::Png, bytes, width_px, height_px)
            }
        };
        Some(self.image_run(alt, kind, bytes, width_px, height_px, 0.0))
    }

    fn image_extent(&self, width_px: u32, height_px: u32) -> (u32, u32, f64) {
        let scale = if self.wide {
            let height = self.page_height_twips
                - 1920
                - if self.layout.captions { 1080 } else { 600 }
                - if self.wide_heading { 1500 } else { 0 };
            (f64::from(self.page_width_twips - 1920) / f64::from(width_px))
                .min(f64::from(height) / f64::from(height_px))
                / 15.0
        } else {
            docx_image_scale(
                width_px,
                height_px,
                self.page_width_twips,
                self.page_height_twips,
            )
        };
        let emu = |px| {
            (f64::from(px) * scale * DOCX_EMU_PER_PIXEL as f64)
                .round()
                .max(1.0) as u32
        };
        (emu(width_px), emu(height_px), scale)
    }

    fn add_image(
        &mut self,
        extension: &'static str,
        content_type: &'static str,
        bytes: Vec<u8>,
    ) -> (u32, u32, String) {
        let doc_pr_id = self.images.len() as u32 + 1;
        let rid = DOCX_FIRST_IMAGE_RID + self.images.len() as u32;
        let part_name = format!("media/image{doc_pr_id}.{extension}");
        self.images.push(DocxImage {
            rid,
            part_name: part_name.clone(),
            content_type,
            extension,
            bytes,
        });
        (rid, doc_pr_id, part_name)
    }

    fn image_run(
        &mut self,
        alt: &str,
        kind: DocxImageKind,
        bytes: Vec<u8>,
        width_px: u32,
        height_px: u32,
        descent_px: f32,
    ) -> String {
        let (cx, cy, scale) = self.image_extent(width_px, height_px);
        let (rid, doc_pr_id, part_name) =
            self.add_image(kind.extension(), kind.content_type(), bytes);
        // Word positions runs in half-points. Lower the bottom edge of inline
        // math by its measured descent, accounting for any column scaling.
        let position = (-f64::from(descent_px) * scale * 1.5).round() as i32;
        docx_drawing_run(
            rid,
            doc_pr_id,
            &part_name,
            cx,
            cy,
            alt,
            DrawingPlacement::Inline(position),
        )
    }

    fn math_run(&mut self, latex: &str, display: bool) -> String {
        let equation = |inner: String| {
            let math = format!("<m:oMath>{inner}</m:oMath>");
            if display {
                format!("<m:oMathPara>{math}</m:oMathPara>")
            } else {
                math
            }
        };
        if let Some(inner) = tex_to_omml(latex, display) {
            return equation(inner);
        }
        if self.embed_images {
            let body_px = f32::from(self.layout.font_half_points) * 2.0 / 3.0;
            let options = if display {
                MathRenderOptions::display(body_px, [0, 0, 0, 255])
            } else {
                MathRenderOptions::inline(body_px, [0, 0, 0, 255])
            };
            if let Ok(rendered) = MathRenderer::new().render(latex, options)
                && let Some((png, width, height)) = rasterize_svg_png_at(&rendered.svg, 4.0)
            {
                let descent = if display { 0.0 } else { rendered.descent };
                return self.image_run(latex, DocxImageKind::Png, png, width, height, descent);
            }
        }
        equation(format!(
            "<m:r><m:t xml:space=\"preserve\">{}</m:t></m:r>",
            escape_xml_text(latex)
        ))
    }

    /// Source resolution for [`Self::embed_image`] — the shared
    /// three-source resolver over the render state's fields.
    fn image_bytes(&self, url: &str) -> Option<Vec<u8>> {
        resolve_image_bytes(url, &self.base_dir, &self.remote_images)
    }

    /// Ends the current contiguous ordered-list group; the next ordered item
    /// starts a fresh `w:num` so numbering restarts.
    fn end_list_group(&mut self) {
        self.ordered_group = None;
    }

    fn ordered_num_id(&mut self, level: usize, start: Option<u64>) -> u32 {
        let num_id = self.ordered_group.unwrap_or_else(|| {
            let num_id = DOCX_FIRST_ORDERED_NUM_ID + self.ordered_groups.len() as u32;
            self.ordered_groups.push(DocxOrderedGroup {
                starts: [1; 9],
                seen_levels: [false; 9],
            });
            self.ordered_group = Some(num_id);
            num_id
        });
        let group = &mut self.ordered_groups[(num_id - DOCX_FIRST_ORDERED_NUM_ID) as usize];
        let level = level.min(8);
        if !group.seen_levels[level] {
            group.starts[level] = start.unwrap_or(1).max(1);
            group.seen_levels[level] = true;
        }
        num_id
    }

    fn push_paragraph(
        &mut self,
        style: Option<&str>,
        numbering: Option<(u32, u32)>,
        indent_left: Option<u32>,
        runs: &str,
    ) {
        self.push_paragraph_ex(style, numbering, indent_left, "", runs);
    }

    /// `push_paragraph` plus extra raw `w:pPr` XML (borders for horizontal
    /// rules and alert callouts) appended after the standard properties.
    fn push_paragraph_ex(
        &mut self,
        style: Option<&str>,
        numbering: Option<(u32, u32)>,
        indent_left: Option<u32>,
        extra_ppr: &str,
        runs: &str,
    ) {
        let mut ppr = String::new();
        if let Some(style) = style {
            ppr.push_str(&format!("<w:pStyle w:val=\"{style}\"/>"));
        }
        if let Some((ilvl, num_id)) = numbering {
            ppr.push_str(&format!(
                "<w:numPr><w:ilvl w:val=\"{ilvl}\"/><w:numId w:val=\"{num_id}\"/></w:numPr>"
            ));
        }
        ppr.push_str(extra_ppr);
        if let Some(left) = indent_left {
            ppr.push_str(&format!("<w:ind w:left=\"{left}\"/>"));
        }
        if ppr.is_empty() {
            self.body.push_str(&format!("<w:p>{runs}</w:p>"));
        } else {
            self.body
                .push_str(&format!("<w:p><w:pPr>{ppr}</w:pPr>{runs}</w:p>"));
        }
    }

    /// Emits runs with inline `w:rPr` styling and groups each consecutive
    /// linked label into one `w:hyperlink` backed by an external relationship.
    /// Falls back to the concatenated plain text when no spans were captured.
    fn rich_runs(&mut self, rich: &RichText) -> String {
        if rich.spans.is_empty() {
            return docx_plain_runs(&rich.text);
        }
        let mut runs = String::new();
        let mut active_link: Option<(String, u32, String)> = None;
        let flush_link = |runs: &mut String, active: &mut Option<(String, u32, String)>| {
            if let Some((_, rid, content)) = active.take() {
                runs.push_str(&format!(
                    "<w:hyperlink r:id=\"rId{rid}\">{content}</w:hyperlink>"
                ));
            }
        };
        for span in &rich.spans {
            if span.hard_break {
                // Word collapses literal newlines in w:t to spaces.
                flush_link(&mut runs, &mut active_link);
                runs.push_str("<w:r><w:br/></w:r>");
                continue;
            }
            if let Some(math) = &span.math {
                flush_link(&mut runs, &mut active_link);
                runs.push_str(&self.math_run(&math.latex, false));
                continue;
            }
            if let Some(image) = &span.image {
                flush_link(&mut runs, &mut active_link);
                if let Some(drawing) = self.embed_image(&image.alt, &image.url) {
                    runs.push_str(&drawing);
                } else {
                    let label = if image.alt.is_empty() {
                        image.url.as_str()
                    } else {
                        image.alt.as_str()
                    };
                    runs.push_str(&docx_plain_runs(label));
                }
                continue;
            }
            if span.text.is_empty() {
                continue;
            }
            if let Some(reference) = span
                .footnote
                .as_deref()
                .and_then(|label| self.footnote_reference(label))
            {
                flush_link(&mut runs, &mut active_link);
                runs.push_str(&reference);
                continue;
            }
            if let Some(link) = span.link.as_deref().filter(|link| !link.is_empty()) {
                if !active_link.as_ref().is_some_and(|(url, _, _)| url == link) {
                    flush_link(&mut runs, &mut active_link);
                    let rid = self.link_rid(link);
                    active_link = Some((link.to_string(), rid, String::new()));
                }
                if let Some((_, _, content)) = active_link.as_mut() {
                    content.push_str(&docx_run(&span.text, &span.style, true));
                }
            } else {
                flush_link(&mut runs, &mut active_link);
                runs.push_str(&docx_run(&span.text, &span.style, false));
            }
        }
        flush_link(&mut runs, &mut active_link);
        if runs.is_empty() {
            runs.push_str(&docx_plain_runs(""));
        }
        runs
    }
}

fn docx_plain_runs(text: &str) -> String {
    docx_run(text, &InlineStyle::default(), false)
}

fn docx_run(text: &str, style: &InlineStyle, hyperlink: bool) -> String {
    format!(
        "<w:r>{}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
        docx_run_properties(style, hyperlink),
        escape_xml_text(text)
    )
}

/// Maps `InlineStyle` flags onto a single `w:rPr` so nested inline styles
/// (e.g. bold italic) compose on one run.
fn docx_run_properties(style: &InlineStyle, hyperlink: bool) -> String {
    if style.is_plain() && !hyperlink {
        return String::new();
    }
    let mut props = String::new();
    if hyperlink {
        props.push_str("<w:rStyle w:val=\"Hyperlink\"/>");
    }
    if style.code {
        props.push_str(&format!(
            "<w:rFonts w:ascii=\"{DOCX_CODE_FONT}\" w:hAnsi=\"{DOCX_CODE_FONT}\" w:eastAsia=\"{DOCX_CODE_EAST_ASIA_FONT}\"/>"
        ));
    }
    if style.bold {
        props.push_str("<w:b/>");
    }
    if style.italic {
        props.push_str("<w:i/>");
    }
    if style.strikethrough {
        props.push_str("<w:strike/>");
    }
    if style.highlight {
        props.push_str("<w:highlight w:val=\"yellow\"/>");
    }
    if style.superscript {
        props.push_str("<w:vertAlign w:val=\"superscript\"/>");
    }
    if style.subscript {
        props.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    format!("<w:rPr>{props}</w:rPr>")
}

const DOCX_NAMESPACES: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"";

fn render_docx_document_xml(
    document: &MarkdownDocument,
    front_matter_title: Option<&str>,
    fallback_title: &str,
    base_dir: Option<PathBuf>,
    options: &DocxExportOptions,
    remote_images: &HashMap<String, Vec<u8>>,
) -> io::Result<DocxRenderResult> {
    let (page_width_twips, page_height_twips) = options.page_size.dimensions_twips();
    let mut state = DocxRenderState {
        layout: options.layout.clone(),
        language: word::language(document.text()),
        base_dir,
        page_width_twips,
        page_height_twips,
        embed_images: options.image_policy == DocxImagePolicy::Embed,
        remote_images: remote_images.clone(),
        ..DocxRenderState::default()
    };
    let blocks = document.preview_blocks_shared();
    for block in blocks.iter() {
        match block {
            PreviewBlock::FootnoteDefinition { label, text, .. } => {
                state.footnotes.push((label.clone(), text.clone()))
            }
            PreviewBlock::Table {
                rows, source_range, ..
            } => {
                let start = crate::table::leading_table_column_width_comment_range(
                    document.text(),
                    source_range.start,
                )
                .map_or(source_range.start, |r| r.start);
                if let Some(widths) = document.text().get(start..source_range.end).and_then(|s| {
                    crate::authored_table_column_percents(s, rows.first().map_or(0, Vec::len))
                }) {
                    state.authored_widths.insert(source_range.start, widths);
                }
            }
            _ => {}
        }
    }
    let first = match blocks.first() {
        Some(PreviewBlock::Heading { level: 1, text, .. }) => Some(text),
        _ => None,
    };
    let layout = &options.layout;
    let title = Some(layout.cover_title.trim())
        .filter(|v| layout.cover && !v.is_empty())
        .or(front_matter_title)
        .or_else(|| first.map(|t| t.text.as_str()))
        .filter(|v| !v.trim().is_empty())
        .unwrap_or(fallback_title)
        .to_owned();
    let mut skip = 0;
    let mut front = String::new();
    if layout.cover {
        let details = if layout.cover_details.trim().is_empty() {
            document
                .front_matter()
                .ok()
                .flatten()
                .map(|m| {
                    [m.author, m.date]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join("    ")
                })
                .unwrap_or_default()
        } else {
            layout.cover_details.clone()
        };
        state.cover(&title, &details)?;
        if let Some(text) = first
            && text.spans.iter().all(|s| {
                s.math.is_none() && s.image.is_none() && s.footnote.is_none() && s.link.is_none()
            })
            && (text.text.trim() == title.trim() || !layout.cover_title.trim().is_empty())
        {
            skip = 1;
            if !blocks
                .iter()
                .skip(1)
                .any(|b| matches!(b, PreviewBlock::Heading { level: 1, .. }))
            {
                state.heading_shift = 1;
            }
        }
        if layout.cover_quote
            && layout.cover_template.is_none()
            && let Some(
                block @ PreviewBlock::BlockQuote {
                    children,
                    alert: None,
                    ..
                },
            ) = blocks.get(skip)
            && children
                .iter()
                .all(|b| matches!(b, PreviewBlock::Paragraph { .. }))
            && block.plain_text().chars().count() < 420
        {
            render_docx_block(&mut state, block);
            skip += 1;
        }
        if blocks[skip..].iter().any(|block| {
            !matches!(
                block,
                PreviewBlock::FootnoteDefinition { .. } | PreviewBlock::TableOfContents { .. }
            )
        }) {
            state.end_section(true);
            front = std::mem::take(&mut state.body);
        }
    }
    for block in &blocks[skip..] {
        if matches!(block, PreviewBlock::FootnoteDefinition { .. }) {
            continue;
        }
        state.orientation(false);
        render_docx_block(&mut state, block);
    }
    if state.body.is_empty() {
        state.push_paragraph(None, None, None, &docx_plain_runs(""));
    }
    let section = state.section(layout.cover && front.is_empty());
    let body = std::mem::take(&mut state.body);
    if options.toc {
        state.orientation(false);
        state.contents();
        front.push_str(&state.body);
        state.body.clear();
    }
    let footnotes_xml = docx_footnotes_xml(&mut state);
    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document {DOCX_NAMESPACES}><w:body>{front}{body}{section}</w:body></w:document>"#
    );
    Ok(DocxRenderResult {
        running_parts: word::running_parts(&title, layout),
        title,
        document_xml,
        links: std::mem::take(&mut state.links),
        ordered_groups: std::mem::take(&mut state.ordered_groups),
        images: std::mem::take(&mut state.images),
        footnotes_xml,
    })
}

/// Renders one list item (top-level or inside a blockquote) as a real Word
/// list paragraph: bullets share `DOCX_BULLET_NUM_ID`, contiguous ordered
/// groups get their own `w:numId`, and task items keep their literal `[x]`/
/// `[ ]` marker prefix on an indented bullet-less paragraph until Word
/// checkbox content controls are adopted.
fn render_docx_list_item(
    state: &mut DocxRenderState,
    style: Option<&str>,
    level: usize,
    ordered: bool,
    index: Option<u64>,
    checked: Option<bool>,
    text: &RichText,
) {
    // `ListItem.level` is 1-based; `w:ilvl` is 0-based with 9 levels.
    let ilvl = level.saturating_sub(1).min(8) as u32;
    match checked {
        Some(done) => {
            if ilvl == 0 {
                state.end_list_group();
            }
            let prefix = if done { "[x] " } else { "[ ] " };
            let mut runs = docx_plain_runs(prefix);
            runs.push_str(&state.rich_runs(text));
            state.push_paragraph(style, None, Some(720 * (ilvl + 1)), &runs);
        }
        None if ordered => {
            let num_id = state.ordered_num_id(ilvl as usize, index);
            let runs = state.rich_runs(text);
            state.push_paragraph(style, Some((ilvl, num_id)), None, &runs);
        }
        None => {
            if ilvl == 0 {
                state.end_list_group();
            }
            let runs = state.rich_runs(text);
            state.push_paragraph(style, Some((ilvl, DOCX_BULLET_NUM_ID)), None, &runs);
        }
    }
}

fn render_docx_block(state: &mut DocxRenderState, block: &PreviewBlock) {
    match block {
        PreviewBlock::Heading { level, text, .. } => {
            state.end_list_group();
            state.heading(*level, text);
        }
        PreviewBlock::Paragraph { text, .. } => {
            state.end_list_group();
            state.prose(text);
        }
        PreviewBlock::DefinitionTerm { text, .. } => {
            state.end_list_group();
            let runs = state.rich_runs(&text.emboldened());
            state.push_paragraph(None, None, None, &runs);
        }
        PreviewBlock::DefinitionDetail { text, .. } => {
            state.end_list_group();
            let runs = state.rich_runs(text);
            state.push_paragraph(None, None, Some(720), &runs);
        }
        PreviewBlock::ListItem {
            level,
            ordered,
            index,
            checked,
            text,
            ..
        } => {
            render_docx_list_item(state, None, *level, *ordered, *index, *checked, text);
        }
        PreviewBlock::BlockQuote {
            children,
            alert,
            alert_title,
            ..
        } => {
            state.end_list_group();
            if let Some(kind) = alert {
                render_docx_alert(state, *kind, alert_title.as_deref(), children);
                return;
            }
            for child in children {
                match child {
                    PreviewBlock::ListItem {
                        level,
                        ordered,
                        index,
                        checked,
                        text,
                        ..
                    } => {
                        render_docx_list_item(
                            state,
                            Some("Quote"),
                            *level,
                            *ordered,
                            *index,
                            *checked,
                            text,
                        );
                    }
                    PreviewBlock::Table { .. }
                    | PreviewBlock::CodeBlock { .. }
                    | PreviewBlock::MathBlock { .. }
                    | PreviewBlock::Rule { .. } => render_docx_block(state, child),
                    PreviewBlock::Paragraph { text, .. } => {
                        state.end_list_group();
                        let runs = state.rich_runs(text);
                        state.push_paragraph(Some("Quote"), None, None, &runs);
                    }
                    other => {
                        state.end_list_group();
                        let child_text = other.plain_text();
                        if child_text.is_empty() {
                            continue;
                        }
                        let runs = docx_plain_runs(&child_text);
                        state.push_paragraph(Some("Quote"), None, None, &runs);
                    }
                }
            }
        }
        PreviewBlock::CodeBlock { language, code, .. } => {
            state.end_list_group();
            if state.embed_images
                && let Some(runs) = state.diagram_run(language.as_deref(), code)
            {
                state.figure(&runs);
                return;
            }
            if let Some(language) = language {
                let runs = docx_plain_runs(&format!("Code: {language}"));
                state.push_paragraph(None, None, None, &runs);
            }
            for line in code.lines() {
                let runs = docx_plain_runs(line);
                state.push_paragraph(Some("CodeBlock"), None, None, &runs);
            }
            if code.is_empty() {
                let runs = docx_plain_runs("");
                state.push_paragraph(Some("CodeBlock"), None, None, &runs);
            }
        }
        PreviewBlock::MathBlock { latex, .. } => {
            state.end_list_group();
            state.display_math(latex);
        }
        PreviewBlock::Html { html, .. } => {
            state.end_list_group();
            for part in html_preview_parts(html) {
                match part {
                    HtmlPreviewPart::Text { text, .. } => {
                        let runs = state.rich_runs(&text);
                        state.push_paragraph(None, None, None, &runs);
                    }
                    HtmlPreviewPart::Image { alt, url, .. } => {
                        render_docx_image(state, &alt, &url);
                    }
                    HtmlPreviewPart::Table { grid } => {
                        render_docx_html_table(state, &grid);
                    }
                }
            }
        }
        PreviewBlock::Image { alt, url, .. } => {
            state.end_list_group();
            render_docx_image(state, alt, url);
        }
        PreviewBlock::Rule { .. } => {
            state.end_list_group();
            state.push_paragraph_ex(
                None,
                None,
                None,
                "<w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"auto\"/></w:pBdr>",
                "",
            );
        }
        // Definitions move to `word/footnotes.xml` (collected in the
        // pre-pass); body paragraphs carry only the `w:footnoteReference`
        // marks emitted by `rich_runs`.
        PreviewBlock::FootnoteDefinition { .. } => {
            state.end_list_group();
        }
        PreviewBlock::TableOfContents { .. } => {
            state.end_list_group();
        }
        PreviewBlock::Table {
            rows,
            alignments,
            source_range,
            ..
        } => {
            state.end_list_group();
            let widths = state.authored_widths.remove(&source_range.start);
            render_docx_table(state, rows, alignments, widths.as_deref());
        }
    }
}

/// Markdown pipe tables: bold header row with `w:tblHeader` (repeat on page
/// breaks), per-column `w:jc` from the separator row, and a fixed grid
/// spanning the text column, honoring authored widths when available.
fn render_docx_table(
    state: &mut DocxRenderState,
    rows: &[Vec<RichText>],
    alignments: &[TableAlignment],
    authored: Option<&[u8]>,
) {
    if rows.is_empty() {
        return;
    }
    let weights = crate::table_column_flex_weights_with_authored(
        rows,
        f32::from(state.layout.font_half_points) * 2.0 / 3.0,
        authored,
    );
    let widths = push_table_open(state, &weights);
    for (row_index, row) in rows.iter().enumerate() {
        push_table_row_open(state, row_index == 0);
        for (column, column_width) in widths.iter().enumerate() {
            let props = format!("<w:tcW w:w=\"{column_width}\" w:type=\"dxa\"/>");
            let jc = alignments.get(column).and_then(table_alignment_jc);
            let runs = match row.get(column) {
                Some(cell) if row_index == 0 => state.rich_runs(&bolded(cell)),
                Some(cell) => state.rich_runs(cell),
                None => docx_plain_runs(""),
            };
            push_table_cell(state, &props, jc, &runs, row_index == 0, row_index);
        }
        state.body.push_str("</w:tr>");
    }
    state.body.push_str("</w:tbl>");
}

/// Raw HTML `<table>` blocks feed the parsed grid (rowspan/colspan resolved
/// upstream) into the same `w:tbl` structure: header cells are bold, only
/// actual column-header rows get `w:tblHeader`, `colspan` becomes `w:gridSpan`,
/// `rowspan` becomes `w:vMerge` restart/continue pairs.
fn render_docx_html_table(state: &mut DocxRenderState, grid: &HtmlTableGrid) {
    let columns = grid.columns.max(1);
    let widths = push_table_open(state, &vec![1.0; columns]);
    for (row_index, row) in grid.rows.iter().enumerate() {
        push_table_row_open(state, row.iter().any(|cell| cell.is_header_row));
        let mut col = 0;
        for cell in row {
            let end = (col + cell.colspan.max(1)).min(columns);
            let width: u32 = widths[col..end].iter().sum();
            col = end;
            let mut props = format!(r#"<w:tcW w:w="{width}" w:type="dxa"/>"#);
            if cell.colspan > 1 {
                props.push_str(&format!("<w:gridSpan w:val=\"{}\"/>", cell.colspan));
            }
            if cell.is_spacer {
                props.push_str("<w:vMerge/>");
                let runs = docx_plain_runs("");
                push_table_cell(state, &props, None, &runs, cell.is_header_row, row_index);
                continue;
            }
            if cell.rowspan > 1 {
                props.push_str("<w:vMerge w:val=\"restart\"/>");
            }
            let runs = if cell.is_header {
                state.rich_runs(&bolded(&cell.content))
            } else {
                state.rich_runs(&cell.content)
            };
            push_table_cell(state, &props, None, &runs, cell.is_header_row, row_index);
        }
        state.body.push_str("</w:tr>");
    }
    state.body.push_str("</w:tbl>");
}

/// Round cumulative boundaries so the final cell always ends at the text margin.
fn push_table_open(state: &mut DocxRenderState, weights: &[f32]) -> Vec<u32> {
    state.caption(true);
    let text_column = state.text_column_twips();
    let mut grid = String::new();
    let sum = weights.iter().sum::<f32>().max(1.0);
    let mut cum = 0.0;
    let mut prev = 0;
    let mut widths = Vec::new();
    for weight in weights {
        cum += weight;
        let end = (cum / sum * text_column as f32).round() as u32;
        let width = end - prev;
        prev = end;
        widths.push(width);
        grid.push_str(&format!(r#"<w:gridCol w:w="{width}"/>"#));
    }
    let x = state.layout.cell_x_pt * 20;
    let y = state.layout.cell_y_pt * 20;
    let borders = ["top", "left", "bottom", "right", "insideH", "insideV"]
        .map(|side| format!(r#"<w:{side} w:val="single" w:sz="4" w:space="0" w:color="BCCBDD"/>"#))
        .join("");
    state.body.push_str(&format!(r#"<w:tbl><w:tblPr><w:tblW w:w="{text_column}" w:type="dxa"/><w:tblBorders>{borders}</w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar><w:top w:w="{y}" w:type="dxa"/><w:left w:w="{x}" w:type="dxa"/><w:bottom w:w="{y}" w:type="dxa"/><w:right w:w="{x}" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>{grid}</w:tblGrid>"#));
    widths
}

fn push_table_row_open(state: &mut DocxRenderState, header: bool) {
    state.body.push_str("<w:tr><w:trPr><w:cantSplit/>");
    if header && state.layout.repeat_header {
        state.body.push_str("<w:tblHeader/>");
    }
    state.body.push_str("</w:trPr>");
}

fn push_table_cell(
    state: &mut DocxRenderState,
    props: &str,
    jc: Option<&str>,
    runs: &str,
    header: bool,
    row_index: usize,
) {
    let fill = if header && state.layout.header_fill {
        r#"<w:shd w:fill="21466D"/>"#
    } else if !header && state.layout.banded && row_index % 2 == 0 {
        r#"<w:shd w:fill="F0F5FA"/>"#
    } else {
        ""
    };
    let style = if header { "TableHeader" } else { "TableText" };
    let vertical = if header { "center" } else { "top" };
    state.body.push_str(&format!(
        r#"<w:tc><w:tcPr>{props}{fill}<w:vAlign w:val="{vertical}"/></w:tcPr><w:p><w:pPr><w:pStyle w:val="{style}"/><w:spacing w:before="0" w:after="0"/>"#
    ));
    if let Some(jc) = jc {
        state.body.push_str(&format!(r#"<w:jc w:val="{jc}"/>"#));
    }
    state.body.push_str("</w:pPr>");
    state.body.push_str(runs);
    state.body.push_str("</w:p></w:tc>");
}

fn table_alignment_jc(alignment: &TableAlignment) -> Option<&'static str> {
    match alignment {
        TableAlignment::Left => Some("left"),
        TableAlignment::Center => Some("center"),
        TableAlignment::Right => Some("right"),
        TableAlignment::Default => None,
    }
}

/// Clone with `bold` forced on every span (table header cells).
fn bolded(rich: &RichText) -> RichText {
    rich.emboldened()
}

/// Emits an embedded `w:drawing` for a resolvable local PNG/JPEG, or the
/// `alt: url` text fallback for remote, data-URI, or unreadable sources.
fn render_docx_image(state: &mut DocxRenderState, alt: &str, url: &str) {
    if let Some(drawing) = state.embed_image(alt, url) {
        state.figure(&drawing);
        return;
    }
    let label = if alt.is_empty() { "Image" } else { alt };
    let runs = docx_plain_runs(&format!("{label}: {url}"));
    state.push_paragraph(None, None, None, &runs);
}

/// GFM alert blockquotes become callout paragraphs: a bold kind label plus an
/// accented left border and indentation, instead of `> `-prefixed text.
fn render_docx_alert(
    state: &mut DocxRenderState,
    kind: AlertKind,
    title: Option<&str>,
    children: &[PreviewBlock],
) {
    let (label, color, fill) = match kind {
        AlertKind::Note => (WordLabel::Note, "0969DA", "EFF6FF"),
        AlertKind::Tip => (WordLabel::Tip, "1A7F37", "ECF9F0"),
        AlertKind::Important => (WordLabel::Important, "8250DF", "F5F1FD"),
        AlertKind::Warning => (WordLabel::Warning, "9A6700", "FFF8E5"),
        AlertKind::Caution => (WordLabel::Caution, "D1242F", "FFF2F2"),
    };
    let label = label.text(state.language);
    let border = format!(
        r#"<w:pBdr><w:left w:val="single" w:sz="24" w:space="4" w:color="{color}"/></w:pBdr><w:shd w:fill="{fill}"/><w:spacing w:before="0" w:after="0"/>"#
    );
    let label_style = InlineStyle {
        bold: true,
        ..InlineStyle::default()
    };
    let runs = docx_run(title.unwrap_or(label), &label_style, false);
    state.push_paragraph_ex(
        None,
        None,
        Some(720),
        &format!("<w:keepNext/>{border}"),
        &runs,
    );
    for child in children {
        match child {
            PreviewBlock::ListItem {
                level,
                ordered,
                index,
                checked,
                text,
                ..
            } => {
                render_docx_list_item(state, None, *level, *ordered, *index, *checked, text);
            }
            PreviewBlock::Table { .. }
            | PreviewBlock::Rule { .. }
            | PreviewBlock::CodeBlock { .. }
            | PreviewBlock::MathBlock { .. } => {
                render_docx_block(state, child);
            }
            PreviewBlock::Paragraph { text, .. } => {
                state.end_list_group();
                let runs = state.rich_runs(text);
                state.push_paragraph_ex(None, None, Some(720), &border, &runs);
            }
            other => {
                state.end_list_group();
                let child_text = other.plain_text();
                if child_text.is_empty() {
                    continue;
                }
                let runs = docx_plain_runs(&child_text);
                state.push_paragraph_ex(None, None, Some(720), &border, &runs);
            }
        }
    }
}

/// Builds `word/footnotes.xml` when the document defines footnotes: separator
/// and continuationSeparator placeholders (ids -1/0) precede the definitions,
/// which start at id 1 in collection order and reuse the inline run builder.
fn docx_footnotes_xml(state: &mut DocxRenderState) -> Option<String> {
    if state.footnotes.is_empty() {
        return None;
    }
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:footnotes {DOCX_NAMESPACES}><w:footnote w:type=\"separator\" w:id=\"-1\"><w:p><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>",
    );
    // `rich_runs` borrows the state mutably, so the definitions are taken out
    // for the loop and restored afterwards.
    let footnotes = std::mem::take(&mut state.footnotes);
    for (index, (_, text)) in footnotes.iter().enumerate() {
        let runs = state.rich_runs(text);
        xml.push_str(&format!(
            "<w:footnote w:id=\"{}\"><w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r>{runs}</w:p></w:footnote>",
            index + 1
        ));
    }
    state.footnotes = footnotes;
    xml.push_str("</w:footnotes>");
    Some(xml)
}

#[derive(Clone, Copy)]
enum DocxImageKind {
    Png,
    Jpeg,
}

impl DocxImageKind {
    fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }

    fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
        }
    }
}

/// Decodes an RFC 2397 `data:` image URL to raw bytes. Both `;base64` and
/// URL-encoded payloads are supported; the format sniffing stays with
/// `docx_image_dimensions`, so non-embeddable payloads keep the text
/// fallback. Mirrors the preview loader's `data_url`-based decoder.
fn decode_data_url_bytes(url: &str) -> Option<Vec<u8>> {
    let processed = data_url::DataUrl::process(url).ok()?;
    let (bytes, _fragment) = processed.decode_to_vec().ok()?;
    Some(bytes)
}

/// Reads pixel dimensions from PNG (IHDR) or JPEG (SOF0-SOF15) headers without
/// decoding. Other formats (gif/svg/webp) return `None` and keep the text
/// fallback — SVG especially cannot embed without a fallback bitmap.
fn docx_image_dimensions(bytes: &[u8]) -> Option<(DocxImageKind, u32, u32)> {
    if bytes.len() >= 24 && bytes[..8] == *b"\x89PNG\r\n\x1a\n" && bytes[12..16] == *b"IHDR" {
        let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((DocxImageKind::Png, width, height));
    }
    if bytes.len() >= 4 && bytes[0] == 0xff && bytes[1] == 0xd8 {
        let mut cursor = 2usize;
        while cursor + 9 < bytes.len() {
            if bytes[cursor] != 0xff {
                cursor += 1;
                continue;
            }
            let marker = bytes[cursor + 1];
            // SOF markers carry frame dimensions; DHT/DAC/JPG do not.
            if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                let height = u16::from_be_bytes(bytes[cursor + 5..cursor + 7].try_into().ok()?);
                let width = u16::from_be_bytes(bytes[cursor + 7..cursor + 9].try_into().ok()?);
                return Some((DocxImageKind::Jpeg, u32::from(width), u32::from(height)));
            }
            let length =
                u16::from_be_bytes(bytes[cursor + 2..cursor + 4].try_into().ok()?) as usize;
            if length < 2 {
                return None;
            }
            cursor += 2 + length;
        }
    }
    None
}

/// Inline drawings have a baseline offset in half-points. A cover is
/// positioned behind the editable cover paragraphs relative to the page.
enum DrawingPlacement {
    Inline(i32),
    Diagram {
        svg_rid: u32,
        canvas: Option<String>,
    },
    Cover,
}

fn docx_drawing_run(
    rid: u32,
    doc_pr_id: u32,
    part_name: &str,
    cx: u32,
    cy: u32,
    alt: &str,
    placement: DrawingPlacement,
) -> String {
    let (start, wrap, end) = match placement {
        DrawingPlacement::Inline(_) | DrawingPlacement::Diagram { .. } => (
            r#"<wp:inline distT="0" distB="0" distL="0" distR="0">"#,
            "",
            "</wp:inline>",
        ),
        DrawingPlacement::Cover => (
            concat!(
                r#"<wp:anchor distT="0" distB="0" distL="0" distR="0" simplePos="0" relativeHeight="0" behindDoc="1" locked="1" layoutInCell="1" allowOverlap="1">"#,
                r#"<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionH>"#,
                r#"<wp:positionV relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionV>"#
            ),
            "<wp:wrapNone/>",
            "</wp:anchor>",
        ),
    };
    let properties = match placement {
        DrawingPlacement::Inline(position) if position != 0 => {
            format!(r#"<w:rPr><w:position w:val="{position}"/></w:rPr>"#)
        }
        _ => String::new(),
    };
    let blip = match placement {
        DrawingPlacement::Diagram { svg_rid, .. } => word_diagram::svg_blip(rid, svg_rid),
        _ => format!(r#"<a:blip r:embed="rId{rid}"/>"#),
    };
    let alt = escape_xml_text(alt);
    let name = escape_xml_text(part_name.rsplit('/').next().unwrap_or(part_name));
    let picture = format!(
        "<w:drawing>{start}<wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{wrap}<wp:docPr id=\"{doc_pr_id}\" name=\"Picture {doc_pr_id}\" descr=\"{alt}\"/><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{doc_pr_id}\" name=\"{name}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill>{blip}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>{end}</w:drawing>"
    );
    match placement {
        DrawingPlacement::Diagram {
            canvas: Some(canvas),
            ..
        } => word_diagram::alternate_run(doc_pr_id, cx, cy, &canvas, &picture),
        _ => format!("<w:r>{properties}{picture}</w:r>"),
    }
}

/// Builds `word/numbering.xml`: one shared bullet abstract definition plus a
/// fresh decimal abstract/concrete pair per contiguous ordered-list group, with
/// each used level retaining the group's resolved starting number.
fn docx_numbering_xml(ordered_groups: &[DocxOrderedGroup]) -> String {
    let mut abstract_nums = docx_bullet_abstract_num(0);
    let mut nums =
        format!("<w:num w:numId=\"{DOCX_BULLET_NUM_ID}\"><w:abstractNumId w:val=\"0\"/></w:num>");
    for (group_index, group) in ordered_groups.iter().enumerate() {
        let abstract_id = group_index as u32 + 1;
        abstract_nums.push_str(&docx_decimal_abstract_num(abstract_id, &group.starts));
        nums.push_str(&format!(
            "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{abstract_id}\"/></w:num>",
            DOCX_FIRST_ORDERED_NUM_ID + group_index as u32
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:numbering xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{abstract_nums}{nums}</w:numbering>"
    )
}

fn docx_bullet_abstract_num(id: u32) -> String {
    const BULLETS: [&str; 3] = ["•", "◦", "▪"];
    let mut levels = String::new();
    for ilvl in 0..9u32 {
        let bullet = BULLETS[(ilvl as usize) % BULLETS.len()];
        let left = 720 * (ilvl + 1);
        levels.push_str(&format!(
            "<w:lvl w:ilvl=\"{ilvl}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"{bullet}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{left}\" w:hanging=\"360\"/></w:pPr></w:lvl>"
        ));
    }
    format!("<w:abstractNum w:abstractNumId=\"{id}\">{levels}</w:abstractNum>")
}

fn docx_decimal_abstract_num(id: u32, starts: &[u64; 9]) -> String {
    let mut levels = String::new();
    for ilvl in 0..9u32 {
        let left = 720 * (ilvl + 1);
        let text = format!("%{}.", ilvl + 1);
        let start = starts[ilvl as usize];
        levels.push_str(&format!(
            "<w:lvl w:ilvl=\"{ilvl}\"><w:start w:val=\"{start}\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{left}\" w:hanging=\"360\"/></w:pPr></w:lvl>"
        ));
    }
    format!("<w:abstractNum w:abstractNumId=\"{id}\">{levels}</w:abstractNum>")
}

/// `word/styles.xml`: docDefaults (10.5 pt body font with an eastAsia face
/// for CJK text) plus every paragraph/character style referenced from
/// `word/document.xml` — Normal, Title, Heading1-6, Quote, CodeBlock, and
/// Hyperlink, FootnoteText, and FootnoteReference.
fn docx_styles_xml(options: &DocxExportOptions) -> String {
    let layout = &options.layout;
    let right = options.page_size.dimensions_twips().0 - 2 * DOCX_PAGE_MARGIN_TWIPS - 60;
    let mut toc_styles = String::new();
    for level in 1..=3 {
        let indent = 360 * (level - 1);
        let size = if level == 1 { 22 } else { 20 };
        let bold = if level == 1 { "<w:b/>" } else { "" };
        toc_styles.push_str(&format!(r#"<w:style w:type="paragraph" w:styleId="TOC{level}"><w:name w:val="toc {level}"/><w:basedOn w:val="Normal"/><w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="{right}"/></w:tabs><w:spacing w:before="0" w:after="60" w:line="260" w:lineRule="auto"/><w:ind w:left="{indent}"/></w:pPr><w:rPr>{bold}<w:color w:val="244669"/><w:sz w:val="{size}"/></w:rPr></w:style>"#));
    }
    let (body_fonts, heading_fonts) = if cfg!(target_os = "windows") {
        let yahei = r#"<w:rFonts w:ascii="Microsoft YaHei" w:hAnsi="Microsoft YaHei" w:eastAsia="Microsoft YaHei"/>"#;
        (yahei, yahei)
    } else {
        (
            r#"<w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="DengXian"/>"#,
            r#"<w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light" w:eastAsia="Microsoft YaHei"/>"#,
        )
    };
    let custom = layout.font.as_deref().map(|v| {
        let font = escape_xml_text(v);
        format!(r#"<w:rFonts w:ascii="{font}" w:hAnsi="{font}" w:eastAsia="{font}"/>"#)
    });
    let body_fonts = custom.as_deref().unwrap_or(body_fonts);
    let heading_fonts = custom.as_deref().unwrap_or(heading_fonts);
    let size = layout.font_half_points;
    let line = layout.line_percent * 240 / 100;
    let before = layout.paragraph_before_pt * 20;
    let after = layout.paragraph_after_pt * 20;
    let cell_size = (size - 1).clamp(16, 20);
    let header_color = if layout.header_fill {
        "FFFFFF"
    } else {
        "21466D"
    };
    let (scale, accent) = match layout.preset {
        crate::WordPreset::Standard => (100, "1C3148"),
        crate::WordPreset::Report => (112, "163B64"),
        crate::WordPreset::Compact => (85, "273A50"),
    };
    let mut headings = String::new();
    for (i, delta) in [12, 8, 5, 3, 1, 0].iter().enumerate() {
        let n = i + 1;
        let sz = size + delta;
        let gap = (280 - i * 30) * scale / 100;
        let end = 110 * scale / 100;
        headings.push_str(&format!(r#"<w:style w:type="paragraph" w:styleId="Heading{n}"><w:name w:val="heading {n}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="{gap}" w:after="{end}" w:line="280" w:lineRule="auto"/><w:outlineLvl w:val="{i}"/></w:pPr><w:rPr>{heading_fonts}<w:b/><w:color w:val="{accent}"/><w:sz w:val="{sz}"/></w:rPr></w:style>"#));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:docDefaults><w:rPrDefault><w:rPr>{body_fonts}<w:sz w:val="{size}"/><w:szCs w:val="{size}"/><w:lang w:val="en-US" w:eastAsia="zh-CN"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:widowControl/><w:spacing w:before="{before}" w:after="{after}" w:line="{line}" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>
<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:before="240" w:after="240"/></w:pPr><w:rPr>{heading_fonts}<w:b/><w:sz w:val="56"/></w:rPr></w:style>
{headings}
{toc_styles}
<w:style w:type="paragraph" w:styleId="TableText"><w:name w:val="Table Text"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:line="264" w:lineRule="auto"/></w:pPr><w:rPr><w:sz w:val="{cell_size}"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="TableHeader"><w:name w:val="Table Header Text"/><w:basedOn w:val="TableText"/><w:pPr><w:keepNext/></w:pPr><w:rPr><w:b/><w:color w:val="{header_color}"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Caption"><w:name w:val="caption"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="80" w:after="120" w:line="240" w:lineRule="auto"/><w:jc w:val="center"/></w:pPr><w:rPr><w:color w:val="435D7C"/><w:sz w:val="19"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:pBdr><w:left w:val="single" w:sz="16" w:space="6" w:color="5386BD"/></w:pBdr><w:shd w:fill="F2F6FC"/><w:ind w:left="360" w:right="160"/><w:jc w:val="left"/></w:pPr><w:rPr><w:color w:val="314961"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="CodeBlock"><w:name w:val="Code Block"/><w:basedOn w:val="Normal"/><w:pPr><w:spacing w:before="0" w:after="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:eastAsia="DengXian"/><w:sz w:val="20"/></w:rPr></w:style>
<w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:rPr><w:color w:val="0563C1"/><w:u w:val="single"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="FootnoteText"><w:name w:val="footnote text"/><w:basedOn w:val="Normal"/><w:rPr><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>
<w:style w:type="character" w:styleId="FootnoteReference"><w:name w:val="footnote reference"/><w:rPr><w:vertAlign w:val="superscript"/></w:rPr></w:style>
</w:styles>"#
    )
}

const DOCX_SETTINGS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/></w:settings>"#;

const DOCX_FONT_TABLE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:fonts xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:font w:name="Calibri"><w:family w:val="swiss"/><w:pitch w:val="variable"/></w:font>
<w:font w:name="Calibri Light"><w:family w:val="swiss"/><w:pitch w:val="variable"/></w:font>
<w:font w:name="DengXian"><w:family w:val="auto"/><w:pitch w:val="variable"/></w:font>
<w:font w:name="Microsoft YaHei"><w:family w:val="swiss"/><w:pitch w:val="variable"/></w:font>
<w:font w:name="Consolas"><w:family w:val="modern"/><w:pitch w:val="fixed"/></w:font>
</w:fonts>"#;

/// Minimal valid theme so Word can resolve theme colors/fonts; the fallback
/// never references theme slots directly.
const DOCX_THEME_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office Theme">
  <a:themeElements>
    <a:clrScheme name="Office">
      <a:dk1>
        <a:sysClr val="windowText" lastClr="000000"/>
      </a:dk1>
      <a:lt1>
        <a:sysClr val="window" lastClr="FFFFFF"/>
      </a:lt1>
      <a:dk2>
        <a:srgbClr val="0E2841"/>
      </a:dk2>
      <a:lt2>
        <a:srgbClr val="E8E8E8"/>
      </a:lt2>
      <a:accent1>
        <a:srgbClr val="156082"/>
      </a:accent1>
      <a:accent2>
        <a:srgbClr val="E97132"/>
      </a:accent2>
      <a:accent3>
        <a:srgbClr val="196B24"/>
      </a:accent3>
      <a:accent4>
        <a:srgbClr val="0F9ED5"/>
      </a:accent4>
      <a:accent5>
        <a:srgbClr val="A02B93"/>
      </a:accent5>
      <a:accent6>
        <a:srgbClr val="4EA72E"/>
      </a:accent6>
      <a:hlink>
        <a:srgbClr val="467886"/>
      </a:hlink>
      <a:folHlink>
        <a:srgbClr val="96607D"/>
      </a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="Office">
      <a:majorFont>
        <a:latin typeface="Aptos Display" panose="02110004020202020204"/>
        <a:ea typeface=""/>
        <a:cs typeface=""/>
        <a:font script="Jpan" typeface="游ゴシック Light"/>
        <a:font script="Hang" typeface="맑은 고딕"/>
        <a:font script="Hans" typeface="等线 Light"/>
        <a:font script="Hant" typeface="新細明體"/>
        <a:font script="Arab" typeface="Times New Roman"/>
        <a:font script="Hebr" typeface="Times New Roman"/>
        <a:font script="Thai" typeface="Angsana New"/>
        <a:font script="Ethi" typeface="Nyala"/>
        <a:font script="Beng" typeface="Vrinda"/>
        <a:font script="Gujr" typeface="Shruti"/>
        <a:font script="Khmr" typeface="MoolBoran"/>
        <a:font script="Knda" typeface="Tunga"/>
        <a:font script="Guru" typeface="Raavi"/>
        <a:font script="Cans" typeface="Euphemia"/>
        <a:font script="Cher" typeface="Plantagenet Cherokee"/>
        <a:font script="Yiii" typeface="Microsoft Yi Baiti"/>
        <a:font script="Tibt" typeface="Microsoft Himalaya"/>
        <a:font script="Thaa" typeface="MV Boli"/>
        <a:font script="Deva" typeface="Mangal"/>
        <a:font script="Telu" typeface="Gautami"/>
        <a:font script="Taml" typeface="Latha"/>
        <a:font script="Syrc" typeface="Estrangelo Edessa"/>
        <a:font script="Orya" typeface="Kalinga"/>
        <a:font script="Mlym" typeface="Kartika"/>
        <a:font script="Laoo" typeface="DokChampa"/>
        <a:font script="Sinh" typeface="Iskoola Pota"/>
        <a:font script="Mong" typeface="Mongolian Baiti"/>
        <a:font script="Viet" typeface="Times New Roman"/>
        <a:font script="Uigh" typeface="Microsoft Uighur"/>
        <a:font script="Geor" typeface="Sylfaen"/>
        <a:font script="Armn" typeface="Arial"/>
        <a:font script="Bugi" typeface="Leelawadee UI"/>
        <a:font script="Bopo" typeface="Microsoft JhengHei"/>
        <a:font script="Java" typeface="Javanese Text"/>
        <a:font script="Lisu" typeface="Segoe UI"/>
        <a:font script="Mymr" typeface="Myanmar Text"/>
        <a:font script="Nkoo" typeface="Ebrima"/>
        <a:font script="Olck" typeface="Nirmala UI"/>
        <a:font script="Osma" typeface="Ebrima"/>
        <a:font script="Phag" typeface="Phagspa"/>
        <a:font script="Syrn" typeface="Estrangelo Edessa"/>
        <a:font script="Syrj" typeface="Estrangelo Edessa"/>
        <a:font script="Syre" typeface="Estrangelo Edessa"/>
        <a:font script="Sora" typeface="Nirmala UI"/>
        <a:font script="Tale" typeface="Microsoft Tai Le"/>
        <a:font script="Talu" typeface="Microsoft New Tai Lue"/>
        <a:font script="Tfng" typeface="Ebrima"/>
      </a:majorFont>
      <a:minorFont>
        <a:latin typeface="Aptos" panose="02110004020202020204"/>
        <a:ea typeface=""/>
        <a:cs typeface=""/>
        <a:font script="Jpan" typeface="游明朝"/>
        <a:font script="Hang" typeface="맑은 고딕"/>
        <a:font script="Hans" typeface="等线"/>
        <a:font script="Hant" typeface="新細明體"/>
        <a:font script="Arab" typeface="Arial"/>
        <a:font script="Hebr" typeface="Arial"/>
        <a:font script="Thai" typeface="Cordia New"/>
        <a:font script="Ethi" typeface="Nyala"/>
        <a:font script="Beng" typeface="Vrinda"/>
        <a:font script="Gujr" typeface="Shruti"/>
        <a:font script="Khmr" typeface="DaunPenh"/>
        <a:font script="Knda" typeface="Tunga"/>
        <a:font script="Guru" typeface="Raavi"/>
        <a:font script="Cans" typeface="Euphemia"/>
        <a:font script="Cher" typeface="Plantagenet Cherokee"/>
        <a:font script="Yiii" typeface="Microsoft Yi Baiti"/>
        <a:font script="Tibt" typeface="Microsoft Himalaya"/>
        <a:font script="Thaa" typeface="MV Boli"/>
        <a:font script="Deva" typeface="Mangal"/>
        <a:font script="Telu" typeface="Gautami"/>
        <a:font script="Taml" typeface="Latha"/>
        <a:font script="Syrc" typeface="Estrangelo Edessa"/>
        <a:font script="Orya" typeface="Kalinga"/>
        <a:font script="Mlym" typeface="Kartika"/>
        <a:font script="Laoo" typeface="DokChampa"/>
        <a:font script="Sinh" typeface="Iskoola Pota"/>
        <a:font script="Mong" typeface="Mongolian Baiti"/>
        <a:font script="Viet" typeface="Arial"/>
        <a:font script="Uigh" typeface="Microsoft Uighur"/>
        <a:font script="Geor" typeface="Sylfaen"/>
        <a:font script="Armn" typeface="Arial"/>
        <a:font script="Bugi" typeface="Leelawadee UI"/>
        <a:font script="Bopo" typeface="Microsoft JhengHei"/>
        <a:font script="Java" typeface="Javanese Text"/>
        <a:font script="Lisu" typeface="Segoe UI"/>
        <a:font script="Mymr" typeface="Myanmar Text"/>
        <a:font script="Nkoo" typeface="Ebrima"/>
        <a:font script="Olck" typeface="Nirmala UI"/>
        <a:font script="Osma" typeface="Ebrima"/>
        <a:font script="Phag" typeface="Phagspa"/>
        <a:font script="Syrn" typeface="Estrangelo Edessa"/>
        <a:font script="Syrj" typeface="Estrangelo Edessa"/>
        <a:font script="Syre" typeface="Estrangelo Edessa"/>
        <a:font script="Sora" typeface="Nirmala UI"/>
        <a:font script="Tale" typeface="Microsoft Tai Le"/>
        <a:font script="Talu" typeface="Microsoft New Tai Lue"/>
        <a:font script="Tfng" typeface="Ebrima"/>
      </a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="Office">
      <a:fillStyleLst>
        <a:solidFill>
          <a:schemeClr val="phClr"/>
        </a:solidFill>
        <a:gradFill rotWithShape="1">
          <a:gsLst>
            <a:gs pos="0">
              <a:schemeClr val="phClr">
                <a:lumMod val="110000"/>
                <a:satMod val="105000"/>
                <a:tint val="67000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="50000">
              <a:schemeClr val="phClr">
                <a:lumMod val="105000"/>
                <a:satMod val="103000"/>
                <a:tint val="73000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="100000">
              <a:schemeClr val="phClr">
                <a:lumMod val="105000"/>
                <a:satMod val="109000"/>
                <a:tint val="81000"/>
              </a:schemeClr>
            </a:gs>
          </a:gsLst>
          <a:lin ang="5400000" scaled="0"/>
        </a:gradFill>
        <a:gradFill rotWithShape="1">
          <a:gsLst>
            <a:gs pos="0">
              <a:schemeClr val="phClr">
                <a:satMod val="103000"/>
                <a:lumMod val="102000"/>
                <a:tint val="94000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="50000">
              <a:schemeClr val="phClr">
                <a:satMod val="110000"/>
                <a:lumMod val="100000"/>
                <a:shade val="100000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="100000">
              <a:schemeClr val="phClr">
                <a:lumMod val="99000"/>
                <a:satMod val="120000"/>
                <a:shade val="78000"/>
              </a:schemeClr>
            </a:gs>
          </a:gsLst>
          <a:lin ang="5400000" scaled="0"/>
        </a:gradFill>
      </a:fillStyleLst>
      <a:lnStyleLst>
        <a:ln w="6350" cap="flat" cmpd="sng" algn="ctr">
          <a:solidFill>
            <a:schemeClr val="phClr"/>
          </a:solidFill>
          <a:prstDash val="solid"/>
          <a:miter lim="800000"/>
        </a:ln>
        <a:ln w="12700" cap="flat" cmpd="sng" algn="ctr">
          <a:solidFill>
            <a:schemeClr val="phClr"/>
          </a:solidFill>
          <a:prstDash val="solid"/>
          <a:miter lim="800000"/>
        </a:ln>
        <a:ln w="19050" cap="flat" cmpd="sng" algn="ctr">
          <a:solidFill>
            <a:schemeClr val="phClr"/>
          </a:solidFill>
          <a:prstDash val="solid"/>
          <a:miter lim="800000"/>
        </a:ln>
      </a:lnStyleLst>
      <a:effectStyleLst>
        <a:effectStyle>
          <a:effectLst/>
        </a:effectStyle>
        <a:effectStyle>
          <a:effectLst/>
        </a:effectStyle>
        <a:effectStyle>
          <a:effectLst>
            <a:outerShdw blurRad="57150" dist="19050" dir="5400000" algn="ctr" rotWithShape="0">
              <a:srgbClr val="000000">
                <a:alpha val="63000"/>
              </a:srgbClr>
            </a:outerShdw>
          </a:effectLst>
        </a:effectStyle>
      </a:effectStyleLst>
      <a:bgFillStyleLst>
        <a:solidFill>
          <a:schemeClr val="phClr"/>
        </a:solidFill>
        <a:solidFill>
          <a:schemeClr val="phClr">
            <a:tint val="95000"/>
            <a:satMod val="170000"/>
          </a:schemeClr>
        </a:solidFill>
        <a:gradFill rotWithShape="1">
          <a:gsLst>
            <a:gs pos="0">
              <a:schemeClr val="phClr">
                <a:tint val="93000"/>
                <a:satMod val="150000"/>
                <a:shade val="98000"/>
                <a:lumMod val="102000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="50000">
              <a:schemeClr val="phClr">
                <a:tint val="98000"/>
                <a:satMod val="130000"/>
                <a:shade val="90000"/>
                <a:lumMod val="103000"/>
              </a:schemeClr>
            </a:gs>
            <a:gs pos="100000">
              <a:schemeClr val="phClr">
                <a:shade val="63000"/>
                <a:satMod val="120000"/>
              </a:schemeClr>
            </a:gs>
          </a:gsLst>
          <a:lin ang="5400000" scaled="0"/>
        </a:gradFill>
      </a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
  <a:objectDefaults/>
  <a:extraClrSchemeLst/>
  <a:extLst>
    <a:ext uri="{05A4C25C-085E-4340-85A3-A5531E510DB2}">
      <thm15:themeFamily xmlns:thm15="http://schemas.microsoft.com/office/thememl/2012/main" name="Office Theme" id="{2E142A2C-CD16-42D6-873A-C26D2A0506FA}" vid="{1BDDFF52-6CD6-40A5-AB3C-68EB2F1E4D0A}"/>
    </a:ext>
  </a:extLst>
</a:theme>
"#;

/// Writes the OOXML package as a ZIP with deflate-compressed entries
/// (method 8). Central-directory records carry the same CRC and compressed/
/// uncompressed sizes as their local file headers.
fn zip_deflate_entries(entries: Vec<(String, Vec<u8>)>) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut records = Vec::new();
    for (name, data) in entries {
        let offset = u32::try_from(output.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "DOCX archive too large"))?;
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "DOCX entry name too long"))?;
        let size = u32::try_from(data.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "DOCX entry too large"))?;
        let crc = crc32(&data);
        let compressed = miniz_oxide::deflate::compress_to_vec(&data, 6);
        let compressed_size = u32::try_from(compressed.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "DOCX entry too large"))?;

        push_u32_le(&mut output, 0x0403_4b50);
        push_u16_le(&mut output, 20);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 8); // compression method 8: deflate
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 33);
        push_u32_le(&mut output, crc);
        push_u32_le(&mut output, compressed_size);
        push_u32_le(&mut output, size);
        push_u16_le(&mut output, name_len);
        push_u16_le(&mut output, 0);
        output.extend_from_slice(name_bytes);
        output.extend_from_slice(&compressed);

        records.push(ZipEntryRecord {
            name,
            crc,
            compressed_size,
            size,
            offset,
        });
    }

    let central_directory_offset = u32::try_from(output.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "DOCX central directory offset too large",
        )
    })?;
    for record in &records {
        let name_bytes = record.name.as_bytes();
        let name_len = u16::try_from(name_bytes.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "DOCX entry name too long"))?;
        push_u32_le(&mut output, 0x0201_4b50);
        push_u16_le(&mut output, 20);
        push_u16_le(&mut output, 20);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 8);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 33);
        push_u32_le(&mut output, record.crc);
        push_u32_le(&mut output, record.compressed_size);
        push_u32_le(&mut output, record.size);
        push_u16_le(&mut output, name_len);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 0);
        push_u16_le(&mut output, 0);
        push_u32_le(&mut output, 0);
        push_u32_le(&mut output, record.offset);
        output.extend_from_slice(name_bytes);
    }
    let central_directory_size = u32::try_from(output.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "DOCX central directory size too large",
        )
    })? - central_directory_offset;
    let entry_count = u16::try_from(records.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "too many DOCX entries"))?;

    push_u32_le(&mut output, 0x0605_4b50);
    push_u16_le(&mut output, 0);
    push_u16_le(&mut output, 0);
    push_u16_le(&mut output, entry_count);
    push_u16_le(&mut output, entry_count);
    push_u32_le(&mut output, central_directory_size);
    push_u32_le(&mut output, central_directory_offset);
    push_u16_le(&mut output, 0);

    Ok(output)
}

struct ZipEntryRecord {
    name: String,
    crc: u32,
    compressed_size: u32,
    size: u32,
    offset: u32,
}

fn push_u16_le(output: &mut Vec<u8>, value: u16) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn push_u32_le(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// Exports the rendered Markdown layout as a PNG/JPEG snapshot.
///
/// Unlike the previous ASCII-only 8x8 bitmap renderer, this reuses the PDF
/// layout IR ([`build_layout_ir`]) and the `markion-pdf` cosmic-text font
/// pipeline (bundled Noto Sans SC for CJK plus system fonts), so CJK text
/// renders as real glyphs and headings/code/tables keep the same typography
/// as PDF export. The document flows into one tall, continuous image.
pub(crate) fn write_image_export(
    path: &Path,
    document: &MarkdownDocument,
    settings: &ExportPreferences,
    format: image::ImageFormat,
) -> io::Result<()> {
    let base_dir = document.path().and_then(Path::parent);
    let ir = build_layout_ir(
        document,
        &settings.pdf,
        base_dir,
        &HashMap::new(),
        LayoutTarget::Snapshot,
    );
    let image =
        markion_pdf::render_snapshot(&ir, markion_pdf::DEFAULT_SCALE).map_err(io::Error::other)?;
    let mut dynamic = image::DynamicImage::ImageRgba8(image);
    // JPEG has no alpha channel; flatten the (already opaque) RGBA snapshot
    // onto RGB8 or the encoder rejects the color type.
    if format == image::ImageFormat::Jpeg {
        dynamic = dynamic.to_rgb8().into();
    }
    dynamic
        .save_with_format(path, format)
        .map_err(io::Error::other)
}

/// Test helper: extracts one entry from a hand-written DOCX ZIP by walking
/// local file headers, inflating deflate (method 8) payloads. Used by the
/// package-structure tests in this module and in `lib.rs`.
#[cfg(test)]
pub(crate) fn read_zip_entry(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let mut cursor = 0usize;
    while cursor + 30 <= bytes.len() && bytes[cursor..cursor + 4] == [0x50, 0x4b, 0x03, 0x04] {
        let read_u16 = |offset: usize| {
            u16::from_le_bytes([bytes[cursor + offset], bytes[cursor + offset + 1]])
        };
        let read_u32 = |offset: usize| {
            u32::from_le_bytes(
                bytes[cursor + offset..cursor + offset + 4]
                    .try_into()
                    .unwrap(),
            )
        };
        let method = read_u16(8);
        let compressed_size = read_u32(18) as usize;
        let name_len = read_u16(26) as usize;
        let extra_len = read_u16(28) as usize;
        let name_start = cursor + 30;
        let entry_name = std::str::from_utf8(&bytes[name_start..name_start + name_len]).ok()?;
        let data_start = name_start + name_len + extra_len;
        if entry_name == name {
            let payload = &bytes[data_start..data_start + compressed_size];
            return match method {
                0 => Some(payload.to_vec()),
                8 => miniz_oxide::inflate::decompress_to_vec(payload).ok(),
                _ => None,
            };
        }
        cursor = data_start + compressed_size;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MarkdownDocument;
    use markion_pdf;

    fn docx_parts(document: &MarkdownDocument) -> Vec<u8> {
        build_docx_bytes(document, &DocxExportOptions::default(), &HashMap::new())
            .expect("DOCX package build")
    }

    fn entry<'a>(bytes: &'a [u8], name: &str) -> String {
        let data = read_zip_entry(bytes, name).unwrap_or_else(|| panic!("missing part {name}"));
        String::from_utf8(data).expect("part is UTF-8")
    }

    #[test]
    fn docx_report_has_editable_front_matter_numbering_and_body() {
        let doc = MarkdownDocument::from_text(
            "# 封面 & Title\n\n> **第一行**  \n> 下一行\n\n## 正文\n\n说明\n$$\n\\frac{1}{x}\n$$\n\n1. 文字 $a+b$\n2. 二\n\n> [!NOTE]\n> 说明\n\n## 讨论",
        );
        let cache = doc.preview_blocks_shared();
        let mut options = DocxExportOptions::default();
        options.apply_preset(crate::WordPreset::Report);
        options.layout.cover_subtitle = "副标题 <sample>".into();
        options.layout.font = Some("Test & Font".into());
        options.layout.chapter_breaks = true;
        let bytes = build_docx_bytes(&doc, &options, &HashMap::new()).unwrap();
        for name in [
            "word/document.xml",
            "word/styles.xml",
            "word/settings.xml",
            "word/_rels/document.xml.rels",
            "word/header.xml",
            "word/footer.xml",
            "[Content_Types].xml",
        ] {
            let text = entry(&bytes, name);
            roxmltree::Document::parse(&text).unwrap();
        }
        let xml = entry(&bytes, "word/document.xml");
        assert_eq!(xml.matches("封面 &amp; Title").count(), 1);
        assert!(xml.contains("副标题 &lt;sample&gt;"));
        assert!(xml.find("第一行").unwrap() < xml.find(" TOC ").unwrap());
        assert_eq!(xml.matches("<w:sectPr>").count(), 3);
        assert_eq!(xml.matches("<w:pgNumType").count(), 1);
        assert_eq!(xml.matches("<w:footerReference").count(), 1);
        assert!(entry(&bytes, "word/footer.xml").contains(" PAGE "));
        assert_eq!(xml.matches(" PAGEREF ").count(), 2);
        assert_eq!(xml.matches("<w:bookmarkStart").count(), 2);
        assert!(xml.contains("<w:pageBreakBefore/>"));
        assert_eq!(xml.matches("<m:oMath>").count(), 2);
        assert_eq!(xml.matches("<m:oMathPara>").count(), 1);
        assert_eq!(xml.matches("<w:numPr>").count(), 2);
        assert!(xml.contains("EFF6FF") && xml.contains(r#"w:firstLineChars="200""#));
        let styles = entry(&bytes, "word/styles.xml");
        assert!(styles.contains("Test &amp; Font") && styles.contains(r#"w:line="360""#));
        assert!(Arc::ptr_eq(&cache, &doc.preview_blocks_shared()));
    }

    #[test]
    fn docx_uses_authored_grid_and_table_overrides_with_editable_fields() {
        let doc = MarkdownDocument::from_text(
            "<!-- markion-cols:30,70 -->\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n$$\nx^2\n$$",
        );
        let mut options = DocxExportOptions::default();
        options.apply_preset(crate::WordPreset::Compact);
        options.layout.repeat_header = false;
        options.layout.header_fill = false;
        options.layout.captions = true;
        options.layout.equation_numbers = true;
        options.layout.cell_x_pt = 9;
        let bytes = build_docx_bytes(&doc, &options, &HashMap::new()).unwrap();
        let xml = entry(&bytes, "word/document.xml");
        assert!(xml.contains(r#"<w:gridCol w:w="2708"/><w:gridCol w:w="6318"/>"#));
        assert!(xml.contains(r#"<w:left w:w="180""#));
        assert!(xml.contains(r#"<w:top w:w="40""#));
        assert!(!xml.contains("<w:tblHeader/>") && !xml.contains("21466D"));
        assert_eq!(xml.matches("<w:cantSplit/>").count(), 2);
        assert!(
            xml.contains(" SEQ Table ")
                && xml.contains(" SEQ Equation ")
                && xml.contains("<m:oMath>")
        );
    }

    #[test]
    fn docx_template_import_is_picture_only_and_invalid_input_preserves_destination() {
        let dir = tempfile::tempdir().unwrap();
        let art = dir.path().join("art.png");
        let template = dir.path().join("sample.docx");
        let dest = dir.path().join("result.docx");
        image::RgbaImage::new(4, 6).save(&art).unwrap();
        let source = MarkdownDocument::from_text("# Confidential old title\n\nOriginal body");
        let mut options = DocxExportOptions::default();
        options.layout.cover = true;
        options.layout.cover_template = Some(art.display().to_string());
        write_docx(&template, &source, &options, &HashMap::new()).unwrap();
        options.layout.cover_template = Some(template.display().to_string());
        let doc = MarkdownDocument::from_text("# New document\n\n## Start\n\nBody");
        write_docx(&dest, &doc, &options, &HashMap::new()).unwrap();
        let bytes = fs::read(&dest).unwrap();
        let xml = entry(&bytes, "word/document.xml");
        assert!(xml.contains("<wp:anchor") && xml.contains("New document"));
        assert!(!xml.contains("Confidential") && !xml.contains("Original body"));
        assert_eq!(
            read_zip_entry(&bytes, "word/media/cover.png").unwrap(),
            fs::read(&art).unwrap()
        );
        fs::write(&template, docx_parts(&doc)).unwrap();
        assert!(write_docx(&dest, &doc, &options, &HashMap::new()).is_err());
        assert_eq!(fs::read(dest).unwrap(), bytes);
    }

    #[test]
    fn docx_editable_diagram_fits_its_own_section_after_portrait_contents() {
        let document = MarkdownDocument::from_text(
            "# Report\n\nBefore\n\n~~~mermaid\nflowchart TD\n\
             A[Office documents] --> B{Document type}\n\
             B -->|Text| C[Extract native PDF text]\n\
             B -->|Image| D[Recognize screenshots]\n\
             B -->|Scan| E[Recognize scanned pages]\n\
             B -->|Table| F[Analyze complex tables]\n\
             B -->|Chart| G[Parse flowcharts and diagrams]\n\
             C --> H[Combine results]\nD --> H\nE --> H\nF --> H\nG --> H\n\
             H --> I[Output]\n~~~\n\nAfter",
        );
        let w = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
        for (rotate, captions) in [(true, false), (false, false), (true, true)] {
            let mut options = DocxExportOptions {
                toc: true,
                ..Default::default()
            };
            options.layout.landscape = rotate;
            options.layout.captions = captions;
            let bytes = build_docx_bytes(&document, &options, &HashMap::new()).unwrap();
            let xml = entry(&bytes, "word/document.xml");
            let doc = roxmltree::Document::parse(&xml).unwrap();
            let body = doc.root_element().first_element_child().unwrap();
            let sections: Vec<_> = doc
                .descendants()
                .filter(|n| n.has_tag_name((w, "sectPr")))
                .collect();
            assert_eq!(sections.len(), if rotate { 4 } else { 2 });
            for (i, section) in sections.iter().enumerate() {
                if section.parent() != Some(body) {
                    let ppr = section.parent().unwrap();
                    assert!(ppr.has_tag_name((w, "pPr")));
                    let p = ppr.parent().unwrap();
                    assert!(p.has_tag_name((w, "p")));
                    assert_eq!(p.parent(), Some(body), "section break inside a drawing");
                }
                let page = section
                    .children()
                    .find(|n| n.has_tag_name((w, "pgSz")))
                    .unwrap();
                assert_eq!(
                    page.attribute((w, "orient")) == Some("landscape"),
                    rotate && i == 2
                );
            }
            let canvas = doc
                .descendants()
                .find(|n| n.tag_name().name() == "wpc")
                .unwrap();
            assert!(
                canvas
                    .descendants()
                    .any(|n| n.tag_name().name() == "cNvCnPr")
            );
            let figure = canvas
                .ancestors()
                .find(|n| n.parent() == Some(body))
                .unwrap();
            let section = sections[if rotate { 2 } else { 1 }];
            if rotate && !captions {
                assert!(section.ancestors().any(|n| n == figure));
            }
            let dim = |tag, attr| {
                section
                    .children()
                    .find(|n| n.has_tag_name((w, tag)))
                    .unwrap()
                    .attribute((w, attr))
                    .unwrap()
                    .parse::<u32>()
                    .unwrap()
            };
            let width = dim("pgSz", "w") - dim("pgMar", "left") - dim("pgMar", "right");
            let height = dim("pgSz", "h") - dim("pgMar", "top") - dim("pgMar", "bottom");
            let sizes: Vec<_> = figure
                .descendants()
                .filter(|n| n.tag_name().name() == "extent")
                .map(|n| {
                    (
                        n.attribute("cx").unwrap().parse::<u32>().unwrap(),
                        n.attribute("cy").unwrap().parse::<u32>().unwrap(),
                    )
                })
                .collect();
            assert_eq!(sizes.len(), 2);
            assert_eq!(sizes[0], sizes[1]);
            // One twip is 635 English Metric Units.
            assert!(sizes[0].0 <= width * 635 && sizes[0].1 <= height * 635);
        }
    }

    #[test]
    fn docx_landscape_keeps_the_preceding_heading_and_resumes_page_numbers() {
        let mut state = DocxRenderState::default();
        state.layout.page_numbers = true;
        state.push_paragraph(None, None, None, &docx_plain_runs("Body"));
        let mut text = RichText::default();
        text.text = "Diagram".to_string();
        state.heading(2, &text);
        state.orientation(true);
        state.figure(&docx_plain_runs("Drawing"));
        state.orientation(false);
        state.push_paragraph(None, None, None, &docx_plain_runs("After"));
        let xml = format!("{}{}", state.body, state.section(false));
        let boundary = xml.find("</w:sectPr>").unwrap();
        assert!(boundary < xml.find("Diagram").unwrap());
        assert!(xml.find("landscape").unwrap() < xml.find("Drawing").unwrap());
        assert!(xml.find("landscape").unwrap() < xml.find("After").unwrap());
        assert_eq!(xml.matches("<w:pgNumType").count(), 1);
    }

    #[test]
    fn docx_export_keeps_quoted_thematic_breaks_between_paragraphs() {
        for prefix in ["", "> [!TIP]\n"] {
            let doc =
                MarkdownDocument::from_text(format!("{prefix}> Before\n>\n> ---\n>\n> After"));
            let xml = entry(&docx_parts(&doc), "word/document.xml");
            let before = xml.find(">Before</w:t>").unwrap();
            let rule = xml.find("<w:bottom w:val=\"single\"").unwrap();
            let after = xml.find(">After</w:t>").unwrap();
            assert!(before < rule && rule < after);
        }
    }

    #[test]
    fn issue_34_url_shaped_labels_keep_the_authored_destination() {
        let destination = "https://destination.example.test/chapter";
        for label in [
            "https://label.example.test/article",
            "www.label.example.test/article",
        ] {
            let doc = MarkdownDocument::from_text(format!("[{label}]({destination})"));
            let expected = format!("<p><a href=\"{destination}\">{label}</a></p>\n");
            assert_eq!(doc.render_html_fragment(), expected);
            let blocks = doc.preview_blocks();
            let PreviewBlock::Paragraph { text, .. } = &blocks[0] else {
                panic!("expected linked paragraph");
            };
            assert_eq!(text.text, label);
            assert_eq!(text.spans[0].link.as_deref(), Some(destination));
            let relationships = entry(&docx_parts(&doc), "word/_rels/document.xml.rels");
            assert!(relationships.contains(&format!("Target=\"{destination}\"")));
            assert!(!relationships.contains("label.example.test"));
            assert!(
                doc.render_latex_document()
                    .contains(&format!("\\href{{{destination}}}{{{label}}}"))
            );
        }
    }

    /// Package-structure validation shared by the DOCX tests: the ZIP magic,
    /// the core part inventory every producer (built-in writer or pandoc)
    /// must carry, and style-reference resolution — every `w:pStyle` referenced
    /// from `word/document.xml` must be defined in `word/styles.xml`.
    fn assert_openable_docx_package(bytes: &[u8]) {
        assert!(bytes.len() > 4, "package too small");
        assert_eq!(&bytes[0..2], b"PK", "DOCX must be a ZIP package");
        const CORE_PARTS: [&str; 4] = [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/document.xml",
            "word/styles.xml",
        ];
        for part in CORE_PARTS {
            assert!(
                read_zip_entry(bytes, part).is_some(),
                "missing package part {part}"
            );
        }

        let document_xml = entry(bytes, "word/document.xml");
        let styles_xml = entry(bytes, "word/styles.xml");
        let mut rest = document_xml.as_str();
        while let Some(start) = rest.find("<w:pStyle w:val=\"") {
            let value_start = start + "<w:pStyle w:val=\"".len();
            let value_end = rest[value_start..].find('"').unwrap() + value_start;
            let style = &rest[value_start..value_end];
            assert!(
                styles_xml.contains(&format!("w:styleId=\"{style}\"")),
                "style {style} referenced but not defined"
            );
            rest = &rest[value_end..];
        }
    }

    /// Minimal package check tolerant of foreign ZIP layouts (pandoc may set
    /// data-descriptor flags our local-header walker does not parse): PK magic
    /// plus the core part names, which ZIP archives always store uncompressed.
    fn assert_docx_part_names_present(bytes: &[u8]) {
        assert!(bytes.len() > 4, "package too small");
        assert_eq!(&bytes[0..2], b"PK", "DOCX must be a ZIP package");
        for part in [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/document.xml",
            "word/styles.xml",
        ] {
            assert!(
                bytes
                    .windows(part.len())
                    .any(|window| window == part.as_bytes()),
                "missing package part {part}"
            );
        }
    }

    /// Regression: a hand-rolled theme with an under-populated `bgFillStyleLst`
    /// made Word reject every exported package as corrupt (2026-08). The theme
    /// is now pandoc's battle-tested Office theme embedded verbatim; pin the
    /// style-matrix lists Word validates strictly.
    #[test]
    fn theme_part_carries_complete_style_matrix() {
        let doc = MarkdownDocument::from_text("# t\n\nx");
        let theme = entry(&docx_parts(&doc), "word/theme/theme1.xml");
        for list in [
            "<a:fillStyleLst>",
            "<a:lnStyleLst>",
            "<a:effectStyleLst>",
            "<a:bgFillStyleLst>",
        ] {
            assert!(theme.contains(list), "theme missing {list}");
        }
        let bg = theme.split("<a:bgFillStyleLst>").nth(1).unwrap();
        let bg = bg.split("</a:bgFillStyleLst>").next().unwrap();
        let fills = [
            "<a:solidFill>",
            "<a:gradFill",
            "<a:blipFill",
            "<a:pattFill",
            "<a:grpFill",
            "<a:noFill",
        ]
        .iter()
        .map(|tag| bg.matches(tag).count())
        .sum::<usize>();
        assert!(
            fills >= 3,
            "bgFillStyleLst needs at least three fills for Word"
        );
    }

    #[test]
    #[ignore] // requires pandoc; run explicitly with `cargo test -- --ignored`
    fn engine_and_fallback_both_produce_openable_packages() {
        let exporter = DocxExporter::new();
        if !exporter.check_pandoc_available() {
            return;
        }
        let source =
            "# Fixture\n\nBody with **bold** and a [link](https://example.com).\n\n- one\n- two\n";
        let settings = ExportPreferences::default();
        let engine_bytes =
            engine_docx(source, &settings, None).expect("pandoc engine export should succeed");
        assert_docx_part_names_present(&engine_bytes);

        let document = MarkdownDocument::from_text(source);
        let fallback_bytes = docx_parts(&document);
        assert_openable_docx_package(&fallback_bytes);
    }

    #[test]
    fn package_contains_all_required_parts() {
        let document = MarkdownDocument::from_text("# Hi\n\nBody");
        let bytes = docx_parts(&document);
        const PARTS: [&str; 10] = [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/core.xml",
            "word/document.xml",
            "word/_rels/document.xml.rels",
            "word/styles.xml",
            "word/numbering.xml",
            "word/settings.xml",
            "word/fontTable.xml",
            "word/theme/theme1.xml",
        ];
        for part in PARTS {
            assert!(
                read_zip_entry(&bytes, part).is_some(),
                "missing package part {part}"
            );
        }
    }

    #[test]
    fn every_referenced_style_resolves() {
        let document = MarkdownDocument::from_text(
            "# H1\n\n## H2\n\n### H3\n\n#### H4\n\n##### H5\n\n###### H6\n\n> quote\n\n```rust\nfn main() {}\n```\n\n[link](https://example.com)",
        );
        let bytes = docx_parts(&document);
        assert_openable_docx_package(&bytes);
        let styles_xml = entry(&bytes, "word/styles.xml");

        for style in ["Normal", "Title", "Quote", "CodeBlock", "Hyperlink"] {
            assert!(
                styles_xml.contains(&format!("w:styleId=\"{style}\"")),
                "style {style} not defined"
            );
        }
    }

    #[test]
    fn headings_keep_all_six_levels() {
        let document =
            MarkdownDocument::from_text("# A\n\n## B\n\n### C\n\n#### D\n\n##### E\n\n###### F\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        for level in 1..=6 {
            assert!(
                document_xml.contains(&format!("<w:pStyle w:val=\"Heading{level}\"/>")),
                "Heading{level} missing"
            );
        }
    }

    #[test]
    fn docx_front_matter_title_is_confined_to_properties_and_requested_cover() {
        let document = MarkdownDocument::from_text(
            "---\ntitle: My Paper\ntags: [private-tag]\n---\n# Article\n\nBody",
        );
        let mut options = DocxExportOptions {
            toc: true,
            ..Default::default()
        };
        for cover in [false, true] {
            options.layout.cover = cover;
            let bytes = build_docx_bytes(&document, &options, &HashMap::new()).unwrap();
            let xml = entry(&bytes, "word/document.xml");
            assert_eq!(xml.matches("My Paper").count(), usize::from(cover));
            assert_eq!(
                xml.matches(r#"<w:pStyle w:val="Title"/>"#).count(),
                usize::from(cover)
            );
            assert!(!xml.contains("private-tag"));
            assert!(xml.contains(r#"<w:pStyle w:val="TOC1"/>"#));
            assert_eq!(xml.matches("Article").count(), 2);
            assert!(entry(&bytes, "docProps/core.xml").contains("<dc:title>My Paper</dc:title>"));
        }
    }

    #[test]
    fn inline_styles_and_hyperlink_survive() {
        let document = MarkdownDocument::from_text(
            "**bold** *italic* ~~gone~~ `code` ==marked== H~2~O x^2^ [site](https://example.com/?a=1&b=2)",
        );
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:b/>"));
        assert!(document_xml.contains("<w:i/>"));
        assert!(document_xml.contains("<w:strike/>"));
        assert!(document_xml.contains("<w:highlight w:val=\"yellow\"/>"));
        assert!(document_xml.contains("<w:vertAlign w:val=\"superscript\"/>"));
        assert!(document_xml.contains("<w:vertAlign w:val=\"subscript\"/>"));
        assert!(document_xml.contains("<w:rFonts w:ascii=\"Consolas\""));
        assert!(document_xml.contains("<w:hyperlink r:id=\"rId100\">"));
        assert!(document_xml.contains("<w:rStyle w:val=\"Hyperlink\"/>"));

        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert!(rels.contains("Target=\"https://example.com/?a=1&amp;b=2\""));
        assert!(rels.contains("TargetMode=\"External\""));
    }

    #[test]
    fn issue_85_html_row_headers_do_not_repeat_body_rows() {
        let document = MarkdownDocument::from_text(
            "<table>\n<thead><tr><th>Item</th><th>Units</th></tr></thead>\n<tbody>\n<tr><th scope=\"row\">Amber</th><td>24</td></tr>\n<tr><td>Blue</td><td>13</td></tr>\n</tbody>\n</table>",
        );
        let xml = entry(&docx_parts(&document), "word/document.xml");
        assert_eq!(xml.matches("<w:tblHeader/>").count(), 1, "{xml}");
        let amber = xml.find(">Amber</w:t>").unwrap();
        let row_start = xml[..amber].rfind("<w:tr>").unwrap();
        assert!(!xml[row_start..amber].contains("<w:tblHeader/>"));
        let row_end = xml[amber..].find("</w:tr>").unwrap() + amber;
        assert!(xml[row_start..row_end].contains("<w:b/>"));
    }

    #[test]
    fn issue_78_styled_link_label_is_one_docx_hyperlink() {
        let document = MarkdownDocument::from_text(
            "Read [the *quick* guide](https://example.invalid/guide) today.",
        );
        let bytes = docx_parts(&document);
        let xml = entry(&bytes, "word/document.xml");
        assert_eq!(xml.matches("<w:hyperlink ").count(), 1, "{xml}");
        let start = xml.find("<w:hyperlink ").unwrap();
        let end = xml[start..].find("</w:hyperlink>").unwrap() + start;
        let hyperlink = &xml[start..end];
        assert!(hyperlink.matches("<w:r>").count() >= 3, "{hyperlink}");
        assert!(hyperlink.contains("<w:i/>"));

        let imported = markion_docx_import::import_docx(
            &bytes,
            markion_docx_import::ImportLimits::default(),
            markion_docx_import::CancellationToken::default(),
        )
        .unwrap()
        .render_markdown(|_| None)
        .unwrap();
        let links = pulldown_cmark::Parser::new(&imported)
            .filter(|event| {
                matches!(
                    event,
                    pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { .. })
                )
            })
            .count();
        assert_eq!(links, 1, "{imported}");

        let distinct = MarkdownDocument::from_text(
            "[one](https://example.invalid/guide) and [two](https://example.invalid/guide)",
        );
        let xml = entry(&docx_parts(&distinct), "word/document.xml");
        assert_eq!(xml.matches("<w:hyperlink ").count(), 2, "{xml}");
    }

    #[test]
    fn trailing_subscript_reaches_docx_vert_align() {
        let document = MarkdownDocument::from_text("H~2~");
        let document_xml = entry(&docx_parts(&document), "word/document.xml");
        assert!(
            document_xml.contains("<w:vertAlign w:val=\"subscript\"/>"),
            "trailing subscript must reach DOCX export, got {document_xml}"
        );
    }

    #[test]
    fn nested_inline_styles_compose_on_one_run() {
        let mut state = DocxRenderState::default();
        let rich = RichText::new(
            "bold italic".to_string(),
            vec![crate::model::InlineSpan {
                hard_break: false,
                text: "bold italic".to_string(),
                style: InlineStyle {
                    bold: true,
                    italic: true,
                    ..InlineStyle::default()
                },
                link: None,
                math: None,
                image: None,
                footnote: None,
            }],
        );
        let runs = state.rich_runs(&rich);
        assert!(runs.contains("<w:b/>"));
        assert!(runs.contains("<w:i/>"));
        // Both flags live in a single run, not split across runs.
        assert_eq!(runs.matches("<w:r>").count(), 1);
    }

    #[test]
    fn empty_link_target_falls_back_to_styled_text() {
        let mut state = DocxRenderState::default();
        let rich = RichText::new(
            "label".to_string(),
            vec![crate::model::InlineSpan {
                hard_break: false,
                text: "label".to_string(),
                style: InlineStyle::default(),
                link: Some(String::new()),
                math: None,
                image: None,
                footnote: None,
            }],
        );
        let runs = state.rich_runs(&rich);
        assert!(!runs.contains("<w:hyperlink"));
        assert!(runs.contains(">label</w:t>"));
        assert!(state.links.is_empty());
    }

    #[test]
    fn nested_bullet_list_keeps_ilvl_depth() {
        let document = MarkdownDocument::from_text("- a\n  - b\n    - c\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:ilvl w:val=\"0\"/>"));
        assert!(document_xml.contains("<w:ilvl w:val=\"1\"/>"));
        assert!(document_xml.contains("<w:ilvl w:val=\"2\"/>"));
        assert!(document_xml.contains(&format!("<w:numId w:val=\"{DOCX_BULLET_NUM_ID}\"/>")));
        assert!(!document_xml.contains(">- a</w:t>"));

        let numbering = entry(&bytes, "word/numbering.xml");
        assert!(numbering.contains("<w:numFmt w:val=\"bullet\"/>"));
        // Nine levels per abstract numbering definition.
        let bullet_abstract = numbering
            .split("</w:abstractNum>")
            .next()
            .expect("bullet abstract numbering");
        assert_eq!(bullet_abstract.matches("<w:lvl ").count(), 9);
    }

    #[test]
    fn ordered_lists_are_auto_numbered_and_restart() {
        let document = MarkdownDocument::from_text("1. one\n2. two\n\nplain\n\n1. uno\n2. dos\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        let numbering = entry(&bytes, "word/numbering.xml");

        assert!(numbering.contains("<w:numFmt w:val=\"decimal\"/>"));
        // No literal "1. " marker text is emitted.
        assert!(!document_xml.contains(">1. one</w:t>"));
        // Two contiguous ordered groups get distinct numbering instances.
        assert!(document_xml.contains("<w:numId w:val=\"2\"/>"));
        assert!(document_xml.contains("<w:numId w:val=\"3\"/>"));
        assert!(numbering.contains("<w:abstractNum w:abstractNumId=\"1\">"));
        assert!(numbering.contains("<w:abstractNum w:abstractNumId=\"2\">"));
    }

    #[test]
    fn ordered_lists_preserve_start_at_top_level_and_nested_levels() {
        for source in [
            "5. Add water\n6. Start cooking\n",
            "1. Main\n\nprose\n\n5. Add water\n6. Start cooking\n",
            "1. Outer\n\n    5. Nested\n\n2. Next\n",
        ] {
            let document = MarkdownDocument::from_text(source);
            if source.starts_with("1. Outer") {
                let items = document
                    .preview_blocks()
                    .iter()
                    .filter_map(|block| match block {
                        PreviewBlock::ListItem { level, index, .. } => Some((*level, *index)),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(items, [(1, Some(1)), (2, Some(5)), (1, Some(2))]);
            }
            let numbering = entry(&docx_parts(&document), "word/numbering.xml");
            if source.starts_with('5') {
                assert!(numbering.contains("<w:lvl w:ilvl=\"0\"><w:start w:val=\"5\"/>"));
            }
            if source.starts_with("1. Main") {
                assert!(numbering.contains("<w:lvl w:ilvl=\"0\"><w:start w:val=\"5\"/>"));
            }
            if source.starts_with("1. Outer") {
                assert!(numbering.contains("<w:lvl w:ilvl=\"1\"><w:start w:val=\"5\"/>"));
                assert!(numbering.contains("<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/>"));
            }
        }
    }

    #[test]
    fn nested_bullet_does_not_split_enclosing_ordered_group() {
        let document = MarkdownDocument::from_text(
            "1. Fill pan\n   - Cover with lid\n2. Simmer rice\n3. Serve rice\n",
        );
        let document_xml = entry(&docx_parts(&document), "word/document.xml");
        assert_eq!(document_xml.matches("<w:numId w:val=\"2\"/>").count(), 3);
        assert!(document_xml.contains("<w:ilvl w:val=\"1\"/><w:numId w:val=\"1\"/>"));
    }

    #[test]
    fn task_items_keep_checkbox_prefix() {
        let document = MarkdownDocument::from_text("- [x] done\n- [ ] todo\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains(">[x] </w:t>"));
        assert!(document_xml.contains(">[ ] </w:t>"));
    }

    #[test]
    fn page_setup_is_a4_with_default_margins() {
        let document = MarkdownDocument::from_text("Body");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:pgSz w:w=\"11906\" w:h=\"16838\"/>"));
        assert!(document_xml.contains("w:top=\"1440\""));
        assert!(document_xml.contains("w:left=\"1440\""));
    }

    #[test]
    fn page_setup_honors_letter_and_legal_options() {
        let document = MarkdownDocument::from_text("Body");
        for (page_size, dims) in [
            (DocxPageSize::Letter, (12240, 15840)),
            (DocxPageSize::Legal, (12240, 20160)),
        ] {
            let options = DocxExportOptions {
                page_size,
                ..DocxExportOptions::default()
            };
            let bytes =
                build_docx_bytes(&document, &options, &HashMap::new()).expect("DOCX package build");
            let document_xml = entry(&bytes, "word/document.xml");
            assert!(
                document_xml.contains(&format!("<w:pgSz w:w=\"{}\" w:h=\"{}\"/>", dims.0, dims.1)),
                "{page_size:?} should drive w:pgSz"
            );
        }
    }

    #[test]
    fn text_fallback_image_policy_skips_embedding() {
        let dir = tempfile::tempdir().unwrap();
        write_png_fixture(&dir.path().join("diagram.png"), 2, 1);
        let md = dir.path().join("doc.md");
        fs::write(&md, "![diagram](diagram.png)").unwrap();
        let document = MarkdownDocument::open(&md).unwrap();
        let options = DocxExportOptions {
            image_policy: DocxImagePolicy::TextFallback,
            ..DocxExportOptions::default()
        };
        let bytes =
            build_docx_bytes(&document, &options, &HashMap::new()).expect("DOCX package build");
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("diagram: diagram.png"));
        assert!(!document_xml.contains("<w:drawing>"));
        assert!(read_zip_entry(&bytes, "word/media/image1.png").is_none());
    }

    #[test]
    fn docx_options_map_onto_engine_export_options() {
        let mut settings = ExportPreferences::default();
        settings.docx = DocxExportOptions {
            page_size: DocxPageSize::Letter,
            toc: true,
            image_policy: DocxImagePolicy::TextFallback,
            ..Default::default()
        };
        let options = docx_engine_options(&settings, Some(Path::new("/docs")));
        assert_eq!(options.page_size, typune_export::PageSize::Letter);
        assert!(options.toc);
        assert_eq!(options.resource_path.as_deref(), Some(Path::new("/docs")));
        // reference_doc resolves to the bundled template when unset (dev
        // builds) or None (packaged without assets); either way the mapping
        // must not panic.
        let _ = &options.reference_doc;

        let options = docx_engine_options(&ExportPreferences::default(), None);
        assert_eq!(options.page_size, typune_export::PageSize::A4);
        assert!(!options.toc);
        assert!(options.resource_path.is_none());
    }

    #[test]
    fn strip_local_images_rewrites_only_local_sources() {
        let source = "![a](pic.png)\n\n![r](https://example.com/x.png)\n\n![](local.jpg)\n\n![d](data:image/png;base64,AA)";
        let stripped = strip_local_images(source);
        assert!(stripped.contains("a: pic.png"));
        assert!(stripped.contains("![r](https://example.com/x.png)"));
        assert!(stripped.contains("Image: local.jpg"));
        assert!(stripped.contains("![d](data:image/png;base64,AA)"));
    }

    #[test]
    fn cjk_fonts_are_declared() {
        let document = MarkdownDocument::from_text("# 标题 AI\n\n正文 Word `code`");
        let bytes = docx_parts(&document);
        let styles_xml = entry(&bytes, "word/styles.xml");
        let doc_defaults = styles_xml
            .split("<w:style ")
            .next()
            .expect("docDefaults section");
        if cfg!(target_os = "windows") {
            let yahei = r#"w:ascii="Microsoft YaHei" w:hAnsi="Microsoft YaHei" w:eastAsia="Microsoft YaHei""#;
            assert!(doc_defaults.contains(yahei));
            // Document defaults, title and all six heading levels.
            assert_eq!(styles_xml.matches(yahei).count(), 8);
        } else {
            assert!(doc_defaults.contains(r#"w:eastAsia="DengXian""#));
            assert!(styles_xml.contains(r#"w:eastAsia="Microsoft YaHei""#));
        }
        assert!(styles_xml.contains(r#"w:ascii="Consolas""#));
        assert!(document_xml(&bytes).contains(r#"w:ascii="Consolas""#));
        assert!(document_xml(&bytes).contains("标题"));
    }

    fn document_xml(bytes: &[u8]) -> String {
        entry(bytes, "word/document.xml")
    }

    #[test]
    fn text_and_link_targets_are_escaped() {
        // Note: pulldown-cmark smart punctuation rewrites ASCII quotes in
        // prose, so the text side exercises `<`, `>`, `&`; the attribute side
        // exercises quotes and `&` inside the link target.
        let document =
            MarkdownDocument::from_text("a < b & c > d\n\n[x](https://a.com/?q=\"v\"&k=1)");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("a &lt; b &amp; c &gt; d"));
        assert!(!document_xml.contains("&b=2\""));
        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert!(rels.contains("Target=\"https://a.com/?q=&quot;v&quot;&amp;k=1\""));
    }

    #[test]
    fn link_targets_are_deduplicated() {
        let document =
            MarkdownDocument::from_text("[a](https://example.com) and [b](https://example.com)");
        let bytes = docx_parts(&document);
        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert_eq!(rels.matches("Target=\"https://example.com\"").count(), 1);
    }

    #[test]
    fn entries_are_deflate_compressed() {
        let document = MarkdownDocument::from_text("Body");
        let bytes = docx_parts(&document);
        // Local file header compression-method field (offset 8) is 8=deflate.
        assert_eq!(bytes[8..10], [8, 0]);
        assert!(entry(&bytes, "word/document.xml").contains("<w:body>"));
    }

    /// Minimal PNG header fixture: the embedder only reads IHDR dimensions;
    /// the bytes after the header are irrelevant for packaging.
    fn write_png_fixture(path: &Path, width: u32, height: u32) {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
        bytes.extend_from_slice(&[0; 4]);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn local_png_is_embedded_with_extent() {
        let dir = tempfile::tempdir().unwrap();
        write_png_fixture(&dir.path().join("diagram.png"), 2, 1);
        let md = dir.path().join("doc.md");
        fs::write(&md, "![diagram](diagram.png)").unwrap();
        let document = MarkdownDocument::open(&md).unwrap();
        let bytes = docx_parts(&document);

        let media = read_zip_entry(&bytes, "word/media/image1.png").expect("media part");
        assert!(media.starts_with(b"\x89PNG\r\n\x1a\n"));
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:drawing>"));
        // 2 px at 96 DPI = 19050 EMU; a narrow image keeps its natural size.
        assert!(document_xml.contains("cx=\"19050\""));
        assert!(document_xml.contains("descr=\"diagram\""));
        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert!(rels.contains("relationships/image\" Target=\"media/image1.png\""));
        let types = entry(&bytes, "[Content_Types].xml");
        assert!(types.contains("<Default Extension=\"png\" ContentType=\"image/png\"/>"));
    }

    #[test]
    fn issue_42_local_image_suffixes_resolve_in_docx_and_pdf() {
        let dir = tempfile::tempdir().unwrap();
        image::RgbaImage::from_pixel(24, 16, image::Rgba([220, 20, 30, 255]))
            .save(dir.path().join("diagram.png"))
            .unwrap();

        for suffix in ["?rev=2", "#preview"] {
            let md = dir.path().join("doc.md");
            let url = format!("diagram.png{suffix}");
            fs::write(&md, format!("![diagram]({url})")).unwrap();
            let document = MarkdownDocument::open(&md).unwrap();

            let bytes = docx_parts(&document);
            assert!(
                read_zip_entry(&bytes, "word/media/image1.png").is_some(),
                "DOCX omitted {url}"
            );
            assert!(entry(&bytes, "word/document.xml").contains("<w:drawing>"));

            let ir = build_pdf_ir(
                &document,
                &PdfExportOptions::default(),
                Some(dir.path()),
                &HashMap::new(),
            );
            assert!(
                matches!(ir.blocks.as_slice(), [PdfBlock::Image { .. }]),
                "PDF omitted {url}: {:?}",
                ir.blocks
            );
            markion_pdf::render(&ir).expect("PDF with suffixed local image should render");
            let snapshot = markion_pdf::render_snapshot(&ir, 1.0).unwrap();
            assert!(
                snapshot.pixels().any(|pixel| {
                    pixel.0[0] > 200 && pixel.0[1] < 50 && pixel.0[2] < 60 && pixel.0[3] == 255
                }),
                "PDF did not paint {url}"
            );
        }
    }

    #[test]
    fn oversized_image_scales_to_text_column() {
        let dir = tempfile::tempdir().unwrap();
        write_png_fixture(&dir.path().join("wide.png"), 2000, 1000);
        let md = dir.path().join("doc.md");
        fs::write(&md, "![wide](wide.png)").unwrap();
        let document = MarkdownDocument::open(&md).unwrap();
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        // Natural width 2000 px = 19_050_000 EMU exceeds the 5_731_510 EMU
        // text column; height scales proportionally (1000/2000).
        assert!(document_xml.contains("cx=\"5731510\" cy=\"2865755\""));
    }

    #[test]
    fn missing_remote_and_data_uri_images_keep_text_fallback() {
        let document = MarkdownDocument::from_text(
            "![gone](missing.png)\n\n![remote](https://example.com/a.png)\n\n![inline](data:image/png;base64,AAAA)",
        );
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("gone: missing.png"));
        assert!(document_xml.contains("remote: https://example.com/a.png"));
        assert!(!document_xml.contains("<w:drawing>"));
        assert!(read_zip_entry(&bytes, "word/media/image1.png").is_none());
    }

    #[test]
    fn docx_quote_keeps_line_breaks_and_inline_formatting() {
        let document = MarkdownDocument::from_text(
            "> **Report** Q4  \n> **Date** 2026  \n> **Formula** $x^2$\n",
        );
        let xml = document_xml(&docx_parts(&document));
        let quote = xml
            .split_once(r#"<w:pStyle w:val="Quote"/>"#)
            .unwrap()
            .1
            .split_once("</w:p>")
            .unwrap()
            .0;
        let lines: Vec<_> = quote.split("<w:br/>").collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("Report") && lines[1].contains("Date"));
        assert!(lines[2].contains("Formula") && lines[2].contains("<m:oMath>"));
        assert!(lines.iter().all(|line| line.contains("<w:b/>")));
    }

    fn assert_table_cell_spacing(xml: &str) {
        let margins = xml
            .split_once("<w:tblCellMar>")
            .unwrap()
            .1
            .split_once("</w:tblCellMar>")
            .unwrap()
            .0;
        for (side, width) in [("top", 60), ("left", 120), ("bottom", 60), ("right", 120)] {
            assert!(margins.contains(&format!(r#"<w:{side} w:w="{width}" w:type="dxa"/>"#)));
        }
        for cell in xml.split("<w:tc>").skip(1) {
            let (cell, _) = cell.split_once("</w:tc>").unwrap();
            assert!(cell.contains(r#"<w:spacing w:before="0" w:after="0"/>"#));
        }
    }

    #[test]
    fn table_header_repeats_bold_and_alignment_applies() {
        let document =
            MarkdownDocument::from_text("| A | B | C |\n|:---|:---:|---:|\n| 1 | 2 | 3 |\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:tblHeader/>"));
        assert!(document_xml.contains("<w:tblW w:w=\"9026\" w:type=\"dxa\"/>"));
        assert_table_cell_spacing(&document_xml);
        assert!(document_xml.contains("<w:jc w:val=\"left\"/>"));
        assert!(document_xml.contains("<w:jc w:val=\"center\"/>"));
        assert!(document_xml.contains("<w:jc w:val=\"right\"/>"));
        // The header row's runs are bold.
        let header_start = document_xml.find("<w:tblHeader/>").unwrap();
        let header_end = document_xml[header_start..].find("</w:tr>").unwrap() + header_start;
        assert!(document_xml[header_start..header_end].contains("<w:b/>"));
    }

    #[test]
    fn html_table_becomes_one_real_table() {
        let document = MarkdownDocument::from_text(
            "<table><tr><th>H1</th><th>H2</th></tr><tr><td>a</td><td>b</td></tr></table>",
        );
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert_eq!(document_xml.matches("<w:tbl>").count(), 1);
        assert_eq!(document_xml.matches("<w:tc>").count(), 4);
        assert_table_cell_spacing(&document_xml);
        assert!(document_xml.contains("<w:tblHeader/>"));
    }

    #[test]
    fn docx_diagrams_offer_one_editable_canvas_per_supported_family() {
        let examples = [
            "flowchart LR\nA[开始] --> B{通过?}\nB -->|是| C[完成]\nB -->|否| D[撤回]\nD --> A",
            "sequenceDiagram\nautonumber\nparticipant A as 客户\nparticipant B as 银行\nA->>B: 确认订单\nB-->>A: 核对成功\nNote over A,B: 完成",
            "classDiagram\nclass Animal {\n+String name\n+eat()\n}\nAnimal <|-- Dog\nDog \"1\" o-- \"*\" Toy : has",
            "stateDiagram-v2\n[*] --> Ready\nReady --> Busy: start\nBusy --> [*]",
            "erDiagram\nCUSTOMER ||--o{ ORDER : places\nCUSTOMER {\nint id PK\nstring name\n}\nORDER {\nint id PK\nint customer FK\n}",
            "pie title Pets\n\"Dogs\" : 60\n\"Cats\" : 40",
        ];
        let markdown = examples
            .iter()
            .map(|s| format!("~~~mermaid\n{s}\n~~~\n\n"))
            .collect::<String>();
        let bytes = docx_parts(&MarkdownDocument::from_text(&markdown));
        let xml = entry(&bytes, "word/document.xml");
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let elements = |tag| {
            doc.descendants()
                .filter(move |n| n.tag_name().name() == tag)
        };
        assert_eq!(elements("wpc").count(), 5);
        assert_eq!(elements("Fallback").count(), 5);
        assert_eq!(elements("svgBlip").count(), 6);
        assert_eq!(elements("pic").count(), 6);
        let mut ids = std::collections::HashSet::new();
        for (index, canvas) in elements("wpc").enumerate() {
            let mut local = std::collections::HashSet::new();
            for n in canvas
                .descendants()
                .filter(|n| n.tag_name().name() == "cNvPr")
            {
                let id = n.attribute("id").unwrap();
                assert!(ids.insert(id));
                local.insert(id);
            }
            let mut connected = 0;
            for c in canvas
                .descendants()
                .filter(|n| n.tag_name().name() == "cNvCnPr")
            {
                for site in c.children().filter(|n| n.is_element()) {
                    assert!(local.contains(site.attribute("id").unwrap()));
                    connected += 1;
                }
            }
            assert_eq!(connected, [8, 0, 4, 6, 2][index]);
            let extents = canvas
                .ancestors()
                .find(|n| n.tag_name().name() == "AlternateContent")
                .unwrap()
                .descendants()
                .filter(|n| n.tag_name().name() == "extent")
                .map(|n| (n.attribute("cx"), n.attribute("cy")))
                .collect::<Vec<_>>();
            assert_eq!(extents.len(), 2);
            assert_eq!(extents[0], extents[1]);
        }
        for label in [
            "通过?",
            "确认订单",
            "核对成功",
            "+eat()",
            "Ready",
            "start",
            "int customer FK",
            "0..*",
            "places",
        ] {
            assert!(
                elements("t").any(|n| n.text() == Some(label)),
                "missing {label}"
            );
        }
        assert!(!xml.contains("pie title"));
        assert!(xml.contains("straightConnector1") && xml.contains("bentConnector"));
    }

    #[test]
    fn docx_diagrams_embed_with_source_fallback_and_respect_policy() {
        let source = "~~~MerMaid title\nflowchart LR\nA[开始] --> B[结束]\n~~~\n\n~~~rust\nlet x = 1;\n~~~\n\n~~~mermaid\nnot a diagram <&>\n~~~";
        let document = MarkdownDocument::from_text(source);
        let bytes = docx_parts(&document);
        let xml = entry(&bytes, "word/document.xml");
        assert_eq!(xml.matches("<mc:AlternateContent ").count(), 1);
        assert_eq!(xml.matches("<wpc:wpc>").count(), 1);
        assert_eq!(xml.matches("<mc:Fallback>").count(), 1);
        assert!(xml.contains("开始") && xml.contains("结束"));
        assert!(!xml.contains("flowchart LR"));
        assert!(xml.contains("let x = 1;") && xml.contains("not a diagram &lt;&amp;&gt;"));
        assert!(xml.contains(r#"r:embed="rId1000""#));
        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert!(rels.contains("rId1000") && rels.contains("media/image1.png"));
        assert!(rels.contains("rId1001") && rels.contains("media/image2.svg"));
        assert!(xml.contains("asvg:svgBlip") && xml.contains(r#"r:embed="rId1001""#));
        assert!(entry(&bytes, "[Content_Types].xml").contains("image/svg+xml"));
        assert!(entry(&bytes, "word/media/image2.svg").contains("<svg"));
        assert!(entry(&bytes, "[Content_Types].xml").contains("image/png"));
        let png = read_zip_entry(&bytes, "word/media/image1.png").unwrap();
        let image = image::load_from_memory(&png).unwrap().to_rgba8();
        assert!(image.width() > image.height());
        assert!(image.pixels().any(|p| p[3] > 0 && p[0] < 180));

        let options = DocxExportOptions {
            image_policy: DocxImagePolicy::TextFallback,
            ..Default::default()
        };
        let bytes = build_docx_bytes(&document, &options, &HashMap::new()).unwrap();
        assert!(entry(&bytes, "word/document.xml").contains("flowchart LR"));
        assert!(read_zip_entry(&bytes, "word/media/image1.png").is_none());
        assert!(read_zip_entry(&bytes, "word/media/image2.svg").is_none());

        let mut transient = Parser::default().parse(source).unwrap();
        prepare_pandoc_diagrams(&mut transient.blocks, DocxPageSize::A4);
        let input = typune_markdown::render_to_markdown(&transient);
        assert!(input.contains("![](data:image/png;base64,iVBOR") && input.contains("){width="));
        assert!(input.contains("let x = 1;") && input.contains("not a diagram <&>"));
        assert_eq!(document.text(), source);
    }

    #[test]
    fn display_math_becomes_omml_structures() {
        let document = MarkdownDocument::from_text("$$\n\\frac{a}{b} + \\sqrt{x}\n$$\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<m:oMathPara>"));
        assert!(document_xml.contains("<m:f><m:num>"));
        assert!(document_xml.contains("<m:rad>"));
        assert!(!document_xml.contains("Math:"));
    }

    #[test]
    fn inline_math_becomes_omml() {
        let document = MarkdownDocument::from_text("Energy is $x^2 + \\alpha$ here\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<m:oMath>"));
        assert!(document_xml.contains("<m:sSup>"));
        assert!(document_xml.contains(">α</m:t>"));
    }

    #[test]
    fn unsupported_math_preserves_authored_latex() {
        let document = MarkdownDocument::from_text("$$\n\\badcommand{a < b}\n$$\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<m:oMathPara>"));
        assert!(document_xml.contains("\\badcommand{a &lt; b}"));
        assert!(!document_xml.contains("Math:"));
    }

    #[test]
    fn docx_math_keeps_equations_editable_and_renders_matrix_layout() {
        let source = r#"> Mean $\bar{x} = \frac{1}{N}\sum_{i=1}^{N}x_i$

Before $\begin{pmatrix}a&b\\c&d\end{pmatrix}$ after $\text{net profit}$

Drawing $\rule{1em}{1ex}$ within text.

~~~MaTh linenos
\begin{matrix}a&b\\c&d\end{matrix}
~~~

$$x^2$$

$$
\frac{d}{n}
$$
"#;
        let document = MarkdownDocument::from_text(source);
        let bytes = docx_parts(&document);
        let xml = entry(&bytes, "word/document.xml");
        assert!(xml.contains("<m:acc>") && xml.contains("<m:nary>"), "{xml}");
        assert!(xml.contains(">net profit</m:t>"));
        assert_eq!(xml.matches("<m:m>").count(), 2, "{xml}");
        assert_eq!(xml.matches("<m:mr>").count(), 4);
        assert_eq!(xml.matches("<w:drawing>").count(), 1, "{xml}");
        assert!(xml.contains(r#"<w:position w:val="-"#));
        assert!(xml.contains(r#"descr="\rule{1em}{1ex}""#));
        assert!(xml.find("Before").unwrap() < xml.find("<m:m>").unwrap());
        assert!(xml.find("after").unwrap() > xml.find("<m:m>").unwrap());
        assert!(xml.contains("<m:oMathPara>"));
        let png = read_zip_entry(&bytes, "word/media/image1.png").unwrap();
        let image = image::load_from_memory(&png).unwrap().to_rgba8();
        assert!(image.pixels().any(|p| p[3] > 0));
        let options = DocxExportOptions {
            image_policy: DocxImagePolicy::TextFallback,
            ..Default::default()
        };
        let bytes = build_docx_bytes(&document, &options, &HashMap::new()).unwrap();
        let xml = entry(&bytes, "word/document.xml");
        assert!(!xml.contains("<w:drawing>"));
        assert_eq!(xml.matches("<m:m>").count(), 2);
        assert!(xml.contains(r">\rule{1em}{1ex}</m:t>"));
        let parsed = Parser::default().parse(source).unwrap();
        let input = typune_markdown::render_to_markdown(&parsed);
        assert!(
            input.contains("$$\nx^2\n$$")
                && input.contains("$$\n\\begin{matrix}")
                && input.contains("$$\n\\frac{d}{n}\n$$"),
            "{input}"
        );
    }

    #[test]
    fn docx_structured_math_stays_native_without_any_image_copy() {
        let cases = [
            (r"\lim_{x\to0}\frac{\sin x}{x}=1", "<m:limLow>"),
            (r"\int_0^\infty e^{-x}\,dx + \iint_D xy\,dx\,dy", "<m:nary>"),
            (
                r"\begin{cases} x^2&x\ge0\\-x&\text{其他}\end{cases}",
                "<m:m>",
            ),
            (
                r"\begin{aligned}a&=b+c\\&=\frac{d}{2}\end{aligned}",
                "<m:eqArr>",
            ),
            (r"\left\langle \mathbf{x},\vec{y}\right\rangle", "<m:d>"),
            (r"\binom{n}{k}=\frac{n!}{k!(n-k)!}", r#"m:val="noBar""#),
            (r"\overbrace{x+y}^{n}+\underbrace{a+b}_{k}", "<m:groupChr>"),
            (
                r"\boxed{\sqrt[n]{x}}+\overset{!}{=}+\underset{x}{\max}",
                "<m:borderBox>",
            ),
            (r"\sum_{j=1}^n\prod_{i=1}^m x_{ij}", "<m:nary>"),
            (r"\mathbb{R}\ni a\ne b\quad x' + y''", "≠"),
            (r"a\equiv b\pmod n", "≡"),
            (r"\begin{pmatrix}a&\cdots\\\vdots&\ddots\end{pmatrix}", "⋮"),
            (r"\underleftarrow{AB}+\underrightarrow{AB}", "<m:groupChr>"),
            (
                r"\begin{array}{cc|c}1&2&3\\4&5&6\end{array}",
                r#"<m:sepChr m:val="|"/>"#,
            ),
            (r"\overline{z}+\widehat{\beta}+\text{时间 < 2}", "<m:bar>"),
        ];
        for (tex, tag) in cases {
            let document = MarkdownDocument::from_text(&format!("$$\n{tex}\n$$\n"));
            let bytes = docx_parts(&document);
            let xml = entry(&bytes, "word/document.xml");
            assert!(
                xml.contains(tag) && xml.contains("<m:oMathPara>"),
                "{tex} should contain {tag}"
            );
            assert!(!xml.contains("<w:drawing>") && !xml.contains('\\'), "{tex}");
            assert!(read_zip_entry(&bytes, "word/media/image1.png").is_none());
        }
    }

    #[test]
    fn docx_fitted_delimiters_and_math_alphabets_are_structured() {
        let document = MarkdownDocument::from_text(
            r"$\left(\frac{x}{y}\right)^2 \in \mathbb{R}$, $\mathbf{a}+\sqrt[n+1]{x}$",
        );
        let xml = entry(&docx_parts(&document), "word/document.xml");
        assert!(xml.contains("<m:sSup><m:e><m:d>"));
        assert!(xml.contains(r#"<m:scr m:val="double-struck"/>"#));
        assert!(xml.contains(r#"<m:sty m:val="b"/>"#));
        assert!(xml.contains("<m:deg><m:r>"));
    }

    #[test]
    fn docx_math_in_footnotes_has_namespaces_and_image_relationships() {
        let document = MarkdownDocument::from_text(
            "Ref[^a].\n\n[^a]: $x^2$, $\\begin{pmatrix}a&b\\end{pmatrix}$ and $\\rule{1em}{1ex}$\n",
        );
        let bytes = docx_parts(&document);
        let notes = entry(&bytes, "word/footnotes.xml");
        assert!(notes.contains("<m:m>"));
        assert!(
            notes.contains("xmlns:m=") && notes.contains("<m:oMath>"),
            "{notes}"
        );
        assert!(notes.contains("xmlns:wp=") && notes.contains(r#"r:embed="rId1000""#));
        let rels = entry(&bytes, "word/_rels/footnotes.xml.rels");
        assert!(rels.contains("rId1000") && rels.contains("media/image1.png"));
    }

    #[test]
    fn docx_footnotes_follow_first_reference_even_with_reversed_definitions() {
        let document = MarkdownDocument::from_text(
            "x^two^ A[^one] B[^two] again[^one]\n\n[^two]: Beta\n[^one]: **Alpha**\n",
        );
        let bytes = docx_parts(&document);
        let xml = entry(&bytes, "word/document.xml");
        let ids: Vec<_> = xml
            .split(r#"<w:footnoteReference w:id=""#)
            .skip(1)
            .map(|s| s.split('"').next().unwrap())
            .collect();
        assert_eq!(ids, ["1", "2"]);
        assert_eq!(xml.matches(" NOTEREF _MarkionNote1 ").count(), 1);
        assert!(xml.contains(">two</w:t>"));
        let notes = entry(&bytes, "word/footnotes.xml");
        let (first, second) = notes.split_once(r#"<w:footnote w:id="2">"#).unwrap();
        assert!(first.contains(r#"<w:footnote w:id="1">"#));
        assert!(first.contains("Alpha") && first.contains("<w:b/>"));
        assert!(second.contains("Beta"));
    }

    #[test]
    fn docx_repeated_note_before_next_note_has_one_native_mark_and_cached_number() {
        let doc = MarkdownDocument::from_text(
            "---\ntitle: Report\n---\n\n# Section\n\n乙[^b] x^two^ 乙[^b]\n\n## Next\n\n甲[^a] 甲[^a]\n\n[^a]: Alpha\n[^b]: Beta\n",
        );
        for cover in [false, true] {
            let mut options = DocxExportOptions::default();
            options.apply_preset(crate::WordPreset::Report);
            options.layout.cover = cover;
            let bytes = build_docx_bytes(&doc, &options, &HashMap::new()).unwrap();
            let xml = entry(&bytes, "word/document.xml");
            roxmltree::Document::parse(&xml).unwrap();
            assert_eq!(xml.matches("<w:footnoteReference ").count(), 2);
            assert_eq!(xml.matches(" NOTEREF ").count(), 2);
            assert!(xml.contains(">two</w:t>"));
            for id in [1, 2] {
                let mark = format!(r#"<w:bookmarkStart w:id="{id}" w:name="_MarkionNote{id}"/>"#);
                let (_, tail) = xml.split_once(&mark).unwrap();
                let (native, tail) = tail
                    .split_once(&format!(r#"<w:bookmarkEnd w:id="{id}"/>"#))
                    .unwrap();
                assert!(native.contains(&format!(r#"<w:footnoteReference w:id="{id}"/>"#)));
                let (_, field) = tail
                    .split_once(&format!(r#" NOTEREF _MarkionNote{id} \h \f "#))
                    .unwrap();
                let (cached, _) = field
                    .split_once(r#"<w:fldChar w:fldCharType="end""#)
                    .unwrap();
                assert!(cached.contains(&format!(
                    r#"<w:vertAlign w:val="superscript"/></w:rPr><w:t>{id}</w:t>"#
                )));
            }
            let notes = entry(&bytes, "word/footnotes.xml");
            assert!(notes.find("Beta").unwrap() < notes.find("Alpha").unwrap());
        }
    }

    #[test]
    fn footnotes_link_references_to_definitions() {
        let document =
            MarkdownDocument::from_text("See the note[^a] here.\n\n[^a]: Footnote text\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:footnoteReference w:id=\"1\"/>"));
        assert!(!document_xml.contains("[^a]"));
        let footnotes = entry(&bytes, "word/footnotes.xml");
        assert!(footnotes.contains("w:type=\"separator\""));
        assert!(footnotes.contains("<w:footnote w:id=\"1\">"));
        assert!(footnotes.contains("Footnote text"));
        let rels = entry(&bytes, "word/_rels/document.xml.rels");
        assert!(rels.contains("relationships/footnotes\" Target=\"footnotes.xml\""));
        let types = entry(&bytes, "[Content_Types].xml");
        assert!(types.contains("/word/footnotes.xml"));
    }

    #[test]
    fn horizontal_rule_is_a_paragraph_border() {
        let document = MarkdownDocument::from_text("Above\n\n---\n\nBelow\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("<w:pBdr><w:bottom w:val=\"single\""));
        assert!(!document_xml.contains("----------"));
    }

    #[test]
    fn alert_title_export_uses_custom_and_default_titles() {
        let titled = MarkdownDocument::from_text("> [!NOTE] 注意\n> 经过了前 6 章的准备。\n");

        let xml = document_xml(&docx_parts(&titled));
        let label = xml.find(">注意</w:t>").expect("custom DOCX label");
        assert!(xml[..label].contains("<w:b/>"), "label is bold");
        assert!(
            !xml.contains("[!NOTE]"),
            "marker line is not body text: {xml}"
        );
        assert!(xml.contains("经过了前 6 章的准备。"));

        let ir = build_pdf_ir(&titled, &PdfExportOptions::default(), None, &HashMap::new());
        let PdfBlock::Alert {
            title, children, ..
        } = &ir.blocks[0]
        else {
            panic!("PDF alert block: {:?}", ir.blocks);
        };
        assert_eq!(title.as_deref(), Some("注意"));
        assert!(!format!("{children:?}").contains("[!NOTE]"));

        let html = titled.render_html_fragment();
        assert!(
            html.contains("<blockquote class=\"markdown-alert markdown-alert-note\">"),
            "{html}"
        );
        assert!(
            html.contains("<p class=\"markdown-alert-title\">注意</p>"),
            "{html}"
        );
        assert!(
            html.contains("经过了前 6 章的准备。") && !html.contains("[!NOTE]"),
            "{html}"
        );

        let latex = titled.render_latex_document();
        assert!(latex.contains("\\textbf{注意}\\par"), "{latex}");
        assert!(!latex.contains("[!NOTE]"), "{latex}");

        // Untitled alerts get their default label in HTML and LaTeX too.
        let plain = MarkdownDocument::from_text("> [!TIP]\n> Body.\n");
        let html = plain.render_html_fragment();
        assert!(
            html.contains("<p class=\"markdown-alert-title\">Tip</p>"),
            "{html}"
        );
        assert!(plain.render_latex_document().contains("\\textbf{Tip}\\par"));

        // A title-only alert keeps no empty paragraph in HTML.
        let title_only =
            MarkdownDocument::from_text("> [!TIP] Remember this\n").render_html_fragment();
        assert!(
            title_only.contains("<p class=\"markdown-alert-title\">Remember this</p>"),
            "{title_only}"
        );
        assert!(!title_only.contains("<p></p>"), "{title_only}");
    }

    #[test]
    fn definition_list_export_renders_terms_and_definitions() {
        let document = MarkdownDocument::from_text("Apple\n: Red **fruit**\n");

        let html = document.render_html_fragment();
        assert!(
            html.contains("<dl>") && html.contains("<dt>Apple</dt>"),
            "{html}"
        );
        assert!(
            html.contains("<dd>Red <strong>fruit</strong></dd>"),
            "{html}"
        );

        let latex = document.render_latex_document();
        assert!(latex.contains("\\noindent\\textbf{Apple}"), "{latex}");
        assert!(latex.contains("\\begin{quote}"), "{latex}");

        let xml = document_xml(&docx_parts(&document));
        let term = xml.find(">Apple</w:t>").expect("term run");
        assert!(
            xml[..term]
                .rfind("<w:p>")
                .map_or(xml[..term].contains("<w:b/>"), |p| xml[p..term]
                    .contains("<w:b/>")),
            "bold term: {xml}"
        );
        let detail = xml.find(">Red </w:t>").expect("detail run");
        assert!(
            xml[..detail].rfind("<w:ind w:left=\"720\"/>").is_some(),
            "indented detail"
        );

        let ir = build_pdf_ir(
            &document,
            &PdfExportOptions::default(),
            None,
            &HashMap::new(),
        );
        let PdfBlock::Paragraph { content } = &ir.blocks[0] else {
            panic!("term paragraph: {:?}", ir.blocks);
        };
        assert!(content.iter().all(|run| run.style.bold), "bold term runs");
        let PdfBlock::Paragraph { content } = &ir.blocks[1] else {
            panic!("detail paragraph: {:?}", ir.blocks);
        };
        assert!(content.iter().any(|run| run.text.contains("Red")));
        assert!(
            content
                .iter()
                .any(|run| run.text == "fruit" && run.style.bold)
        );
    }

    #[test]
    fn gfm_alert_renders_as_callout() {
        let document = MarkdownDocument::from_text("> [!WARNING]\n> Be careful.\n");
        let bytes = docx_parts(&document);
        let document_xml = entry(&bytes, "word/document.xml");
        assert!(document_xml.contains("w:color=\"9A6700\""));
        assert!(document_xml.contains("<w:ind w:left=\"720\"/>"));
        let label_start = document_xml.find(">Warning</w:t>").expect("bold label");
        assert!(document_xml[..label_start].contains("<w:b/>"));
        assert!(document_xml.contains("Be careful."));
    }

    #[test]
    fn engine_failure_category_maps_tool_not_found_to_binary_missing() {
        let missing = ExportError::ToolNotFound("pandoc not found".to_string());
        assert_eq!(
            engine_failure_category(&missing),
            EngineFailureCategory::BinaryMissing
        );
        let failed = ExportError::GenerationError("pandoc exited with error".to_string());
        assert_eq!(
            engine_failure_category(&failed),
            EngineFailureCategory::ConversionError
        );
    }

    #[test]
    fn backend_status_msg_discloses_backend_and_failure_category() {
        assert_eq!(
            backend_status_msg(ExportBackend::PandocEngine, None),
            Msg::StatusExportedEngine
        );
        // Explicit built-in preference (no engine attempt) reports neutrally
        // for both formats — the user already declined pandoc.
        assert_eq!(
            backend_status_msg(ExportBackend::BuiltIn, None),
            Msg::StatusExportedBuiltin
        );
        assert_eq!(
            backend_status_msg(
                ExportBackend::BuiltIn,
                Some(EngineFailureCategory::BinaryMissing)
            ),
            Msg::StatusExportedBuiltinPandocMissing
        );
        assert_eq!(
            backend_status_msg(
                ExportBackend::BuiltIn,
                Some(EngineFailureCategory::ConversionError)
            ),
            Msg::StatusExportedBuiltinConversionFailed
        );
    }

    #[test]
    fn bundled_reference_doc_resolves_in_dev_builds() {
        // cargo test runs from the repo root, so the compile-time manifest-dir
        // fallback must find the checked-in template.
        let path = bundled_reference_doc_path().expect("bundled reference.docx resolves");
        assert!(path.is_file());
        assert_eq!(path.file_name().unwrap(), "reference.docx");
    }

    #[test]
    fn resolve_reference_doc_prefers_configured_existing_file() {
        let bundled = bundled_reference_doc_path().expect("bundled reference.docx resolves");
        let resolved = resolve_reference_doc(Some(bundled.to_str().unwrap()));
        assert_eq!(resolved.as_deref(), Some(bundled.as_path()));

        // A configured path that does not exist falls back to the bundled one.
        let resolved = resolve_reference_doc(Some("/nonexistent/my-reference.docx"));
        assert_eq!(resolved.as_deref(), Some(bundled.as_path()));

        // Blank values behave like unset.
        let resolved = resolve_reference_doc(Some("   "));
        assert_eq!(resolved.as_deref(), Some(bundled.as_path()));
    }

    #[test]
    fn pdf_mermaid_renders_in_order_with_local_code_fallback() {
        let source = concat!(
            "~~~MerMaid title\nflowchart LR\nA[开始] --> B[End]\n~~~\n\n",
            "~~~rust\nlet x = 1;\n~~~\n\n",
            "~~~mermaid\nnot a diagram <&>\n~~~\n\n",
            "> ```mermaid\r\n> sequenceDiagram\r\n> Alice->>Bob: Hello\r\n> ```",
        );
        let doc = MarkdownDocument::from_text(source);
        let preview = doc.preview_blocks_shared();
        let version = doc.version();
        let options = PdfExportOptions::default();
        let ir = build_pdf_ir(&doc, &options, None, &HashMap::new());
        let [
            PdfBlock::Image {
                data: PdfImageData::Svg(svg),
                width_px,
                height_px,
                ..
            },
            rust,
            invalid,
            PdfBlock::Quote { children },
        ] = ir.blocks.as_slice()
        else {
            panic!("expected a diagram, two code blocks and a quote");
        };
        assert!(svg.contains("开始") && svg.contains("End"));
        assert!(width_px > height_px && *height_px > 0);
        for (block, expected) in [(rust, "let x = 1;"), (invalid, "not a diagram <&>")] {
            let PdfBlock::CodeBlock { lines, .. } = block else {
                panic!("expected code for {expected}");
            };
            assert!(lines[0].iter().all(|run| run.style.code));
            assert_eq!(
                lines[0].iter().map(|r| r.text.as_str()).collect::<String>(),
                expected
            );
        }
        assert!(matches!(children.as_slice(),
            [PdfBlock::Image { data: PdfImageData::Svg(svg), .. }] if svg.contains("Hello")
        ));
        markion_pdf::render(&ir).expect("PDF with diagrams should render");
        assert_eq!(doc.text(), source);
        assert_eq!(doc.version(), version);
        assert!(Arc::ptr_eq(&preview, &doc.preview_blocks_shared()));
    }

    #[test]
    fn pdf_mermaid_source_aliases_and_snapshots_keep_code() {
        let doc = MarkdownDocument::from_text(concat!(
            "~~~mermaid\ngraph TD\nA-->B\n~~~\n\n",
            "~~~mmd\ngraph TD\nA-->B\n~~~\n\n",
            "~~~mermaid-source\ngraph TD\nA-->B\n~~~",
        ));
        let options = PdfExportOptions::default();
        let pdf = build_pdf_ir(&doc, &options, None, &HashMap::new());
        assert!(matches!(
            pdf.blocks.as_slice(),
            [
                PdfBlock::Image { .. },
                PdfBlock::CodeBlock { .. },
                PdfBlock::CodeBlock { .. }
            ]
        ));
        let snapshot = build_layout_ir(
            &doc,
            &options,
            None,
            &HashMap::new(),
            LayoutTarget::Snapshot,
        );
        assert_eq!(snapshot.blocks.len(), 3);
        assert!(
            snapshot
                .blocks
                .iter()
                .all(|b| matches!(b, PdfBlock::CodeBlock { .. }))
        );
    }

    #[test]
    fn pdf_fallback_renders_cjk_rich_fixture() {
        // Render the built-in PDF fallback for a mixed CJK/Latin document with
        // headings, lists, a table, a code block, and a math block. This guards
        // the deleted `plain_pdf_text` "?" substitution and confirms the IR
        // builder and markion-pdf layout engine produce a real document.
        let doc = MarkdownDocument::from_text(
            "# 标题 (Title)\n\nMixed CJK and Latin paragraph with **bold** and *italic*.\n\n- 第一项\n- 第二项\n\n| Name | 值 |\n|---|---|\n| Ada | 十 |\n| Bob | 百 |\n\n```rust\nfn main() { println!(\"hello\"); }\n```\n\n$$\nE = mc^2\n$$\n",
        );
        let ir = build_pdf_ir(&doc, &PdfExportOptions::default(), None, &HashMap::new());
        let bytes = markion_pdf::render(&ir).expect("built-in PDF render should succeed");
        assert!(
            bytes.starts_with(b"%PDF-"),
            "rendered output should be a PDF file"
        );
        assert!(
            bytes.len() > 1024,
            "rendered PDF should contain real content, not a minimal placeholder"
        );
        let text = String::from_utf8_lossy(&bytes);
        let page_count = text
            .split("/Count")
            .nth(1)
            .and_then(|s| s.trim_start().split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        assert!(page_count >= 1, "PDF should contain at least one page");
    }

    #[test]
    fn pdf_inline_math_becomes_svg_run() {
        let doc = MarkdownDocument::from_text("The formula $E = mc^2$ is famous.\n");
        let ir = build_pdf_ir(&doc, &PdfExportOptions::default(), None, &HashMap::new());
        let content = match ir.blocks.first() {
            Some(PdfBlock::Paragraph { content }) => content,
            other => panic!("expected a paragraph, got {other:?}"),
        };
        let math = content
            .iter()
            .find(|run| run.inline_image.is_some())
            .expect("inline math should become an IR inline image");
        match &math.inline_image.as_ref().unwrap().data {
            PdfImageData::Svg(svg) => {
                assert!(
                    svg.to_ascii_lowercase().contains("<svg"),
                    "inline math SVG missing, got {svg}"
                )
            }
            other => panic!("expected SVG payload, got {other:?}"),
        }
        assert!(math.inline_image.as_ref().unwrap().width_px > 0.0);
        assert!(
            !content
                .iter()
                .any(|run| run.style.code && run.text.contains("E = mc^2")),
            "valid inline math must not fall back to a code-styled source run"
        );
        markion_pdf::render(&ir).expect("PDF with inline math should render");
    }

    #[test]
    fn pdf_unrenderable_inline_math_keeps_authored_source() {
        let math = crate::model::MathSource {
            latex: String::new(),
            authored: "$ $".to_string(),
            style: crate::model::MathLayoutStyle::Text,
            delimiter: crate::model::MathDelimiter::InlineDollar,
            source_range: 0..3,
        };
        let run = pdf_inline_math(&math, None);
        assert!(run.inline_image.is_none());
        assert!(run.style.code);
        assert_eq!(run.text, "$ $");
    }

    /// Regression (2026-08): JPEG has no alpha channel, so saving the RGBA
    /// snapshot failed with "Jpeg does not support the color type 'Rgba8'";
    /// the exporter must flatten to RGB8 first. Both snapshots must also span
    /// the full A4 page width at the default scale — a content-width canvas
    /// truncated the right margin's worth of text.
    #[test]
    fn image_export_writes_jpeg_and_png_snapshots() {
        let document = MarkdownDocument::from_text("# 标题\n\nMixed CJK and Latin paragraph.\n");
        let settings = ExportPreferences::default();
        let dir = tempfile::tempdir().unwrap();

        let jpg_path = dir.path().join("snapshot.jpg");
        write_image_export(&jpg_path, &document, &settings, image::ImageFormat::Jpeg)
            .expect("JPEG snapshot export");
        let jpg = image::open(&jpg_path).expect("written JPEG decodes");
        assert_eq!(jpg.color(), image::ColorType::Rgb8);

        let png_path = dir.path().join("snapshot.png");
        write_image_export(&png_path, &document, &settings, image::ImageFormat::Png)
            .expect("PNG snapshot export");
        let png = image::open(&png_path).expect("written PNG decodes");
        assert_eq!(png.color(), image::ColorType::Rgba8);

        let page_w = (210.0 * 72.0 / 25.4 * markion_pdf::DEFAULT_SCALE).round() as u32;
        assert_eq!(jpg.width(), page_w, "JPEG must include both margins");
        assert_eq!(png.width(), page_w, "PNG must include both margins");
    }
}
