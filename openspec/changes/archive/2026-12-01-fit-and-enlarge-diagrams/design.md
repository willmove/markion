## Context

Visual Edit puts a minimum intrinsic width on a child of the scroll wrapper. That width keeps an oversized raster outside the available document column. The application has root-hosted dialogs for other read-only views.

## Decisions

- Share one inline image frame across all rendered modes. Lay it out using the intrinsic aspect ratio and the actual column constraints, then fill that frame with the raster.
- Use the laid-out image width to activate the hover magnifier and click target. The control appears in the image corner opposite the Visual Edit source control.
- Open a root-hosted dialog with the cached render at its intrinsic dimensions and scroll on either axis as needed. Support the close button, Escape, and backdrop dismissal, and restore the previous focus. Protect the open image's cache entry during viewport updates.
- Layout, hover, enlargement, and dismissal stay outside canonical Markdown, undo history, and the versioned Markdown-derived state.
