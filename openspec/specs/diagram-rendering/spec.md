# diagram-rendering Specification

## Purpose
Render supported fenced diagrams as passive, bounded previews while preserving editable Markdown source and asynchronous cache behavior.

## Requirements

### Requirement: Extensible diagram backend registry
The system SHALL provide a GUI-free diagram backend contract and registry in the `markion-diagram` workspace crate. Each backend SHALL expose a stable identifier, one or more fenced-language aliases, and static rendering through owned request/result/error types. Registry dispatch SHALL normalize the first fenced info-string token using ASCII case-insensitive matching, reject duplicate identifiers or aliases, and allow a new compile-time backend to be added by implementing the backend trait and registering an instance without changing Markdown parsing or GPUI types.

#### Scenario: Registered alias resolves to its backend
- **WHEN** a backend registers the alias `mermaid` and the registry receives a fenced info string whose first token is `Mermaid`
- **THEN** the registry resolves that fence to the registered backend using ASCII case-insensitive matching

#### Scenario: Duplicate registration is rejected
- **WHEN** two backends attempt to register the same normalized identifier or fenced-language alias
- **THEN** registry construction fails with a typed duplicate-registration error

#### Scenario: Member crate stays headless
- **WHEN** `cargo test -p markion-diagram` runs without GPUI or platform GUI libraries
- **THEN** the backend contract, registry, sanitization, and enabled backend tests compile and run successfully

### Requirement: Mermaid fenced diagrams render as static preview images
Markion SHALL register an in-process Mermaid backend and SHALL present a fenced code block as a Mermaid diagram when the first info-string token is `mermaid`, matched ASCII case-insensitively. Successful results SHALL be sanitized passive SVG rasterized by Markion and presented through GPUI's static image path in Split Preview and Read mode. The presented diagram SHALL reproduce the color channels the backend authored, SHALL include every text label the sanitized SVG declares, SHALL be rasterized above one device pixel per SVG unit so text and strokes remain sharp, and SHALL preserve the sanitized intrinsic aspect ratio at every preview width. Markion SHALL NOT require Node.js, Chromium, a WebView, a subprocess, network access, or temporary files for Mermaid preview.

