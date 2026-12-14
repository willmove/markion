## Why

Switching between Markdown tabs in Visual Edit clears the viewport when Markion evicts the inactive tab's list. Returning to the start interrupts reading and can leave the retained caret off screen.

## What Changes

- Restore the visible block and its offset when an unchanged tab resumes in Visual Edit, even when the user scrolled away from the caret.
- Keep each tab's caret or selection and allow explicit navigation and typewriter centering to take precedence.
- Discard stale positions when content changes or a tab is replaced.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tab-memory-lifecycle` requires Visual Edit to recover the viewport after dormant list reconstruction.

## Impact

The change affects per-tab visual list state and GPUI regression tests. Dormant tabs still release derived Markdown and layout caches. Versioned text handles, highlighting and undo history keep their existing lifetimes.

Non-goals include session persistence, reopening closed tabs and changes to other editing modes.
