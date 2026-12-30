//! Page layout and field generation for the built-in Word writer.
use super::*;
use crate::{
    WordLayout,
    i18n::{Language, WordLabel},
};
use std::io::{Cursor, Read};

const MIB: u64 = 1024 * 1024;

fn bounded(reader: impl Read, limit: u64) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    reader.take(limit + 1).read_to_end(&mut data).ok()?;
    (data.len() as u64 <= limit).then_some(data)
}

// Read only the artwork. Never unpack a template, follow a link, or copy its XML.
fn cover_image(path: &Path) -> Option<(DocxImageKind, Vec<u8>)> {
    let file = fs::File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 32 * MIB {
        return None;
    }
    let bytes = bounded(file, 32 * MIB)?;
    let image = if bytes.starts_with(b"PK") {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
        let xml = bounded(archive.by_name("word/document.xml").ok()?, 6 * MIB)?;
        let relations = bounded(archive.by_name("word/_rels/document.xml.rels").ok()?, MIB)?;
        let doc = roxmltree::Document::parse(std::str::from_utf8(&xml).ok()?).ok()?;
        let rels = roxmltree::Document::parse(std::str::from_utf8(&relations).ok()?).ok()?;
        let body = doc.descendants().find(|n| n.has_tag_name("body"))?;
        // A paragraph-level sectPr comes BEFORE the picture in XML, but
        // terminates that paragraph's page after its contents in Word.
        let mut ended = false;
        let id = body
            .children()
            .filter(|n| n.is_element())
            .take_while(|n| {
                if ended || n.has_tag_name("sectPr") {
                    return false;
                }
                ended = n.descendants().any(|el| el.has_tag_name("sectPr"));
                true
            })
            .flat_map(|n| n.descendants())
            .take_while(|n| {
                !n.has_tag_name("lastRenderedPageBreak")
                    && !(n.has_tag_name("br")
                        && n.attributes()
                            .any(|a| a.name() == "type" && a.value() == "page"))
            })
            .filter(|n| n.has_tag_name("anchor") || n.has_tag_name("inline"))
            .find_map(|drawing| {
                let extent = drawing.children().find(|n| n.has_tag_name("extent"))?;
                let x = extent.attribute("cx")?.parse::<u32>().ok()?;
                let y = extent.attribute("cy")?.parse::<u32>().ok()?;
                if x < 4_000_000 || y < 6_000_000 || x > y {
                    return None;
                }
                drawing
                    .descendants()
                    .find(|n| n.has_tag_name("blip"))?
                    .attributes()
                    .find(|a| a.name() == "embed")
                    .map(|a| a.value())
            })?;
        let target = rels
            .descendants()
            .find(|n| {
                n.has_tag_name("Relationship")
                    && n.attribute("Id") == Some(id)
                    && n.attribute("Type").is_some_and(|v| v.ends_with("/image"))
                    && n.attribute("TargetMode").unwrap_or("Internal") == "Internal"
            })?
            .attribute("Target")?;
        let name = target
            .strip_prefix("/word/")
            .unwrap_or(target)
            .strip_prefix("media/")?;
        if name.contains(['/', '\\', ':']) {
            return None;
        }
        bounded(
            archive.by_name(&format!("word/media/{name}")).ok()?,
            16 * MIB,
        )?
    } else {
        bytes
    };
    if image.len() as u64 > 16 * MIB {
        return None;
    }
    let (kind, w, h) = docx_image_dimensions(&image)?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 40_000_000 {
        return None;
    }
    // Verify the complete bitstream before accepting it as a destination image.
    image::load_from_memory(&image).ok()?;
    Some((kind, image))
}

pub(super) fn language(text: &str) -> Language {
    if text.chars().any(|c| matches!(c, '\u{3040}'..='\u{30ff}')) {
        Language::Ja
    } else if text.chars().any(|c| matches!(c, '\u{4e00}'..='\u{9fff}')) {
        Language::ZhHans
    } else {
        Language::En
    }
}