#### Scenario: Valid Mermaid fence renders in Split Preview
- **WHEN** Split Preview contains a valid fenced block beginning with ` ```mermaid `
- **THEN** the preview displays the Mermaid backend's static diagram instead of syntax-highlighted source

#### Scenario: Valid Mermaid fence renders in Read mode
- **WHEN** Read mode contains a valid Mermaid fenced block
- **THEN** the same static diagram semantics are used without making the preview editable

#### Scenario: Rendered diagram preserves authored colors
- **WHEN** a sanitized diagram SVG declares a fill or stroke color
- **THEN** the pixels presented to GPUI carry that color's channels in the byte order GPUI renders as BGRA
- **AND** a red-dominant authored color is not presented as a blue-dominant one

#### Scenario: Rendered diagram retains its text labels
- **WHEN** a sanitized diagram SVG contains `<text>` nodes, including nodes whose labels are CJK
- **THEN** the rasterizer resolves fonts through a populated font database and the presented diagram contains those labels

#### Scenario: Rendered diagram is rasterized for display sharpness
- **WHEN** a diagram with a known sanitized intrinsic size is rasterized for preview
- **THEN** the resulting image is supersampled above one device pixel per SVG unit
- **AND** it is presented at the sanitized intrinsic size rather than at its raw pixel dimensions

#### Scenario: Diagram is presented at its intrinsic size, not its raster size
- **WHEN** a supersampled diagram raster is presented in preview
- **THEN** the element is sized from the sanitized intrinsic size rather than the raster's pixel count
- **AND** a diagram that fits the preview column occupies exactly its intrinsic width and height

#### Scenario: Wide diagram scales down without distortion
- **WHEN** a diagram's intrinsic width exceeds the available preview width
- **THEN** the diagram scales down to the available width with its aspect ratio preserved and remains fully visible
- **AND** the diagram is never stretched or cropped

#### Scenario: Unknown diagram-like language remains code
- **WHEN** a fenced block uses an identifier for which no diagram backend alias is registered
- **THEN** it follows the existing ordinary code-block highlighting/fallback behavior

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

### Requirement: Diagram failures preserve authored source
The diagram layer SHALL return typed, non-localized errors for unsupported backends, excessive input, invalid source, unsafe output, and backend failures. Preview SHALL map those categories through Markion localization and display an actionable error together with the authored diagram source. While a result is pending, preview SHALL display a localized loading placeholder. Failure or pending presentation SHALL preserve the block's source range and SHALL NOT modify the document.

#### Scenario: Invalid Mermaid source shows fallback
- **WHEN** the Mermaid backend rejects a fenced block as invalid
- **THEN** preview displays a localized render error and the exact authored diagram source instead of a blank or stale diagram

#### Scenario: Oversized diagram is rejected before backend execution
- **WHEN** a diagram source exceeds the configured registry source-size limit
- **THEN** the registry returns an input-too-large error without invoking the backend

#### Scenario: Pending diagram shows loading state
- **WHEN** a diagram render has been scheduled but has not completed
- **THEN** preview displays a localized loading state without blocking the GPUI frame

### Requirement: Diagram SVG output is passive and bounded
The diagram registry SHALL sanitize every backend SVG result before returning it to any consumer. It SHALL reject malformed output, active content, external resources, unsupported media types, and output exceeding the configured byte limit. Preview and HTML export SHALL consume the same sanitized bytes so a backend cannot bypass the safety boundary through a different presentation path.

#### Scenario: Active SVG content is removed or rejected
- **WHEN** a backend result contains scripts, event-handler attributes, interactive hyperlinks, or external resource references
- **THEN** the registry removes the unsafe content or rejects the result before preview or export can consume it

#### Scenario: Excessive output is rejected
- **WHEN** sanitized backend output exceeds the configured output-size limit
- **THEN** the registry returns a typed unsafe-output or output-too-large error and does not expose the bytes to consumers

### Requirement: Diagram blocks remain source-backed in Visual Edit
Visual Edit SHALL present a recognized diagram fence as a rendered static diagram image on top of an editable source payload editor — the rendered form of a diagram block IS the diagram image with its source one keystroke away, so this is rendered WYSIWYG rather than a source island. The payload editor SHALL be the only editing path: edits SHALL mutate the canonical Markdown source through the normal document mutation paths used by every other visual editor. Diagram preview state, pointer interaction, theme changes, and backend completion SHALL NOT rewrite the fenced Markdown source, SHALL NOT increment the document version, SHALL NOT touch the dirty flag or undo history, and SHALL NOT add a second rendered-tree editing path. While a diagram result is pending, Visual Edit SHALL display the same localized loading placeholder used in Split Preview; on error it SHALL display the same localized error message together with the authored source. Visual Edit SHALL reuse the same `markion-diagram` backend, registry, sanitizer, rasterizer, and bounded cache as Split Preview and Read mode, so a diagram presented in one mode is the same diagram presented in any other.

#### Scenario: Mermaid fence renders as a diagram with an editable source payload in Visual Edit
- **WHEN** Visual Edit contains a valid fenced block beginning with ` ```mermaid `
- **THEN** the block is presented as a rendered static diagram image above an editable source payload editor
- **AND** the payload editor shows the authored diagram source and edits to it mutate the canonical Markdown source through the normal document mutation paths

#### Scenario: Any registered diagram backend is presented the same way in Visual Edit
- **WHEN** Visual Edit contains a fenced block whose first info-string token resolves to any registered diagram backend alias
- **THEN** Visual Edit presents the rendered diagram using the same backend, sanitizer, rasterizer, and cache as Split Preview / Read mode
- **AND** no mode-specific backend, renderer, or sanitizer is introduced

#### Scenario: Pending diagram shows a localized loading placeholder in Visual Edit
- **WHEN** a diagram render has been scheduled in Visual Edit but has not completed
- **THEN** the presentation slot displays the localized loading placeholder used by Split Preview without blocking the GPUI frame
- **AND** the editable source payload remains available below the placeholder

