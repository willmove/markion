pub use mermaid_rs_renderer::{
    DiagramKind, EdgeArrowhead, EdgeDecoration, EdgeLayout, EdgeStyle, Layout, NodeLayout,
    NodeShape,
    layout::{DiagramData, TextBlock},
};
use mermaid_rs_renderer::{
    ParseError, RenderOptions, Theme, compute_layout, parse_mermaid_strict, render_svg,
};

use crate::{
    DiagramBackend, DiagramError, DiagramErrorKind, DiagramLimits, DiagramRender,
    DiagramRenderRequest, DiagramTheme, RawDiagramRender,
};

// The renderer uses this budget for both the grid area and each search.
// Larger grids can make port assignment test many expensive routes before
// edge routing even starts. Use the existing alternate router for those grids.
const GRID_ROUTING_STEP_LIMIT: usize = 16_000;

#[derive(Debug, Clone, Copy, Default)]
pub struct MermaidBackend;

impl DiagramBackend for MermaidBackend {
    fn id(&self) -> &'static str {
        "mermaid"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["mermaid"]
    }

    fn render(&self, request: &DiagramRenderRequest) -> Result<RawDiagramRender, DiagramError> {
        Self::render_layout(request).map(|(svg, _)| svg)
    }
}

impl MermaidBackend {
    /// Exporters can reuse the renderer's geometry without a second parse or
    /// adding layout data to the preview cache. Layout strings are untrusted.
    pub fn render_for_export(
        self,
        source: &str,
        theme: DiagramTheme,
        limits: DiagramLimits,
    ) -> Result<(DiagramRender, Layout), DiagramError> {
        limits.render_checked(self.id(), source, theme, Self::render_layout)
    }

    fn render_layout(
        request: &DiagramRenderRequest,
    ) -> Result<(RawDiagramRender, Layout), DiagramError> {
        let mut options = RenderOptions {
            theme: match request.theme {
                DiagramTheme::Light => Theme::mermaid_default(),
                DiagramTheme::Dark => Theme::dark(),
            },
            ..RenderOptions::default()
        };
        options.layout.flowchart.routing.max_steps = GRID_ROUTING_STEP_LIMIT;
        let parsed = parse_mermaid_strict(&request.source).map_err(map_parse_error)?;
        let layout = compute_layout(&parsed.graph, &options.theme, &options.layout);
        let svg = render_svg(&layout, &options.theme, &options.layout);
        Ok((RawDiagramRender::svg(svg), layout))
    }
}

