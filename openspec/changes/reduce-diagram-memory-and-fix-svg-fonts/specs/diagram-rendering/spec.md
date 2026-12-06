## ADDED Requirements

### Requirement: Diagram and SVG rasterization reuses a bounded shared font cache
Diagram and preview SVG rasterization SHALL resolve and cache selected system font bytes and character-coverage tables through a process-shared bounded cache rather than copying font files per render. Cached font data SHALL stay bounded in total bytes, preserve `usvg` fallback exclusion rules, and remain safe when called concurrently from background threads.

#### Scenario: Repeated diagram renders reuse loaded font data
- **WHEN** multiple Mermaid diagrams or SVG images with CJK text rasterize in the same process
- **THEN** each selected system font file is copied into the shared cache at most once within the byte budget
- **AND** subsequent renders reuse the shared cached database and character maps

### Requirement: Background diagram renders respect a concurrency cap
Markion SHALL bound simultaneous in-flight background diagram renders and queue additional visible pending diagram keys until an active slot completes. Queued keys SHALL retain pending deduplication and non-eviction semantics and SHALL NOT mutate canonical document state.

#### Scenario: Multiple visible diagrams drain through the bounded render queue
- **WHEN** more uncached diagrams enter the viewport than the in-flight concurrency limit allows
- **THEN** at most the concurrency limit run simultaneously on the background executor
- **AND** completing each render starts the next queued pending diagram until all visible diagrams settle

### Requirement: Generic SVG font families resolve to installed system faces
When initializing system font databases for preview SVG, diagram, and export rasterization, Markion SHALL verify that `sans-serif`, `serif`, and `monospace` generic families resolve to an installed face and bind any unresolved generic family to an installed system fallback so `<text>` labels are retained on platforms without GNU FreeFont.

#### Scenario: Generic sans-serif SVG text renders on Linux without FreeSans
- **WHEN** an SVG declares `<text font-family="Arial, Helvetica, sans-serif">SVG Test</text>` and `FreeSans` is absent from the system font database
- **THEN** the initialized font database resolves `sans-serif` to an installed face
- **AND** the rasterized SVG retains visible text pixels instead of dropping the `<text>` element
