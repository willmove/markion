//! Word-native Mermaid diagrams. The three representations share one layout,
//! one inline extent and one figure paragraph. Only the fallback is a picture.
use super::{
    DOCX_EMU_PER_PIXEL, DocxRenderState, DrawingPlacement, docx_drawing_run, escape_xml_text,
    rasterize_svg_png,
};
use markion_diagram::{
    DiagramBackend, DiagramTheme, MermaidBackend,
    mermaid::{
        DiagramData, DiagramKind, EdgeArrowhead, EdgeDecoration, EdgeLayout, EdgeStyle, Layout,
        NodeLayout, NodeShape, TextBlock,
    },
};
use std::{collections::HashMap, fmt::Write};

impl DocxRenderState {
    pub(super) fn diagram_run(&mut self, language: Option<&str>, code: &str) -> Option<String> {
        let registry = crate::builtin_diagram_registry();
        let backend = registry.backend_id_for_info(language?)?;
        let (render, layout) = if backend == MermaidBackend.id() {
            let (render, layout) = MermaidBackend
                .render_for_export(code, DiagramTheme::Light, registry.limits())
                .ok()?;
            (render, Some(layout))
        } else {
            (
                registry.render(backend, code, DiagramTheme::Light).ok()?,
                None,
            )
        };
        let (png, width, height) = rasterize_svg_png(render.svg())?;
        if self.layout.landscape
            && width >= 800
            && width as f32 >= height as f32 * 1.1
            && (height >= 300 || code.contains("subgraph"))
        {
            self.orientation(true);
        }
        let (cx, cy, _) = self.image_extent(width, height);
        let canvas = layout.as_ref().and_then(|layout| {
            Canvas::render(layout, render.view_box()?, cx, cy, &mut self.next_shape_id)
        });
        let (rid, id, part) = self.add_image("png", "image/png", png);
        let (svg_rid, _, _) =
            self.add_image("svg", "image/svg+xml", render.into_svg().into_bytes());
        Some(docx_drawing_run(
            rid,
            id,
            &part,
            cx,
            cy,
            "Mermaid",
            DrawingPlacement::Diagram { svg_rid, canvas },
        ))
    }
}

pub(super) fn svg_blip(png: u32, svg: u32) -> String {
    format!(
        r#"<a:blip r:embed="rId{png}"><a:extLst><a:ext uri="{{96DAC541-7B7A-43D3-8B79-37D633B846F1}}"><asvg:svgBlip xmlns:asvg="http://schemas.microsoft.com/office/drawing/2016/SVG/main" r:embed="rId{svg}"/></a:ext></a:extLst></a:blip>"#
    )
}

pub(super) fn alternate_run(id: u32, cx: u32, cy: u32, canvas: &str, picture: &str) -> String {
    format!(
        r#"<w:r><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><mc:Choice Requires="wpc wps">
<w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{cx}" cy="{cy}"/><wp:docPr id="{id}" name="Mermaid {id}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>
<a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas"><wpc:wpc><wpc:bg><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill></wpc:bg><wpc:whole/>{canvas}</wpc:wpc></a:graphicData></a:graphic></wp:inline></w:drawing>
</mc:Choice><mc:Fallback>{picture}</mc:Fallback></mc:AlternateContent></w:r>"#
    )
}

// A large editable canvas is expensive for Word to open and manipulate. If any
// object cannot be represented, discard the entire canvas and use its picture.
const MAX_SHAPES: u32 = 512;
const MAX_CANVAS_BYTES: usize = 2 * 1024 * 1024;
const INK: &str = "333333";
type Point = (f32, f32);

struct Canvas {
    xml: String,
    origin: Point,
    scale: f32,
    first_id: u32,
    next_id: u32,
}

#[derive(Clone, Copy)]
struct Rect(f32, f32, f32, f32);

impl Rect {
    fn centered((x, y): Point, w: f32, h: f32) -> Self {
        Self(x - w / 2., y - h / 2., w, h)
    }
}

