//! Editable Word math from the same parsed TeX and symbol table as preview.
//! A missing mapping rejects the whole expression, never just one operand.
use crate::escape::escape_xml_text as xml;
use ratex_font::symbols::{self, Mode};
use ratex_parser::{
    ParseNode as Node,
    parse_node::{AlignSpec, AlignType, ArrayTag, StyleStr},
};

pub(crate) fn tex_to_omml(latex: &str, display: bool) -> Option<String> {
    if latex.len() > typune_markdown::math::MAX_FORMULA_BYTES {
        return None;
    }
    let nodes = ratex_parser::parse(latex).ok()?;
    let body = Writer {
        display,
        ..Writer::default()
    }
    .sequence(&nodes)?;
    (!body.is_empty()).then_some(body)
}

fn glyph(token: &str) -> Option<String> {
    // Private-use glyphs in the KaTeX fonts have no such meaning in Cambria Math.
    let mapped = match token {
        "." => ".",
        "\\lvert" | "\\rvert" | "\\vert" => "|",
        "\\lVert" | "\\rVert" | "\\Vert" | "\\|" => "‖",
        "\\{" | "\\lbrace" => "{",
        "\\}" | "\\rbrace" => "}",
        "\\backslash" | "\\textbackslash" => "\\",
        "\\@cdots" | "\\cdots" => "⋯",
        "\\varvdots" | "\\vdots" => "⋮",
        "\\ddots" => "⋱",
        "\\allowbreak" | "\\nobreak" => "",
        "\\ldots" | "\\dots" => "…",
        "\\notin" => "∉",
        "\\ne" | "\\neq" => "≠",
        "\\degree" => "°",
        "\\int" | "\\intop" | "\\smallint" => "∫",
        "\\iint" => "∬",
        "\\iiint" => "∭",
        "\\oint" => "∮",
        "\\oiint" => "∯",
        "\\oiiint" => "∰",
        "\\ " | "~" | "\\space" => " ",
        _ if token.starts_with('\\') => {
            let ch = symbols::get_symbol(token, Mode::Math)
                .or_else(|| symbols::get_symbol(token, Mode::Text))?
                .codepoint?;
            return (!matches!(ch, '\u{e000}'..='\u{f8ff}')).then(|| ch.to_string());
        }
        _ => token,
    };
    Some(mapped.to_owned())
}

fn delimiter(left: &str, right: &str, body: &str) -> Option<String> {
    let side = |s: &str| {
        if s == "." {
            Some(String::new())
        } else {
            glyph(s).map(|s| xml(&s))
        }
    };
    Some(format!(
        r#"<m:d><m:dPr><m:begChr m:val="{}"/><m:endChr m:val="{}"/></m:dPr><m:e>{body}</m:e></m:d>"#,
        side(left)?,
        side(right)?
    ))
}

fn scripts(base: String, sub: String, sup: String, limits: bool) -> String {
    if limits {
        let mut body = base;
        if !sub.is_empty() {
            body = format!("<m:limLow><m:e>{body}</m:e><m:lim>{sub}</m:lim></m:limLow>");
        }
        if !sup.is_empty() {
            body = format!("<m:limUpp><m:e>{body}</m:e><m:lim>{sup}</m:lim></m:limUpp>");
        }
        return body;
    }
    match (sub.is_empty(), sup.is_empty()) {
        (true, true) => base,
        (true, false) => format!("<m:sSup><m:e>{base}</m:e><m:sup>{sup}</m:sup></m:sSup>"),
        (false, true) => format!("<m:sSub><m:e>{base}</m:e><m:sub>{sub}</m:sub></m:sSub>"),
        (false, false) => format!(
            "<m:sSubSup><m:e>{base}</m:e><m:sub>{sub}</m:sub><m:sup>{sup}</m:sup></m:sSubSup>"
        ),
    }
}

#[derive(Default, Clone, Copy)]
struct Writer<'a> {
    display: bool,
    font: &'a str,
    color: Option<&'a str>,
}

