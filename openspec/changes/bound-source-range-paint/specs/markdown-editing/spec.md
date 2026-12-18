## ADDED Requirements

### Requirement: Viewport-bounded source range painting

The source editor SHALL use the current wrapped line positions to limit selection and search highlight geometry to logical lines intersecting the viewport. A selection spanning the document SHALL NOT rescan preceding line heights for each selected line. Clipping SHALL preserve source ranges, search result ordering and the document's cached derived state.

#### Scenario: Full selection in a large source file

- **WHEN** the whole file is selected and the viewport intersects only a few logical lines
- **THEN** highlight geometry is built only for those lines, including any partially visible wrapped line
- **AND** the selection still covers the full file as the user scrolls

#### Scenario: Searching repeated text

- **WHEN** source matches occur both inside and outside a scrolled pane
- **THEN** each visible highlight retains its original match index and active style
- **AND** moving to an offscreen match reveals its highlight after the pane scrolls