fn map_parse_error(error: ParseError) -> DiagramError {
    match error {
        ParseError::UnknownParticipant { line, .. } => {
            DiagramError::new(DiagramErrorKind::InvalidSource, error.to_string()).at(line, None)
        }
        ParseError::UnclosedSubgraph { opened_at } => {
            DiagramError::new(DiagramErrorKind::InvalidSource, error.to_string())
                .at(opened_at, None)
        }
        ParseError::UnexpectedToken { line, col, .. }
        | ParseError::InvalidDirective { line, col, .. } => {
            DiagramError::new(DiagramErrorKind::InvalidSource, error.to_string())
                .at(line, Some(col))
        }
        _ => DiagramError::new(DiagramErrorKind::RenderFailed, error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DiagramRegistry, DiagramSize};

    fn registry() -> DiagramRegistry {
        let mut registry = DiagramRegistry::new();
        registry.register(MermaidBackend).unwrap();
        registry
    }

    #[test]
    fn export_layout_shares_preview_svg_and_limits() {
        let registry = registry();
        let source = "flowchart LR\nA[开始] --> B[结束]";
        let render = |limits| MermaidBackend.render_for_export(source, DiagramTheme::Light, limits);
        let (export, layout) = render(registry.limits()).unwrap();
        let preview = registry
            .render_info("mermaid", source, DiagramTheme::Light)
            .unwrap();
        assert_eq!(export.svg(), preview.svg());
        assert_eq!(layout.nodes.len(), 2);
        assert_eq!(layout.edges.len(), 1);
        assert_eq!(
            render(DiagramLimits {
                max_source_bytes: 1,
                ..Default::default()
            })
            .unwrap_err()
            .kind(),
            DiagramErrorKind::InputTooLarge
        );
        assert_eq!(
            render(DiagramLimits {
                max_output_bytes: 1,
                ..Default::default()
            })
            .unwrap_err()
            .kind(),
            DiagramErrorKind::UnsafeOutput
        );
        assert!(
            MermaidBackend
                .render_for_export("not a diagram", DiagramTheme::Light, registry.limits())
                .is_err()
        );
    }

    #[test]
    fn representative_diagram_families_render_to_sanitized_svg() {
        let fixtures = [
            "flowchart LR\nA[Start] --> B[End]",
            "sequenceDiagram\nAlice->>Bob: Hello",
            "classDiagram\nclass Animal\nAnimal : +name",
            "stateDiagram-v2\n[*] --> Ready\nReady --> [*]",
            "erDiagram\nCUSTOMER ||--o{ ORDER : places",
            "pie title Pets\n\"Dogs\" : 60\n\"Cats\" : 40",
        ];
        for fixture in fixtures {
            let render = registry()
                .render("mermaid", fixture, DiagramTheme::Light)
                .unwrap_or_else(|error| panic!("fixture failed: {fixture}\n{error}"));
            assert!(render.svg().contains("<svg"));
            assert!(render.intrinsic_size().is_some());
        }
    }

    #[test]
    fn dark_and_light_outputs_are_distinct_and_sized() {
        let registry = registry();
        let source = "flowchart LR\nA --> B";
        let light = registry
            .render("mermaid", source, DiagramTheme::Light)
            .unwrap();
        let dark = registry
            .render("mermaid", source, DiagramTheme::Dark)
            .unwrap();
        assert_ne!(light.svg(), dark.svg());
        assert!(matches!(
            light.intrinsic_size(),
            Some(DiagramSize { width, height }) if width > 0.0 && height > 0.0
        ));
    }

    #[test]
    fn wide_grouped_flowchart_keeps_labels_and_connections() {
        let source = r#"flowchart LR
subgraph Ingest [采集流程]
A[Ingest original media] --> B[Decode video and audio] --> C[Validate timestamps]
end
subgraph Processing [处理流程]
D[Align audio and video streams] --> E[Compute image features] --> F[Review the processing result]
end
subgraph Delivery [交付流程]
G[Package the approved files] --> H[Check delivery metadata] --> I[Publish final media]
end
C -->|校验| D
A --> F
F --> G
D --> H
I --> B
"#;
        let render = registry()
            .render("mermaid", source, DiagramTheme::Light)
            .unwrap();
        assert!(matches!(render.intrinsic_size(), Some(size) if size.width > 1000.0));
        let svg = render.svg();
        for label in ["采集流程", "处理流程", "交付流程", "校验"] {
            assert!(svg.contains(label), "missing label: {label}");
        }
        assert_eq!(svg.matches("class=\"edgePath\"").count(), 11);
        assert_eq!(svg.matches("<polygon ").count(), 11);
        usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default()).unwrap();
    }

    #[test]
    fn invalid_source_keeps_structured_location() {
        let error = registry()
            .render(
                "mermaid",
                "flowchart LR\nsubgraph MissingEnd\nA --> B",
                DiagramTheme::Light,
            )
            .unwrap_err();
        assert_eq!(error.kind(), DiagramErrorKind::InvalidSource);
        assert!(error.location().is_some());
    }

    #[test]
    fn sanitized_output_is_decodable_by_gpui_usvg_version() {
        let render = registry()
            .render(
                "mermaid",
                "flowchart TD\nA[Safe] --> B[SVG]",
                DiagramTheme::Light,
            )
            .unwrap();
        let tree = usvg::Tree::from_data(render.svg().as_bytes(), &usvg::Options::default());
        assert!(tree.is_ok());
    }
}
