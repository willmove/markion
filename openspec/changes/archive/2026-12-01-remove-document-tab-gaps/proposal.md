## Why

Adjacent document tabs look separated by a blank strip when one is selected and its neighbor is hovered. Joining their edges makes the strip easier to read as one row.

## What Changes

- Place adjacent tabs edge to edge in both interface layouts.
- Let the selected tab's lower curves extend beside the tab body so its sides align with the neighboring tabs.

Non-goals cover control placement, label sizing, and tab navigation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `document-tab-bar` defines edge-to-edge tab placement in both interface layouts.

## Impact

The shared GPUI tab renderer, divider, and layout regression tests are affected.
