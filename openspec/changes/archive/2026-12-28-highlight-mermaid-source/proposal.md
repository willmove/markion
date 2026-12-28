## Why

Authors need to teach Mermaid syntax and share copyable examples, including the Markdown fences themselves. Markion renders `mermaid` as a diagram and currently reserves its Mermaid lexer for standalone files.

## What Changes

- Recognize `mmd` and `mermaid-source` as highlighted code fences. A longer outer fence can include the literal Mermaid opening and closing lines.
- Highlight visible Mermaid source in the existing diagram editor and fallback views while retaining diagram dispatch for `mermaid`.
- Document the examples in the bilingual user guide.

Non-goals include changing diagram rendering, inferring languages for unlabelled blocks, adding a formatter or changing Markdown syntax.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `code-and-math` gains explicit language identifiers for Mermaid source examples.
- `diagram-rendering` gains syntax highlighting for visible Mermaid source.

## Impact

Reuse the standalone lexer in `src/highlight.rs`, the existing language and code cache, and the source projection in `src/app/preview.rs`. Keep document versions, per-version Markdown caches, diagram cache keys and source editing unchanged. No new dependencies or settings.
