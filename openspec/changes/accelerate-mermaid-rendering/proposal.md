## Why

Opening a document with large bilingual Mermaid flowcharts leaves visible diagrams loading for seconds. Profiling identified repeated system font file access during SVG text conversion and expensive grid searches during flowchart routing.

## What Changes

- Reuse Unicode character maps within a diagram rasterization so fallback checks can share the font data across labels.
- Bound the grid routing work while retaining the renderer's existing obstacle-aware routes.
- Compare cold renders of real diagrams and test that text, arrows, colors, sizing, and enlargement remain usable.

## Capabilities

### New Capabilities

### Modified Capabilities

- `diagram-rendering` defines bounded font fallback and grid routing work for cold renders.

## Impact

The diagram backend and the app's background SVG rasterizer handle the work. Preview and export use the shared sanitized backend output, while diagram rendering stays independent of document versions and Markdown-derived caches.