pub(super) fn running_parts(title: &str, layout: &WordLayout) -> Vec<(&'static str, u32, String)> {
    let mut parts = Vec::new();
    let props = r#"<w:rPr><w:color w:val="64748B"/><w:sz w:val="18"/></w:rPr>"#;
    if layout.running_title {
        let mut short: String = title.chars().take(42).collect();
        if short.len() < title.len() {
            short.push('…');
        }
        let text = escape_xml_text(&short);
        parts.push(("header",7,format!(r#"<w:hdr {DOCX_NAMESPACES}><w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="4" w:color="CBD5E1"/></w:pBdr><w:spacing w:before="0" w:after="40" w:line="240" w:lineRule="auto"/></w:pPr><w:r>{props}<w:t>{text}</w:t></w:r></w:p></w:hdr>"#)));
    }
    if layout.page_numbers {
        parts.push(("footer",8,format!(r#"<w:ftr {DOCX_NAMESPACES}><w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/><w:jc w:val="center"/></w:pPr><w:fldSimple w:instr=" PAGE "><w:r>{props}<w:t>1</w:t></w:r></w:fldSimple></w:p></w:ftr>"#)));
    }
    parts
}

/// Find the opening tag paired with the final body paragraph's closing tag.
/// A drawing can contain many more w:p elements inside its text boxes.
/// Scan only the last paragraph of the markup generated by this writer.
fn last_body_paragraph(body: &str) -> Option<usize> {
    let content = body.strip_suffix("</w:p>")?;
    let mut nested = 0;
    for (offset, _) in content.rmatch_indices('<') {
        let tag = &content[offset..];
        if tag.starts_with("</w:p>") {
            nested += 1;
        } else if tag.starts_with("<w:p>") {
            if nested == 0 {
                return Some(offset);
            }
            nested -= 1;
        }
    }
    None
}

impl DocxRenderState {
    pub(super) fn section(&self, front: bool) -> String {
        let mut refs = String::new();
        if !front && self.layout.running_title {
            refs.push_str(r#"<w:headerReference w:type="default" r:id="rId7"/>"#);
        }
        if !front && self.layout.page_numbers {
            refs.push_str(r#"<w:footerReference w:type="default" r:id="rId8"/>"#);
        }
        let start = if !front && self.first_body_section && self.layout.page_numbers {
            r#"<w:pgNumType w:start="1"/>"#
        } else {
            ""
        };
        let orient = if self.wide {
            r#" w:orient="landscape""#
        } else {
            ""
        };
        let vertical = if self.wide {
            r#"<w:vAlign w:val="center"/>"#
        } else {
            ""
        };
        let (w, h) = (self.page_width_twips, self.page_height_twips);
        let margin = if self.wide {
            960
        } else {
            DOCX_PAGE_MARGIN_TWIPS
        };
        format!(
            r#"<w:sectPr>{refs}<w:pgSz w:w="{w}" w:h="{h}"{orient}/><w:pgMar w:top="{margin}" w:right="{margin}" w:bottom="{margin}" w:left="{margin}" w:header="540" w:footer="540" w:gutter="0"/>{start}{vertical}</w:sectPr>"#
        )
    }

    // A section's properties live in its last paragraph. Keep the paragraph
    // on its page, including when a diagram fills most of the available area.
    pub(super) fn end_section(&mut self, front: bool) {
        let sect = self.section(front);
        if let Some(i) = last_body_paragraph(&self.body) {
            let pos = i + "<w:p>".len();
            if self.body[pos..].starts_with("<w:pPr>") {
                let end = self.body[pos..].find("</w:pPr>").unwrap();
                self.body.insert_str(pos + end, &sect);
            } else {
                self.body.insert_str(pos, &format!("<w:pPr>{sect}</w:pPr>"));
            }
        } else {
            self.body.push_str(&format!(r#"<w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="20" w:lineRule="exact"/>{sect}</w:pPr></w:p>"#));
        }
        if !front {
            self.first_body_section = false;
        }
    }

    pub(super) fn orientation(&mut self, wide: bool) {
        if self.wide == wide {
            return;
        }
        // An immediately preceding heading must travel with the drawing.
        // keepNext alone cannot keep content together across a section break.
        let heading = self
            .last_heading
            .take()
            .filter(|r| wide && r.end == self.body.len())
            .map(|r| self.body.split_off(r.start));
        self.wide_heading = heading.is_some();
        if !self.body.is_empty() {
            self.end_section(false);
        }
        if let Some(h) = heading {
            self.body.push_str(&h);
        }
        self.wide = wide;
        std::mem::swap(&mut self.page_width_twips, &mut self.page_height_twips);
    }

    pub(super) fn cover(&mut self, title: &str, details: &str) -> io::Result<()> {
        let mut art = String::new();
        if let Some(path) = self
            .layout
            .cover_template
            .as_deref()
            .filter(|v| !v.is_empty())
        {
            let (kind, bytes) = cover_image(Path::new(path)).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    WordLabel::Error.text(self.language),
                )
            })?;
            let id = self.images.len() as u32 + 1;
            let rid = DOCX_FIRST_IMAGE_RID + id - 1;
            let part_name = format!("media/cover.{}", kind.extension());
            art = docx_drawing_run(
                rid,
                id,
                &part_name,
                self.page_width_twips * 635,
                self.page_height_twips * 635,
                "Cover",
                DrawingPlacement::Cover,
            );
            self.images.push(DocxImage {
                rid,
                part_name,
                content_type: kind.content_type(),
                extension: kind.extension(),
                bytes,
            });
        }
        let (before, align, right, size) = if art.is_empty() {
            (1900, "center", 0, 48)
        } else {
            (300, "left", 2540, 44)
        };
        for (i, (text, pt, color)) in [
            (title, size, "16365D"),
            (&self.layout.cover_subtitle[..], 30, "176CAD"),
            (details, 21, "425C76"),
        ]
        .into_iter()
        .enumerate()
        {
            if text.trim().is_empty() {
                continue;
            }
            let style = if i == 0 {
                r#"<w:pStyle w:val="Title"/>"#
            } else {
                ""
            };
            let gap = if i == 0 { before } else { 120 };
            let picture = if i == 0 { art.as_str() } else { "" };
            let bold = if i == 0 { "<w:b/>" } else { "" };
            let text = escape_xml_text(text.trim());
            self.body.push_str(&format!(r#"<w:p><w:pPr>{style}<w:spacing w:before="{gap}" w:after="160" w:line="280" w:lineRule="auto"/><w:ind w:right="{right}"/><w:jc w:val="{align}"/></w:pPr>{picture}<w:r><w:rPr>{bold}<w:color w:val="{color}"/><w:sz w:val="{pt}"/></w:rPr><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#));
        }
        Ok(())
    }

    pub(super) fn heading(&mut self, level: u8, text: &RichText) {
        let level = level.saturating_sub(self.heading_shift).clamp(1, 6);
        let new_page =
            level == 1 && self.layout.chapter_breaks && self.headings.iter().any(|h| h.0 == 1);
        let id = 1000 + self.headings.len();
        // Footnote bookmarks reserve IDs 1 through the definition count.
        let bookmark_id = self.footnotes.len() + id;
        self.headings.push((level, text.text.clone()));
        let runs = self.rich_runs(text);
        let runs = format!(
            r#"<w:bookmarkStart w:id="{bookmark_id}" w:name="_Markion{id}"/>{runs}<w:bookmarkEnd w:id="{bookmark_id}"/>"#
        );
        let start = self.body.len();
        self.push_paragraph_ex(
            Some(&format!("Heading{level}")),
            None,
            None,
            if new_page { "<w:pageBreakBefore/>" } else { "" },
            &runs,
        );
        self.last_heading = Some(start..self.body.len());
    }

    pub(super) fn contents(&mut self) {
        let depth = self.layout.toc_depth;
        let title = WordLabel::Contents.text(self.language);
        let mut entries = String::new();
        for (i, (level, label)) in self.headings.iter().enumerate() {
            if u16::from(*level) > depth {
                continue;
            }
            let id = 1000 + i;
            let label = escape_xml_text(label.trim());
            entries.push_str(&format!(r#"<w:p><w:pPr><w:pStyle w:val="TOC{level}"/></w:pPr><w:hyperlink w:anchor="_Markion{id}"><w:r><w:t>{label}</w:t></w:r><w:r><w:tab/></w:r><w:fldSimple w:instr=" PAGEREF _Markion{id} \h "><w:r><w:t>–</w:t></w:r></w:fldSimple></w:hyperlink></w:p>"#));
        }
        if entries.is_empty() {
            return;
        }
        // The heading is not part of the field and has no outline level.
        self.body.push_str(&format!(r#"<w:p><w:pPr><w:keepNext/><w:spacing w:after="240"/></w:pPr><w:r><w:rPr><w:b/><w:color w:val="16365D"/><w:sz w:val="36"/></w:rPr><w:t>{title}</w:t></w:r></w:p>"#));
        let field = format!(
            r#"<w:r><w:fldChar w:fldCharType="begin" w:dirty="true"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o "1-{depth}" \h \z \u </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#
        );
        entries.insert_str(entries.find("</w:pPr>").unwrap() + "</w:pPr>".len(), &field);
        entries.insert_str(
            entries.len() - "</w:p>".len(),
            r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#,
        );
        self.body.push_str(&entries);
        self.end_section(true);
    }

    pub(super) fn figure(&mut self, runs: &str) {
        let keep = if self.layout.captions {
            "<w:keepNext/>"
        } else {
            ""
        };
        self.push_paragraph_ex(None,None,None,&format!(r#"{keep}<w:spacing w:before="80" w:after="80" w:line="240" w:lineRule="auto"/><w:jc w:val="center"/>"#),runs);
        self.caption(false);
    }

    pub(super) fn caption(&mut self, table: bool) {
        if !self.layout.captions {
            return;
        }
        let (name, label, number, keep) = if table {
            self.tables += 1;
            ("Table", WordLabel::Table, self.tables, "<w:keepNext/>")
        } else {
            self.figures += 1;
            ("Figure", WordLabel::Figure, self.figures, "")
        };
        let label = label.text(self.language);
        self.push_paragraph_ex(Some("Caption"),None,None,keep,&format!(r#"<w:r><w:t xml:space="preserve">{label} </w:t></w:r><w:fldSimple w:instr=" SEQ {name} \* ARABIC "><w:r><w:t>{number}</w:t></w:r></w:fldSimple>"#));
    }

    pub(super) fn display_math(&mut self, latex: &str) {
        let run = self.math_run(latex, true);
        if self.layout.equation_numbers {
            self.equations += 1;
            let number = self.equations;
            let run = run
                .trim_start_matches("<m:oMathPara>")
                .trim_end_matches("</m:oMathPara>");
            let right = self.text_column_twips() - 80;
            let center = right / 2;
            self.push_paragraph_ex(None,None,None,&format!(r#"<w:tabs><w:tab w:val="center" w:pos="{center}"/><w:tab w:val="right" w:pos="{right}"/></w:tabs>"#),
               &format!(r#"<w:r><w:tab/></w:r>{run}<w:r><w:tab/><w:t>(</w:t></w:r><w:fldSimple w:instr=" SEQ Equation \* ARABIC "><w:r><w:t>{number}</w:t></w:r></w:fldSimple><w:r><w:t>)</w:t></w:r>"#));
        } else {
            self.push_paragraph_ex(None, None, None, r#"<w:jc w:val="center"/>"#, &run);
        }
    }

    pub(super) fn prose(&mut self, text: &RichText) {
        let mut start = 0;
        let indent = if self.layout.indent {
            r#"<w:ind w:firstLineChars="200"/>"#
        } else {
            ""
        };
        let mut emit = |s: &mut Self, i: usize| {
            if start == 0 && i == text.spans.len() {
                let runs = s.rich_runs(text);
                s.push_paragraph_ex(None, None, None, indent, &runs);
            } else if start < i {
                let mut part = RichText::default();
                part.spans.extend_from_slice(&text.spans[start..i]);
                if start > 0 && part.spans.first().is_some_and(|v| v.hard_break) {
                    part.spans.remove(0);
                }
                if part.spans.last().is_some_and(|v| v.hard_break) {
                    part.spans.pop();
                }
                if !part.spans.is_empty() {
                    let runs = s.rich_runs(&part);
                    s.push_paragraph_ex(None, None, None, indent, &runs);
                }
            }
            start = i + 1;
        };
        for (i, span) in text.spans.iter().enumerate() {
            if let Some(math) = &span.math
                && math.style == crate::MathLayoutStyle::Display
            {
                emit(self, i);
                self.display_math(&math.latex);
            } else if span.math.is_none()
                && !span.style.code
                && span.link.is_none()
                && span.image.is_none()
                && span.footnote.is_none()
                && let Some(raw) = span
                    .text
                    .trim()
                    .strip_prefix("$$")
                    .and_then(|s| s.strip_suffix("$$"))
                && raw.starts_with(['\r', '\n'])
                && raw.ends_with('\n')
                && !raw.contains("$$")
                && !raw.trim().is_empty()
            {
                // The parser can leave a delimited multiline display as one
                // literal span when the preceding prose has no blank line.
                emit(self, i);
                self.display_math(raw.trim());
            }
        }
        emit(self, text.spans.len());
    }
}