#### Scenario: Failed diagram shows a localized error and the authored source in Visual Edit
- **WHEN** the diagram backend rejects the authored source in Visual Edit
- **THEN** the presentation slot displays the localized error message used by Split Preview for that error category
- **AND** the editable source payload below shows the exact authored diagram source so the user can correct it

#### Scenario: Wide diagram scales down without distortion in Visual Edit
- **WHEN** a rendered diagram's intrinsic width exceeds the available Visual Edit column width
- **THEN** the diagram scales down to the available width with its aspect ratio preserved and remains fully visible
- **AND** the fitted diagram can be enlarged using the same interaction as Split Preview and Read mode

#### Scenario: Visual Edit diagram render reuses the shared cache
- **WHEN** the same backend, source, and theme has already been rendered for Split Preview, Read mode, or another Visual Edit tab
- **THEN** Visual Edit reuses the cached result and does not schedule a second backend render or rasterization

#### Scenario: Diagram completion does not create an edit
- **WHEN** a pending diagram finishes rendering while Visual Edit is active
- **THEN** the document text, dirty flag, undo history, and document version remain unchanged

#### Scenario: Theme switch does not mutate the document in Visual Edit
- **WHEN** the active Markion theme changes between light and dark while a Visual Edit diagram is displayed
- **THEN** the diagram is re-rendered for the new theme using an independent cache key
- **AND** the document text, dirty flag, undo history, and document version remain unchanged

### Requirement: Rendered modes agree on the parsed diagram body

Visual Edit, Split Preview, and Read mode SHALL share the rendering result of the same diagram fence for the same theme. Visual Edit SHALL use the Markdown-parsed fence body for both scheduling and displaying a diagram. The editable payload SHALL retain the exact authored source.

#### Scenario: A valid fence finishes rendering in Visual Edit

- **WHEN** a supported diagram fence with LF or CRLF line endings or Markdown container indentation finishes rendering
- **THEN** Visual Edit shows the resulting diagram instead of the loading placeholder
- **AND** switching between rendered modes reuses the same completed result for that fence and theme

### Requirement: Fitted diagrams can be enlarged from the document

Rendered modes SHALL fit each diagram to the document column and show the entire image at its intrinsic aspect ratio. Hovering a reduced diagram SHALL reveal a magnifier with a localized label. Clicking the reduced image SHALL open the cached image at intrinsic size in a dismissible dialog with scrolling on both axes as needed.

#### Scenario: Wide diagram is fully visible in the document
- **WHEN** a ready diagram is wider than the document column
- **THEN** the inline diagram retains its proportions and shows the whole drawing within that column
- **AND** resizing the column recomputes the fit without rerendering the diagram

#### Scenario: Reduced diagram opens in the enlargement dialog
- **WHEN** the pointer hovers a reduced diagram
- **THEN** the magnifier appears
- **AND** clicking the image opens it at intrinsic size with scrolling as needed
- **AND** dismissal through Escape, the close button, or the backdrop returns focus to the document surface
- **AND** opening and dismissal preserve document text, version, selection, and undo history

#### Scenario: A diagram fits at intrinsic size
- **WHEN** the ready diagram fits in the column at its intrinsic width
- **THEN** it stays at that size and has no enlargement control

### Requirement: Highlight visible Mermaid diagram source

A `mermaid` fence SHALL continue to render as a diagram. Whenever the diagram's source is displayed in its Visual Edit payload editor or a rendered-mode fallback, it SHALL receive the same theme-based Mermaid syntax highlighting as standalone files. Highlighting SHALL preserve authored text, caret mapping, and the existing diagram visibility and caching behavior.

#### Scenario: Inspect a valid diagram

- **WHEN** the author expands the source of a rendered Mermaid diagram in Visual Edit
- **THEN** the editable source shows Mermaid syntax colors with the diagram still visible
- **AND** opening and closing the editor leaves the document and undo history unchanged

#### Scenario: Inspect pending or invalid source

- **WHEN** a pending or failed Mermaid diagram shows its source
- **THEN** the displayed source receives syntax highlighting even when it cannot be rendered as a diagram
- **AND** the loading or error message remains visible
