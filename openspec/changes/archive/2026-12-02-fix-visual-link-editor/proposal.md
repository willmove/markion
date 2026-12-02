## Why

With Keep inline syntax hidden enabled, long link values can paint outside the editor and the editor can stay open after a click elsewhere in the document. The link icon in the right-click menu opens a new-link form even when the user clicked an existing link.

## What Changes

- Move link editing in this mode to the existing right-click link icon. On a rendered link, it opens the clicked link's current values or its exact authored source when structured fields would lose information.
- Remove the pencil from the end of rendered link labels. Keep ordinary label clicks for caret placement and the platform secondary-modifier click for navigation.
- Fit the editor to the window, contain long field values, and dismiss the draft on an outside click.
- **Non-goals** include changing how links are authored or followed in Source, Split, and Read modes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` covers the context action, bounded link fields, and click-away dismissal.

## Impact

The Visual Edit context menu reuses the current painted source mapping and versioned menu target. Opening, editing a draft, and dismissing it preserve the canonical Markdown, undo history, and per-version derived caches.