impl Writer<'_> {
    fn run(&self, text: &str) -> String {
        let props = match self.font.trim_start_matches('\\') {
            "" => "",
            "mathbf" | "textbf" | "bf" => r#"<m:sty m:val="b"/>"#,
            "boldsymbol" => r#"<m:sty m:val="bi"/>"#,
            "mathit" | "textit" | "it" => r#"<m:sty m:val="i"/>"#,
            "mathbb" => r#"<m:scr m:val="double-struck"/><m:sty m:val="p"/>"#,
            "mathcal" | "mathscr" => r#"<m:scr m:val="script"/><m:sty m:val="p"/>"#,
            "mathfrak" => r#"<m:scr m:val="fraktur"/><m:sty m:val="p"/>"#,
            "mathsf" | "textsf" => r#"<m:scr m:val="sans-serif"/><m:sty m:val="p"/>"#,
            "mathtt" | "texttt" => r#"<m:scr m:val="monospace"/><m:sty m:val="p"/>"#,
            _ => "<m:nor/>",
        };
        let mut style = String::new();
        if !props.is_empty() {
            style = format!("<m:rPr>{props}</m:rPr>");
        }
        if let Some(color) = self.color {
            style.push_str(&format!(r#"<w:rPr><w:color w:val="{color}"/></w:rPr>"#));
        }
        format!(
            r#"<m:r>{style}<m:t xml:space="preserve">{}</m:t></m:r>"#,
            xml(text)
        )
    }

    fn sequence(&self, nodes: &[Node]) -> Option<String> {
        let mut out = String::new();
        let mut pending = 0;
        let mut iter = nodes.iter();
        while let Some(node) = iter.next() {
            // RaTeX expands \not to a prefix containing the combining slash.
            // Word needs it *after* the relation in the same run.
            if let Node::HtmlMathMl { mathml, .. } = node
                && matches!(mathml.as_slice(), [Node::TextOrd { text, .. }] if text == "\u{338}")
            {
                let Node::Atom { text, .. } = iter.next()? else {
                    return None;
                };
                let relation = glyph(text)?;
                let negated = match relation.as_str() {
                    "=" => "≠",
                    "≡" => "≢",
                    "∈" => "∉",
                    "∋" => "∌",
                    "<" => "≮",
                    ">" => "≯",
                    "≤" => "≰",
                    "≥" => "≱",
                    "⊂" => "⊄",
                    "⊃" => "⊅",
                    "≈" => "≉",
                    "∼" => "≁",
                    _ => &format!("{relation}\u{338}"),
                };
                out.push_str(&self.run(negated));
                continue;
            }
            // N-ary operators own their immediate operand in Office Math. Keep
            // it inside m:e so Word does not show an empty placeholder.
            if let Some((name, above, sub, sup)) = nary(node) {
                let sub = self.optional(sub)?;
                let sup = self.optional(sup)?;
                let symbol = xml(&glyph(name)?);
                let location = if above && (self.display || force_limits(node)) {
                    "undOvr"
                } else {
                    "subSup"
                };
                let mut hide = String::new();
                if sub.is_empty() {
                    hide.push_str(r#"<m:subHide m:val="1"/>"#);
                }
                if sup.is_empty() {
                    hide.push_str(r#"<m:supHide m:val="1"/>"#);
                }
                out.push_str(&format!(r#"<m:nary><m:naryPr><m:chr m:val="{symbol}"/><m:limLoc m:val="{location}"/>{hide}</m:naryPr><m:sub>{sub}</m:sub><m:sup>{sup}</m:sup><m:e>"#));
                pending += 1;
            } else {
                out.push_str(&self.node(node)?);
                if !matches!(node, Node::Kern { .. } | Node::SpacingNode { .. }) {
                    for _ in 0..pending {
                        out.push_str("</m:e></m:nary>");
                    }
                    pending = 0;
                }
            }
        }
        for _ in 0..pending {
            out.push_str("</m:e></m:nary>");
        }
        Some(out)
    }

    fn optional(&self, n: Option<&Node>) -> Option<String> {
        match n {
            Some(n) => Writer {
                display: false,
                ..*self
            }
            .node(n),
            None => Some(String::new()),
        }
    }

    fn node(&self, n: &Node) -> Option<String> {
        use Node::*;
        let normal = Writer {
            font: "text",
            ..*self
        };
        Some(match n {
            Atom { text, .. }
            | MathOrd { text, .. }
            | TextOrd { text, .. }
            | OpToken { text, .. }
            | SpacingNode { text, .. } => self.run(&glyph(text)?),
            // The vertical dots macro includes an invisible zero-width strut.
            Rule { width, .. } if width.number == 0.0 => String::new(),
            MathChoice { display, text, .. } => {
                self.sequence(if self.display { display } else { text })?
            }
            HtmlMathMl { mathml: body, .. }
            | OrdGroup { body, .. }
            | MClass { body, .. }
            | Sizing { body, .. }
            | Href { body, .. }
            | Pmb { body, .. } => self.sequence(body)?,
            Styling { style, body, .. } => Writer {
                display: matches!(style, StyleStr::Display),
                ..*self
            }
            .sequence(body)?,
            Font { font, body, .. } => Writer { font, ..*self }.node(body)?,
            Text { font, body, .. } => {
                let writer = Writer {
                    font: font.as_deref().unwrap_or("text"),
                    ..*self
                };
                // A single text run keeps spaces and multi-character words intact.
                let text: Option<String> = body
                    .iter()
                    .map(|child| match child {
                        TextOrd { text, .. } | SpacingNode { text, .. } | Atom { text, .. } => {
                            glyph(text)
                        }
                        _ => None,
                    })
                    .collect();
                if let Some(text) = text {
                    writer.run(&text)
                } else {
                    writer.sequence(body)?
                }
            }
            HBox { body, .. } | OperatorName { body, .. } => normal.sequence(body)?,
            Verb { body, .. } => normal.run(body),
            Color { color, body, .. } => {
                let rgb = match color.as_str() {
                    "red" => "FF0000",
                    "green" => "008000",
                    "blue" => "0000FF",
                    "black" => "000000",
                    "orange" => "FFA500",
                    "purple" => "800080",
                    "gray" | "grey" => "808080",
                    c => c.trim_start_matches('#'),
                };
                let color = if rgb.len() == 6 && rgb.bytes().all(|b| b.is_ascii_hexdigit()) {
                    Some(rgb)
                } else {
                    self.color
                };
                Writer { color, ..*self }.sequence(body)?
            }
            Op {
                body: Some(body), ..
            } => self.sequence(body)?,
            Op {
                name: Some(name),
                symbol: false,
                ..
            } => normal.run(name.trim_start_matches('\\')),
            Op {
                symbol: true,
                name: Some(_),
                ..
            } => self.sequence(std::slice::from_ref(n))?,
            SupSub { base, sub, sup, .. } => {
                if nary(n).is_some() {
                    return self.sequence(std::slice::from_ref(n));
                }
                let base = base.as_deref();
                let limits = match base {
                    Some(Op {
                        limits,
                        always_handle_sup_sub,
                        ..
                    }) => *limits && (self.display || always_handle_sup_sub.unwrap_or(false)),
                    Some(OperatorName { limits, .. }) => *limits,
                    Some(HorizBrace { .. }) => true,
                    _ => false,
                };
                let base = if let Some(node) = base {
                    self.node(node)?
                } else {
                    String::new()
                };
                scripts(
                    base,
                    self.optional(sub.as_deref())?,
                    self.optional(sup.as_deref())?,
                    limits,
                )
            }
            GenFrac {
                numer,
                denom,
                has_bar_line,
                left_delim,
                right_delim,
                ..
            } => {
                let properties = if *has_bar_line {
                    ""
                } else {
                    r#"<m:fPr><m:type m:val="noBar"/></m:fPr>"#
                };
                let inner = Writer {
                    display: false,
                    ..*self
                };
                let f = format!(
                    "<m:f>{properties}<m:num>{}</m:num><m:den>{}</m:den></m:f>",
                    inner.node(numer)?,
                    inner.node(denom)?
                );
                if left_delim.is_some() || right_delim.is_some() {
                    delimiter(
                        left_delim.as_deref().unwrap_or("."),
                        right_delim.as_deref().unwrap_or("."),
                        &f,
                    )?
                } else {
                    f
                }
            }
            Sqrt { body, index, .. } => {
                let hide = if index.is_none() {
                    r#"<m:degHide m:val="1"/>"#
                } else {
                    ""
                };
                format!(
                    "<m:rad><m:radPr>{hide}</m:radPr><m:deg>{}</m:deg><m:e>{}</m:e></m:rad>",
                    self.optional(index.as_deref())?,
                    self.node(body)?
                )
            }
            LeftRight {
                left, right, body, ..
            } => delimiter(left, right, &self.sequence(body)?)?,
            DelimSizing { delim, .. } | Middle { delim, .. } => self.run(&glyph(delim)?),
            Kern { dimension, .. } => {
                let em = match dimension.unit.as_str() {
                    "mu" => dimension.number / 18.,
                    "pt" => dimension.number / 10.,
                    _ => dimension.number,
                };
                if em <= 0. {
                    String::new()
                } else if em >= 0.9 {
                    self.run(&"\u{2003}".repeat(em.round().min(16.) as usize))
                } else {
                    self.run("\u{2009}")
                }
            }
            Overline { body, .. } | Underline { body, .. } => {
                let pos = if matches!(n, Overline { .. }) {
                    "top"
                } else {
                    "bot"
                };
                format!(
                    r#"<m:bar><m:barPr><m:pos m:val="{pos}"/></m:barPr><m:e>{}</m:e></m:bar>"#,
                    self.node(body)?
                )
            }
            Accent { label, base, .. } => {
                let accent = match label.as_str() {
                    "\\bar" => '\u{305}',
                    "\\hat" | "\\widehat" => '\u{302}',
                    "\\tilde" | "\\widetilde" => '\u{303}',
                    "\\vec" | "\\overrightarrow" => '\u{20d7}',
                    "\\overleftarrow" => '\u{20d6}',
                    "\\overleftrightarrow" => '\u{20e1}',
                    "\\dot" => '\u{307}',
                    "\\ddot" => '\u{308}',
                    "\\dddot" => '\u{20db}',
                    "\\ddddot" => '\u{20dc}',
                    "\\acute" => '\u{301}',
                    "\\grave" => '\u{300}',
                    "\\breve" => '\u{306}',
                    "\\check" | "\\widecheck" => '\u{30c}',
                    "\\mathring" => '\u{30a}',
                    _ => return None,
                };
                format!(
                    r#"<m:acc><m:accPr><m:chr m:val="{accent}"/></m:accPr><m:e>{}</m:e></m:acc>"#,
                    self.node(base)?
                )
            }
            AccentUnder { label, base, .. } => {
                let ch = match label.as_str() {
                    "\\underleftarrow" => '←',
                    "\\underrightarrow" => '→',
                    "\\underleftrightarrow" => '↔',
                    "\\utilde" => '~',
                    _ => return None,
                };
                format!(
                    r#"<m:groupChr><m:groupChrPr><m:chr m:val="{ch}"/><m:pos m:val="bot"/><m:vertJc m:val="top"/></m:groupChrPr><m:e>{}</m:e></m:groupChr>"#,
                    self.node(base)?
                )
            }
            HorizBrace { base, is_over, .. } => {
                let (ch, pos, just) = if *is_over {
                    ('⏞', "top", "bot")
                } else {
                    ('⏟', "bot", "top")
                };
                format!(
                    r#"<m:groupChr><m:groupChrPr><m:chr m:val="{ch}"/><m:pos m:val="{pos}"/><m:vertJc m:val="{just}"/></m:groupChrPr><m:e>{}</m:e></m:groupChr>"#,
                    self.node(base)?
                )
            }
            XArrow {
                label, body, below, ..
            } => {
                let arrow = match label.as_str() {
                    "\\xrightarrow" => "⟶",
                    "\\xleftarrow" => "⟵",
                    "\\xleftrightarrow" => "⟷",
                    "\\xRightarrow" => "⟹",
                    "\\xLeftarrow" => "⟸",
                    "\\xLeftrightarrow" => "⟺",
                    "\\xmapsto" => "⟼",
                    _ => return None,
                };
                scripts(
                    self.run(arrow),
                    self.optional(below.as_deref())?,
                    self.node(body)?,
                    true,
                )
            }
            Enclose { label, body, .. } => {
                let strike = match label.as_str() {
                    "\\fbox" | "\\boxed" => "",
                    "\\cancel" => r#"<m:strikeBLTR m:val="1"/>"#,
                    "\\bcancel" => r#"<m:strikeTLBR m:val="1"/>"#,
                    "\\xcancel" => r#"<m:strikeBLTR m:val="1"/><m:strikeTLBR m:val="1"/>"#,
                    "\\sout" => r#"<m:strikeH m:val="1"/>"#,
                    _ => return None,
                };
                let props = if strike.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<m:borderBoxPr><m:hideTop m:val="1"/><m:hideBot m:val="1"/><m:hideLeft m:val="1"/><m:hideRight m:val="1"/>{strike}</m:borderBoxPr>"#
                    )
                };
                format!(
                    "<m:borderBox>{props}<m:e>{}</m:e></m:borderBox>",
                    self.node(body)?
                )
            }
            Phantom { body, .. } => format!(
                r#"<m:phant><m:phantPr><m:show m:val="0"/></m:phantPr><m:e>{}</m:e></m:phant>"#,
                self.sequence(body)?
            ),
            Array {
                body,
                cols,
                tags,
                col_separation_type,
                hlines_before_row,
                is_cd,
                ..
            } => {
                if is_cd.unwrap_or(false) || hlines_before_row.iter().any(|row| !row.is_empty()) {
                    return None;
                }
                self.array(
                    body,
                    cols.as_deref().unwrap_or_default(),
                    tags.as_deref().unwrap_or_default(),
                    col_separation_type.as_deref(),
                )?
            }
            Tag { body, tag, .. } => format!(
                "{}{}{}",
                self.sequence(body)?,
                self.run("\u{2003}"),
                self.sequence(tag)?
            ),
            NoNumber { .. } => String::new(),
            _ => return None,
        })
    }

    fn array(
        &self,
        rows: &[Vec<Node>],
        cols: &[AlignSpec],
        tags: &[ArrayTag],
        layout: Option<&str>,
    ) -> Option<String> {
        let width = rows.iter().map(Vec::len).max()?;
        if !(1..=63).contains(&width) {
            return None;
        }
        // A multi-argument Office delimiter can draw the full-height divider
        // in an augmented matrix without turning any cell into a picture.
        if cols
            .iter()
            .any(|c| matches!(c.align_type, AlignType::Separator))
        {
            if cols.iter().any(|c| c.align.as_deref() == Some(":")) || !tags.is_empty() {
                return None;
            }
            let mut groups = String::new();
            let mut offset = 0;
            for part in cols.split(|col| matches!(col.align_type, AlignType::Separator)) {
                let end = offset + part.len();
                if part.is_empty() || end > width {
                    return None;
                }
                let matrix = matrix(rows, part, offset..end, |cell| self.node(cell))?;
                groups.push_str(&format!("<m:e>{matrix}</m:e>"));
                offset = end;
            }
            if offset != width {
                return None;
            }
            return Some(format!(
                r#"<m:d><m:dPr><m:begChr m:val=""/><m:sepChr m:val="|"/><m:endChr m:val=""/></m:dPr>{groups}</m:d>"#
            ));
        }
        let aligned = matches!(layout, Some("align" | "gather" | "alignat"));
        if !aligned && tags.is_empty() {
            return matrix(rows, cols, 0..width, |cell| self.node(cell));
        }
        let mut table = String::new();
        for (i, row) in rows.iter().enumerate() {
            let mut cells = String::new();
            for j in 0..width {
                let body = if let Some(cell) = row.get(j) {
                    self.node(cell)?
                } else {
                    String::new()
                };
                if j > 0 {
                    cells.push_str(ALIGN_POINT);
                }
                cells.push_str(&body);
            }
            if let Some(ArrayTag::Explicit(label)) = tags.get(i) {
                let label = format!("{}{}", self.run("\u{2003}"), self.sequence(label)?);
                cells.push_str(&label);
            }
            if rows.len() == 1 && width == 1 {
                return Some(cells);
            }
            table.push_str(&format!("<m:e>{cells}</m:e>"));
        }
        Some(format!("<m:eqArr>{table}</m:eqArr>"))
    }
}

fn matrix(
    rows: &[Vec<Node>],
    cols: &[AlignSpec],
    range: std::ops::Range<usize>,
    emit: impl Fn(&Node) -> Option<String>,
) -> Option<String> {
    let mut table = String::new();
    for row in rows {
        table.push_str("<m:mr>");
        for j in range.clone() {
            table.push_str("<m:e>");
            if let Some(cell) = row.get(j) {
                table.push_str(&emit(cell)?);
            }
            table.push_str("</m:e>");
        }
        table.push_str("</m:mr>");
    }
    let mut columns = String::new();
    for j in 0..range.len() {
        let align = match cols.get(j).and_then(|col| col.align.as_deref()) {
            Some("l") => "left",
            Some("r") => "right",
            _ => "center",
        };
        columns.push_str(&format!(
            r#"<m:mc><m:mcPr><m:count m:val="1"/><m:mcJc m:val="{align}"/></m:mcPr></m:mc>"#
        ));
    }
    Some(format!(
        r#"<m:m><m:mPr><m:plcHide m:val="1"/><m:mcs>{columns}</m:mcs></m:mPr>{table}</m:m>"#
    ))
}

// Inside an equation array Word treats an ampersand as an alignment point.
const ALIGN_POINT: &str = "<m:r><m:t>&amp;</m:t></m:r>";

fn nary(node: &Node) -> Option<(&str, bool, Option<&Node>, Option<&Node>)> {
    let (base, sub, sup) = match node {
        Node::SupSub {
            base: Some(base),
            sub,
            sup,
            ..
        } => (base.as_ref(), sub.as_deref(), sup.as_deref()),
        _ => (node, None, None),
    };
    match base {
        Node::Op {
            symbol: true,
            name: Some(name),
            limits,
            ..
        } => Some((name, *limits, sub, sup)),
        _ => None,
    }
}

fn force_limits(node: &Node) -> bool {
    matches!(node, Node::SupSub{base:Some(base),..} if matches!(base.as_ref(),Node::Op{always_handle_sup_sub:Some(true),..}))
}
