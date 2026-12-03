## Why

Issue #148 reports that moving a client-decorated Compact window requires targeting a 30-pixel gap. The trailing tab-strip background provides a much larger target whenever the tabs leave room.

## What Changes

- Allow the empty trailing tab-strip area to initiate a window move after the existing pointer threshold.
- Preserve double-click to open a blank tab, pinned controls, and the dedicated drag gap for overflowing tabs.

Non-goals include changing native title bars and introducing tab reordering.

## Capabilities

### New Capabilities

### Modified Capabilities

- `document-tab-bar` defines window dragging from the Compact tab strip's trailing space.

## Impact

The change connects Compact chrome, tab-strip hit testing, and the existing client-side move gesture.
