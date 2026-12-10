## Why

The archive for [Issue #156](https://github.com/willmove/markion/issues/156) added tab-opening scenarios to the Multi-document tab model. Four active changes replace that requirement in full, so repository validation rejects their outdated copies.

## What Changes

- Rebase the tab model deltas in recent workspace switching, compact interface, current-tab opening, and unsaved edit protection onto the archived tab-opening scenarios.
- Align the pending current-tab preference delta with the saved-choice and default rules already in effect.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

This changes active OpenSpec deltas and preserves each proposal's work. The stable specs, application behavior, and per-document caches are outside the scope of this correction.