struct Shape<'a> {
    name: &'static str,
    preset: &'static str,
    fill: &'a str,
    stroke: &'a str,
    width: f32,
    dashed: bool,
    text: &'a str,
    font: f32,
    compartments: bool,
}

impl Default for Shape<'_> {
    fn default() -> Self {
        Self {
            name: "Label",
            preset: "rect",
            fill: "",
            stroke: "",
            width: 1.,
            dashed: false,
            text: INK,
            font: 14.,
            compartments: false,
        }
    }
}

// Only literal RGB values from user-defined styles enter shape attributes.
fn color<'a>(style: &'a Option<String>, default: &'a str) -> &'a str {
    style
        .as_deref()
        .and_then(|s| s.strip_prefix('#'))
        .filter(|s| s.len() == 6 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or(default)
}

fn fill(xml: &mut String, rgb: &str) {
    if rgb.is_empty() {
        xml.push_str("<a:noFill/>");
    } else {
        write!(
            xml,
            r#"<a:solidFill><a:srgbClr val="{rgb}"/></a:solidFill>"#
        )
        .unwrap();
    }
}

impl Canvas {
    fn render(
        layout: &Layout,
        [x, y, w, h]: [f32; 4],
        cx: u32,
        cy: u32,
        next_id: &mut u32,
    ) -> Option<String> {
        use DiagramKind::*;
        if !matches!(layout.kind, Flowchart | Sequence | Class | State | Er)
            || layout.nodes.is_empty()
            || layout.nodes.len() + layout.edges.len() > MAX_SHAPES as usize
        {
            return None;
        }
        let scale = (cx as f32 / w).min(cy as f32 / h);
        if !scale.is_finite() || scale <= 0. {
            return None;
        }
        let mut canvas = Self {
            xml: String::new(),
            origin: (x, y),
            scale,
            first_id: *next_id,
            next_id: *next_id,
        };
        canvas.draw(layout)?;
        if canvas.xml.is_empty() || canvas.xml.len() > MAX_CANVAS_BYTES {
            return None;
        }
        *next_id = canvas.next_id;
        Some(canvas.xml)
    }

    fn begin(&mut self, name: &str) -> Option<u32> {
        if self.next_id - self.first_id >= MAX_SHAPES || self.xml.len() > MAX_CANVAS_BYTES {
            return None;
        }
        let id = self.next_id;
        self.next_id = id.checked_add(1)?;
        write!(
            self.xml,
            r#"<wps:wsp><wps:cNvPr id="{id}" name="{name} {id}"/>"#
        )
        .unwrap();
        Some(id)
    }

    fn transform(&mut self, Rect(x, y, w, h): Rect, flags: &str) -> Option<()> {
        let emu = |v: f32| {
            let v = (v * self.scale).round();
            (v.abs() < i32::MAX as f32).then_some(v as i32)
        };
        let (x, y) = (emu(x - self.origin.0)?, emu(y - self.origin.1)?);
        let (cx, cy) = (emu(w)?.max(1), emu(h)?.max(1));
        write!(self.xml, r#"<wps:spPr><a:xfrm{flags}><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>"#).unwrap();
        Some(())
    }

    fn line(&mut self, rgb: &str, width: f32, dashed: bool, head: &str, tail: &str) {
        let width = (width * self.scale).clamp(3175., 127000.) as u32;
        write!(self.xml, r#"<a:ln w="{width}">"#).unwrap();
        fill(&mut self.xml, rgb);
        if dashed {
            self.xml.push_str(r#"<a:prstDash val="dash"/>"#);
        }
        if !head.is_empty() {
            write!(self.xml, r#"<a:headEnd type="{head}"/>"#).unwrap();
        }
        if !tail.is_empty() {
            write!(self.xml, r#"<a:tailEnd type="{tail}"/>"#).unwrap();
        }
        self.xml.push_str("</a:ln></wps:spPr>");
    }

    fn shape(&mut self, rect: Rect, lines: &[String], shape: Shape) -> Option<u32> {
        let id = self.begin(shape.name)?;
        self.xml.push_str("<wps:cNvSpPr/>");
        self.transform(rect, "")?;
        write!(
            self.xml,
            r#"<a:prstGeom prst="{}"><a:avLst/></a:prstGeom>"#,
            shape.preset
        )
        .unwrap();
        fill(&mut self.xml, shape.fill);
        self.line(shape.stroke, shape.width, shape.dashed, "", "");
        if lines
            .iter()
            .any(|s| !s.is_empty() && !(shape.compartments && s == "---"))
        {
            self.text(lines, shape)?;
        }
        // Word shrinks the whole shape to the text width with wrap="none".
        self.xml.push_str(r#"<wps:bodyPr wrap="square" lIns="0" rIns="0" tIns="0" bIns="0" anchor="ctr"><a:noAutofit/></wps:bodyPr></wps:wsp>"#);
        Some(id)
    }

    fn text(&mut self, lines: &[String], shape: Shape) -> Option<()> {
        let half_points = (1.5 * shape.font * self.scale / DOCX_EMU_PER_PIXEL as f32)
            .round()
            .clamp(2., 160.) as u32;
        let spacing = half_points * 13;
        let rgb = shape.text;
        self.xml.push_str("<wps:txbx><w:txbxContent>");
        for (index, line) in lines.iter().enumerate() {
            if shape.compartments && line == "---" {
                continue;
            }
            let xml_char = |ch| matches!(ch, '\t' | '\n' | '\r' | ' '..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}');
            if self.xml.len() > MAX_CANVAS_BYTES || !line.chars().all(xml_char) {
                return None;
            }
            self.xml.push_str("<w:p><w:pPr>");
            if shape.compartments && lines.get(index + 1).is_some_and(|s| s == "---") {
                self.xml.push_str(r#"<w:pBdr><w:bottom w:val="single" w:sz="5" w:space="1" w:color="7B88A8"/></w:pBdr>"#);
            }
            let bold = if shape.compartments && index == 0 {
                "<w:b/>"
            } else {
                ""
            };
            let text = escape_xml_text(line);
            write!(self.xml, r#"<w:spacing w:before="0" w:after="0" w:line="{spacing}" w:lineRule="exact"/><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Microsoft YaHei"/>{bold}<w:color w:val="{rgb}"/><w:sz w:val="{half_points}"/><w:szCs w:val="{half_points}"/></w:rPr><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#).unwrap();
        }
        self.xml.push_str("</w:txbxContent></wps:txbx>");
        Some(())
    }

    fn node(&mut self, node: &NodeLayout, kind: DiagramKind) -> Option<u32> {
        use NodeShape::*;
        if node.icon.is_some() || node.width <= 0. || node.height <= 0. {
            return None;
        }
        let preset = match node.shape {
            Rectangle | ActorBox | ForkJoin | Text => "rect",
            RoundRect => "roundRect",
            Stadium => "flowChartTerminator",
            Subroutine => "flowChartPredefinedProcess",
            Cylinder => "can",
            Circle | DoubleCircle => "ellipse",
            Diamond => "diamond",
            Hexagon => "hexagon",
            Parallelogram | ParallelogramAlt => "parallelogram",
            Trapezoid | TrapezoidAlt => "trapezoid",
            Asymmetric => "pentagon",
            MindmapDefault => return None,
        };
        let marker =
            kind == DiagramKind::State && matches!(node.shape, Circle | ForkJoin | DoubleCircle);
        let (bg, border) = match node.shape {
            Text => ("", ""),
            DoubleCircle => ("FFFFFF", INK),
            _ if marker => (INK, INK),
            _ => ("ECECFF", "7B88A8"),
        };
        let rect = Rect(node.x, node.y, node.width, node.height);
        let id = self.shape(
            rect,
            &node.label.lines,
            Shape {
                name: "Node",
                preset,
                fill: color(&node.style.fill, bg),
                stroke: color(&node.style.stroke, border),
                width: node.style.stroke_width.unwrap_or(1.),
                dashed: node.style.stroke_dasharray.is_some(),
                text: color(&node.style.text_color, INK),
                font: 15.,
                compartments: matches!(kind, DiagramKind::Class | DiagramKind::Er),
            },
        )?;
        if node.shape == DoubleCircle {
            let inset = if marker { 3. } else { 4. };
            self.shape(
                Rect(
                    node.x + inset,
                    node.y + inset,
                    node.width - 2. * inset,
                    node.height - 2. * inset,
                ),
                &[],
                Shape {
                    name: "Ring",
                    preset: "ellipse",
                    fill: if marker { INK } else { "" },
                    stroke: INK,
                    ..Default::default()
                },
            )?;
        }
        Some(id)
    }

    fn label(&mut self, at: Point, label: &TextBlock, text: &str, fill: &str) -> Option<()> {
        if !label.lines.is_empty() {
            self.shape(
                Rect::centered(at, label.width + 5., label.height * 0.88),
                &label.lines,
                Shape {
                    text,
                    fill,
                    ..Default::default()
                },
            )?;
        }
        Some(())
    }

    fn note(&mut self, rect: Rect, label: &TextBlock) -> Option<()> {
        self.shape(
            rect,
            &label.lines,
            Shape {
                name: "Note",
                fill: "FFF5AD",
                stroke: "A48E38",
                ..Default::default()
            },
        )?;
        Some(())
    }

    fn draw(&mut self, layout: &Layout) -> Option<()> {
        for group in &layout.subgraphs {
            if group.icon.is_some() {
                return None;
            }
            self.shape(
                Rect(group.x, group.y, group.width, group.height),
                &[],
                Shape {
                    name: "Group",
                    fill: color(&group.style.fill, "FFFFDE"),
                    stroke: color(&group.style.stroke, "AAAA6B"),
                    ..Default::default()
                },
            )?;
            self.label(
                (
                    group.x + group.width / 2.,
                    group.y + group.label_block.height / 2. + 3.,
                ),
                &group.label_block,
                color(&group.style.text_color, INK),
                "",
            )?;
        }
        match &layout.diagram {
            DiagramData::Graph { state_notes } => {
                for note in state_notes {
                    self.note(Rect(note.x, note.y, note.width, note.height), &note.label)?;
                }
            }
            DiagramData::Sequence(seq) => {
                for b in &seq.boxes {
                    self.shape(
                        Rect(b.x, b.y, b.width, b.height),
                        &[],
                        Shape {
                            name: "Group",
                            fill: color(&b.color, "F2F4FA"),
                            ..Default::default()
                        },
                    )?;
                    if let Some(label) = &b.label {
                        self.label(
                            (b.x + 12. + label.width / 2., b.y + 14. + label.height / 2.),
                            label,
                            INK,
                            "",
                        )?;
                    }
                }
                for frame in &seq.frames {
                    self.shape(
                        Rect(frame.x, frame.y, frame.width, frame.height),
                        &[],
                        Shape {
                            name: "Frame",
                            stroke: "7B88A8",
                            dashed: true,
                            ..Default::default()
                        },
                    )?;
                    for &y in &frame.dividers {
                        self.connector(
                            &[(frame.x, y), (frame.x + frame.width, y)],
                            None,
                            None,
                            None,
                        )?;
                    }
                    self.label(
                        (frame.label.x, frame.label.y),
                        &frame.label.text,
                        INK,
                        "ECECFF",
                    )?;
                    for label in &frame.section_labels {
                        self.label((label.x, label.y), &label.text, INK, "FFFFFF")?;
                    }
                }
                for l in &seq.lifelines {
                    self.connector(&[(l.x, l.y1), (l.x, l.y2)], None, None, None)?;
                }
                for a in &seq.activations {
                    self.shape(
                        Rect(a.x, a.y, a.width, a.height),
                        &[],
                        Shape {
                            name: "Activation",
                            stroke: "7B88A8",
                            fill: "FFFFFF",
                            ..Default::default()
                        },
                    )?;
                }
                for node in &seq.footboxes {
                    self.node(node, layout.kind)?;
                }
                for note in &seq.notes {
                    self.note(Rect(note.x, note.y, note.width, note.height), &note.label)?;
                }
                for n in &seq.numbers {
                    self.shape(
                        Rect::centered((n.x, n.y), 22., 22.),
                        &[n.value.to_string()],
                        Shape {
                            name: "Number",
                            preset: "ellipse",
                            text: "FFFFFF",
                            fill: "485679",
                            font: 12.,
                            ..Default::default()
                        },
                    )?;
                }
            }
            _ => return None,
        }
        let mut ids = HashMap::new();
        for (key, node) in &layout.nodes {
            if !node.hidden {
                ids.insert(key, self.node(node, layout.kind)?);
            }
        }
        if ids.is_empty() {
            return None;
        }
        for edge in &layout.edges {
            // Sequence messages end at a time along a lifeline. Snapping them
            // to participant headers would collapse the entire time axis.
            let site = |key: &String, point| {
                if layout.kind == DiagramKind::Sequence {
                    return None;
                }
                Some(connection_site(
                    *ids.get(key)?,
                    layout.nodes.get(key)?,
                    point,
                ))
            };
            let start = site(&edge.from, *edge.points.first()?);
            let end = site(&edge.to, *edge.points.last()?);
            self.connector(&edge.points, start, end, Some(edge))?;
        }
        // Place labels above the complete line layer.
        for edge in &layout.edges {
            if let Some(label) = &edge.label {
                let a = edge.points.first()?;
                let b = edge.points.last()?;
                let at = edge
                    .label_anchor
                    .unwrap_or(((a.0 + b.0) / 2., (a.1 + b.1) / 2.));
                self.label(
                    at,
                    label,
                    color(&edge.override_style.label_color, INK),
                    "FFFFFF",
                )?;
            }
            let p = &edge.points;
            self.endpoint(p[0], p[1], edge.start_decoration, edge.start_label.as_ref())?;
            self.endpoint(
                p[p.len() - 1],
                p[p.len() - 2],
                edge.end_decoration,
                edge.end_label.as_ref(),
            )?;
        }
        Some(())
    }

    // DrawingML has no crow's-foot line ends. Put editable multiplicities
    // beside the respective endpoints, clear of the central relationship label.
    fn endpoint(
        &mut self,
        (x, y): Point,
        next: Point,
        decoration: Option<EdgeDecoration>,
        label: Option<&TextBlock>,
    ) -> Option<()> {
        use EdgeDecoration::*;
        let dx = next.0 - x;
        let dy = next.1 - y;
        let vertical = dy.abs() > dx.abs();
        let at = |width: f32| {
            if vertical {
                (x + width / 2. + 6., y + dy.signum() * 11.)
            } else {
                (x + dx.signum() * (width / 2. + 3.), y - 12.)
            }
        };
        let symbol = match decoration {
            Some(CrowsFootOne) => "1",
            Some(CrowsFootMany) => "1..*",
            Some(CrowsFootZeroMany) => "0..*",
            Some(CrowsFootZeroOne) => "0..1",
            Some(Diamond) => "◇",
            Some(Cross) => "×",
            _ => "",
        };
        if !symbol.is_empty() {
            let centered = matches!(decoration, Some(Diamond | Cross));
            let pos = if centered {
                let length = dx.hypot(dy).max(1.);
                (x + dx * 8. / length, y + dy * 8. / length)
            } else {
                at(26.)
            };
            self.shape(
                Rect::centered(pos, if centered { 16. } else { 26. }, 17.),
                &[symbol.to_owned()],
                Shape {
                    name: "Marker",
                    font: if centered { 16. } else { 12. },
                    fill: "FFFFFF",
                    ..Default::default()
                },
            )?;
        }
        if let Some(label) = label {
            self.label(at(label.width + 6.), label, INK, "FFFFFF")?;
        }
        Some(())
    }

    fn connector(
        &mut self,
        points: &[Point],
        start: Option<Site>,
        end: Option<Site>,
        edge: Option<&EdgeLayout>,
    ) -> Option<()> {
        if points.len() < 2 || points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return None;
        }
        self.begin(if edge.is_some() { "Connector" } else { "Guide" })?;
        self.xml.push_str("<wps:cNvCnPr>");
        for (tag, site) in [("stCxn", start), ("endCxn", end)] {
            if let Some(Site { id, index, .. }) = site {
                write!(self.xml, r#"<a:{tag} id="{id}" idx="{index}"/>"#).unwrap();
            }
        }
        self.xml.push_str("</wps:cNvCnPr>");
        self.route(points, start.map(|s| s.point), end.map(|s| s.point))?;
        self.xml.push_str("<a:noFill/>");
        if let Some(edge) = edge {
            let style = &edge.override_style;
            let width = if edge.style == EdgeStyle::Thick {
                3.
            } else {
                1.5
            };
            self.line(
                color(&style.stroke, INK),
                style.stroke_width.unwrap_or(width),
                edge.style == EdgeStyle::Dotted || style.dasharray.is_some(),
                arrow(
                    edge.arrow_start,
                    edge.arrow_start_kind,
                    edge.start_decoration,
                ),
                arrow(edge.arrow_end, edge.arrow_end_kind, edge.end_decoration),
            );
        } else {
            self.line("7B88A8", 1., true, "", "");
        }
        self.xml.push_str("<wps:bodyPr/></wps:wsp>");
        Some(())
    }

    // Use Word's own adjustable elbows. Presets start horizontally, so for
    // a vertical departure compute the path in a quarter-turned local frame.
    fn route(&mut self, p: &[Point], start: Option<Point>, end: Option<Point>) -> Option<()> {
        let n = p.len();
        let a = start.unwrap_or(p[0]);
        let b = end.unwrap_or(p[n - 1]);
        let vertical = |a: Point, b: Point| (a.1 - b.1).abs() > (a.0 - b.0).abs();
        let turn = n > 2 && vertical(p[0], p[1]);
        let local = |(x, y): Point| if turn { (y, -x) } else { (x, y) };
        let (x, y) = local(a);
        let (x2, y2) = local(b);
        let (dx, dy) = (x2 - x, y2 - y);
        let mut flags = String::new();
        if turn {
            flags.push_str(r#" rot="5400000""#);
        }
        if dx < 0. {
            flags.push_str(r#" flipH="1""#);
        }
        if dy < 0. {
            flags.push_str(r#" flipV="1""#);
        }
        let straight = n == 2
            || (dy.abs() < 1.
                && dx.abs() > 1.
                && p.iter().all(|&point| (local(point).1 - y).abs() < 1.));
        let min = if straight { 0. } else { 1. };
        self.transform(
            Rect::centered(
                ((a.0 + b.0) / 2., (a.1 + b.1) / 2.),
                dx.abs().max(min),
                dy.abs().max(min),
            ),
            &flags,
        )?;
        let mut adjustments = String::new();
        let mut adjust = |i, distance: f32, span: f32| {
            let span = span.abs().max(1.).copysign(span);
            let value = (100_000. * distance / span).round() as i32;
            write!(adjustments, r#"<a:gd name="adj{i}" fmla="val {value}"/>"#).unwrap();
        };
        let preset = if straight {
            "straightConnector1"
        } else if turn != vertical(p[n - 2], p[n - 1]) {
            if n >= 5 {
                adjust(1, local(p[1]).0 - x, dx);
                adjust(2, local(p[n - 2]).1 - y, dy);
                "bentConnector4"
            } else {
                "bentConnector2"
            }
        } else if n >= 6 {
            adjust(1, local(p[1]).0 - x, dx);
            adjust(2, local(p[n / 2]).1 - y, dy);
            adjust(3, local(p[n - 2]).0 - x, dx);
            "bentConnector5"
        } else {
            adjust(1, (local(p[1]).0 + local(p[n - 2]).0) / 2. - x, dx);
            "bentConnector3"
        };
        write!(
            self.xml,
            r#"<a:prstGeom prst="{preset}"><a:avLst>{adjustments}</a:avLst></a:prstGeom>"#
        )
        .unwrap();
        Some(())
    }
}

#[derive(Clone, Copy)]
struct Site {
    id: u32,
    index: u32,
    point: Point,
}

fn connection_site(id: u32, node: &NodeLayout, p: Point) -> Site {
    let (x, y) = (node.x, node.y);
    let (w, h) = (node.width, node.height);
    let sites = [
        (x + w / 2., y),
        (x, y + h / 2.),
        (x + w / 2., y + h),
        (x + w, y + h / 2.),
    ];
    // Choose the side that the path actually touches. For a wide rectangle a
    // port near its lower corner can be closer to the right site's midpoint.
    let dx = (p.0 - x) / w - 0.5;
    let dy = (p.1 - y) / h - 0.5;
    let index = if dx.abs() > dy.abs() {
        if dx < 0. { 1 } else { 3 }
    } else if dy < 0. {
        0
    } else {
        2
    };
    let point = sites[index];
    // Ellipses include diagonal connection sites between the cardinal ones.
    let step = if matches!(node.shape, NodeShape::Circle | NodeShape::DoubleCircle) {
        2
    } else {
        1
    };
    Site {
        id,
        index: index as u32 * step,
        point,
    }
}

fn arrow(
    enabled: bool,
    kind: Option<EdgeArrowhead>,
    decoration: Option<EdgeDecoration>,
) -> &'static str {
    match decoration {
        Some(EdgeDecoration::DiamondFilled) => "diamond",
        Some(EdgeDecoration::Circle) => "oval",
        Some(_) => "",
        None if !enabled => "",
        None if kind == Some(EdgeArrowhead::ClassDependency) => "arrow",
        None => "triangle",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_layout_escapes_text_and_rejects_partial_drawings() {
        let (render, mut layout) = MermaidBackend
            .render_for_export(
                "flowchart LR\nA --> B",
                DiagramTheme::Light,
                Default::default(),
            )
            .unwrap();
        let view = render.view_box().unwrap();
        let mut next_id = 10;
        let draw =
            |layout: &Layout, id: &mut u32| Canvas::render(layout, view, 1500000, 700000, id);
        let node = layout.nodes.get_mut("A").unwrap();
        node.label.lines = vec!["<节点> & \"A\"".into()];
        node.style.fill = Some("#ff\"bad".into());
        let xml = draw(&layout, &mut next_id).unwrap();
        assert!(xml.contains("&lt;节点&gt; &amp; &quot;A&quot;"));
        assert!(!xml.contains("#ff") && !xml.contains("bad"));
        assert_eq!(next_id, 13);

        let edge = layout.edges[0].clone();
        layout.edges[0].points.truncate(1);
        assert!(draw(&layout, &mut next_id).is_none());
        layout.edges[0] = edge.clone();
        layout.edges[0].points[0].0 = f32::NAN;
        assert!(draw(&layout, &mut next_id).is_none());
        layout.edges = vec![edge; MAX_SHAPES as usize];
        assert!(draw(&layout, &mut next_id).is_none());
        assert_eq!(next_id, 13);
    }
}
