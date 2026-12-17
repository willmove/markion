## Context

At 1180 × 790 the fresh window has an empty expanse to the right of the tab, a small body measure and transient absolute paths. The picker is already composition-aware and virtualized. The long-document path shares versioned visual blocks, but synchronization, projection and paint can still traverse untouched data.

## Goals / Non-Goals

**Goals** — offer a clear starting point, readable writing column, recognizable current item, quick navigation and measurable reduction in time to a changed frame.

**Non-Goals** — no new editor mode, theme system, migration of explicit choices, cross-platform latency guarantee, release or update distribution.

## Decisions

- Keep the typography scale anchored at the legacy 14 px reference. Resolve missing rendered sizes to 16 px through normal preferences. Reuse the same measured geometry for caret, layout, hit testing and drawing. Limit unconstrained reading to 800 logical pixels with the existing adaptive and explicit width overrides.
- Dedicate space in the existing chrome for a localized navigation control. Reuse the existing input and command dispatch for all entry points. Prefer icons and theme tokens to new strings or artwork. Keep helper actions separate from the editable first row and hide them on input.
- Trace native typing from event injection through document mutation, versioned projection, virtual list, paint and a separate captured-window observation. Target measured redundant work. Preserve exact source offsets, projection identity, viewport, selection, IME and undo. Share existing immutable state and use conservative invalidation whenever reuse is uncertain.
- Keep the local preview separate from installed data through a dedicated bundle identity and launch environment. Use temporary synthetic profiles for measurements. Keep screenshots and compact redacted timing records reproducible.

## Risks / Trade-offs

- Larger type can wrap more frequently. Keep the existing explicit settings, check narrow and zoomed layouts and document the reset path.
- Presentation at 60 Hz is quantized and subject to foreground load. Record the distribution, positions and exclusions. Never infer compositor latency from a render callback alone.
- Reuse can hide stale state. Test mutations against full rebuilds and include native byte-verified operations. Keep diagnostic instrumentation out of production.

## Migration Plan

Use the same settings keys. Reverting code restores the old defaults for missing keys. The local preview can be closed and removed independently. Leave the original checkout, installed application, tags and main branch untouched.
