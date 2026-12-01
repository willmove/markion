## MODIFIED Requirements

### Requirement: Diagram rendering is asynchronous, theme-aware, and memoized
Preview diagram rendering and rasterization SHALL execute outside the GPUI frame path and SHALL use a bounded application-level cache keyed by backend identifier, authored source, and light/dark diagram theme. Entries SHALL distinguish pending, ready, and error states; a ready entry SHALL carry the rasterized image together with the presentation size used to display it. The cache SHALL bound both the number of entries and the total completed raster bytes; least-recently-completed offscreen entries SHALL be eligible for eviction to make room. Visual Edit, Split Preview, and Read mode SHALL schedule diagram renders for blocks visible in the rendered viewport and protect visible completed entries from eviction. If a single raster exceeds the total budget, the result SHALL be rejected. A raster that fits the total budget but cannot fit alongside the visible rasters SHALL show a localized fallback with its authored source and retry when sufficient space becomes available. Concurrent requests for the same key SHALL share one render; completed results MAY be reused across tabs and document versions. Pending entries MUST NOT be evicted solely to admit new work. Diagram rendering, rasterization, and theme switching SHALL NOT mutate document text, increment the document version, invalidate Markdown-derived caches, or reparse the document.

#### Scenario: Repeated frame reuses completed diagram
- **WHEN** multiple frames present the same backend, source, and theme without a document edit
- **THEN** the cached result is reused and neither the backend nor the rasterizer is invoked again

#### Scenario: Duplicate pending request is deduplicated
- **WHEN** the same diagram key is requested while its background render is still pending
- **THEN** no second backend render is launched and both presentations observe the pending entry

#### Scenario: Rasterization stays off the frame path
- **WHEN** a diagram cache entry is missing and a render is scheduled
- **THEN** sanitization and rasterization both complete on a background executor before the entry becomes ready
- **AND** no frame decodes or rasterizes diagram SVG while painting

#### Scenario: Theme switch uses an independent cache key
- **WHEN** the active Markion theme changes between light and dark while the document text is unchanged
- **THEN** the appropriate diagram theme result is requested or reused without reparsing Markdown or changing the document version

#### Scenario: Stale completion cannot overwrite document state
- **WHEN** a background diagram render completes after the authored fence has changed or its tab has closed
- **THEN** the result can populate only its immutable cache key and cannot replace newer preview blocks or mutate any document cache

#### Scenario: Completed raster byte budget is enforced
- **WHEN** completing a diagram raster would push total completed raster bytes over the configured budget
- **THEN** older offscreen entries can be evicted to make room, and the completion is rejected if the single raster exceeds the budget
- **AND** pending entries remain resident

#### Scenario: A long document exceeds the raster budget
- **WHEN** an unchanged document contains diagrams whose combined raster size exceeds the cache budget
- **THEN** repeated frames retain the displayed diagram and do not re-render offscreen diagrams to refill the cache
- **AND** scrolling a missing diagram into the viewport schedules it for rendering

#### Scenario: Simultaneous visible diagrams exhaust the raster budget
- **WHEN** a result fits the total raster budget but cannot fit alongside the other currently visible rasters
- **THEN** the visible rasters remain available and the result has a stable source fallback
- **AND** repeated frames do not schedule it again until enough space becomes available
