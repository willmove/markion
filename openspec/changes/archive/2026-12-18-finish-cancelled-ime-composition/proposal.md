# Finish cancelled IME composition

## Why

On macOS, pressing Escape after a Pinyin preedit clears the visible text but leaves an unchanged document marked Modified and Composing.

## What Changes

End the input session on an empty marked update. Reconcile unchanged text with the saved state and avoid adding a redundant Undo step. Retain prior redo history when cancellation restores the source.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` covers cancellation of marked input.

## Impact

The GPUI text handler and tab history share this change. Cached rendering stays versioned. No additional parsing is needed during composition.

Non-goals include changing candidate positions or normalizing user text.
