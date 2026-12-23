## Context

The same command has different display insets in Visual Edit and preview. In short tutorials the permanent action row consumes a large part of each fence. Users also need a way to connect a reading location and the source without modifying the file.

## Goals / Non-Goals

- Keep code, comments and related instructions visible together across rendered surfaces. Preserve the configured families, palettes and selection mapping.
- Keep visual source references and reading navigation optional. Label text statistics by purpose.
- Leave Markdown syntax, export layout, diagram rendering, callouts, the source editor and stored explicit theme choices alone. The PDF token palette maps the shared shell command class to its existing blue.

## Decisions

- Share compact fence geometry and reveal controls over the edge without changing row height. Map container whitespace through the field projection and keep relative indentation. Use the existing memoized highlighter for shell tokens.
- Use the mixed inline renderer for code spans to support independent fonts, padding and wrap decisions. Bound the keep-together rule for long spans. Use the current spacing settings for a compact shortcut.
- Resolve automatic code colors at render time. Store display toggles with existing preferences and invalidate layout only when geometry changes.
- Resolve source references and outline position from existing document and list indexes. Use rendered prose for the optional reading metric and keep it off the normal typing path.

## Risks / Trade-offs

- Floating controls can overlap long lines. Keep their footprint small and transient, and verify narrow panes and editing actions.
- Visual references identify prose block starts and the shaped positions of individual code lines. Soft wrapping does not consume a source number. Reading counts use Unicode word boundaries on rendered prose and may differ between editors.
- Exercise both palette choices, list continuation, selection and mode switching on the same Chinese article.
