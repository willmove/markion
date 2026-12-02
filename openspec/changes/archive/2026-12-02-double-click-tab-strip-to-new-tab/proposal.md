## Why

The unused space after the last document tab provides a direct place to create a blank document. Double-clicking there gives users the same result as File → New Tab.

## What Changes

- A left-button double-click in the empty trailing area of the visible document tab strip opens and selects a new blank tab.
- Non-goals include changing tab-bar visibility or the existing tab and window controls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `document-tab-bar` gains a gesture for creating a blank tab from its empty trailing area.

## Impact

The shared GPUI document tab strip calls the existing New Tab action. The gesture uses the same document initialization and per-version Markdown caches as the menu command.
