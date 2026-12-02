## MODIFIED Requirements

### Requirement: Fitted diagrams can be enlarged from the document

Rendered modes SHALL fit each diagram to the document column and show the entire image at its intrinsic aspect ratio. Hovering a reduced diagram SHALL reveal a magnifier with a localized label. Clicking the reduced image SHALL open the cached image at intrinsic size in a dismissible dialog with scrolling on both axes as needed. The dialog SHALL let the user grab its diagram viewport with the left mouse button and pan on each axis where the diagram overflows, including both axes in the same gesture. Panning SHALL keep the diagram within its scroll limits and preserve document text, version, selection, and undo history.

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

#### Scenario: Dragging reveals clipped parts of the enlarged diagram
- **WHEN** the diagram extends beyond the dialog viewport and the pointer hovers over the viewport
- **THEN** the pointer shows a hand cursor
- **AND** holding the left mouse button and moving the pointer shows a distinct panning cursor and moves the diagram in the direction of the drag on the overflowing axes
- **AND** the user can reach the far edges without dragging the diagram past its scroll limits

#### Scenario: Releasing outside the viewport ends the drag
- **WHEN** a left-button drag starts in the viewport and the user releases the button outside it
- **THEN** subsequent pointer movement leaves the diagram in place until the user begins another drag
- **AND** the dialog remains open for further panning, scrolling, or dismissal
