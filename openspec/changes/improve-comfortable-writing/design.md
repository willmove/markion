## Context

Existing appearance controls save immediately. The document metrics pipeline already scales all rendered surfaces. A mode switch or a saved sidebar toggle would disturb active editing and the next launch.

## Goals / Non-Goals

Keep existing immediate controls and the four view modes. Offer a separate try-before-applying path without speculative writes. Preserve panel choices across window sizes.

## Decisions

- Store the draft independently of preferences. Render a bounded bilingual sample from the same typography metrics, then commit through one preferences save and invalidate layout only. An optional measure in body ems follows the font size. Use 44 em at 16 px, the existing 100% leading (about 27.4 px) and 12 px gap. Retain full-width Split and adaptive width semantics.
- Suppress auxiliary surfaces at render time. Retain the underlying panel state and snapshot the original focus and tab viewport. Restore selection only on the same unchanged document so new edits remain authoritative. Place Escape after inner interactions.
- Reuse the independent single-line text input and localized setting labels. Route results to existing tabs and controls. A small fixed catalog avoids scanning documents, paths or secret values. Keyboard navigation stays scoped to Preferences.

## Risks / Trade-offs

- Stale viewport after reflow → test long documents and prevent restoration over another tab or version.
- Modal keystroke leakage → isolate input and exercise composition, search and Escape.
- Narrow or translated controls → wrap or scroll controls and verify both palettes and multiple zoom values.

## Migration Plan

Missing width uses the original 860 px cap. Reset clears the opt-in. Exiting writing mode needs no config migration. Older builds can ignore the additional key.

## Follow-up from the native matrix

At 800 px and 150%, enter and leave immersion in Visual Edit before the first Split. The first preview starts partway down, while a fresh direct switch starts at the heading. Restoring an explicit zero offset to an unmounted empty GPUI list makes its first block insertion shift the anchor. Restore offsets only for surfaces in the captured effective view and keep uninitialized lists untouched.
