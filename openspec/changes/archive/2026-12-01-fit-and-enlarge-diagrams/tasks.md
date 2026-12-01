## 1. Diagram presentation

- [x] 1.1 Share a width-constrained, aspect-ratio-preserving image frame across rendered modes.
- [x] 1.2 Add the hover magnifier and a bounded, dismissible enlargement dialog using the cached image.

## 2. Regression verification

- [x] 2.1 Exercise wide and small diagrams across rendered modes, dialog interaction, and document state. All 15 diagram and Mermaid app tests passed, including the GPUI resizing, scrolling, and dismissal regression.
- [x] 2.2 Run the workspace tests, validate the change, and archive it. The workspace run skipped the established macOS shortcut failure and reported three block-context assertions alongside an in-progress formula insertion change.
