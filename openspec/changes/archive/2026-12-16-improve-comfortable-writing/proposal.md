## Why

Long mixed Chinese and Latin paragraphs can be hard to follow on a wide screen. Writers need a reversible way to tune the page, put panels aside and locate settings distributed across seven tabs.

## What Changes

- Offer a long-form preset and a live sample with independent size, leading, paragraph gap and column measure controls. Keep legacy values until explicitly applied.
- Provide a temporary writing layout, with an explicit exit and layered Escape handling independent of paragraph focus and typewriter scrolling.
- Search localized preferences across tabs, navigate results by keyboard and surface focus, hover and disabled states.

Non-goals include a command palette, new shortcuts, Markdown transformations, a new text buffer and changes to saving, recovery or sync.

## Capabilities

### Modified Capabilities

- `document-typography` — reversible mixed-script preview and an optional reading measure.
- `chrome-platform` — optional width and temporary panel suppression with restoration.
- `theme-preferences` — localized cross-tab search and keyboard interaction.

## Impact

The root GPUI shell, configuration, translation catalog and regression tests change. Keep per-version Markdown and text handles, syntax memoization, tree projection and GPUI-free workspace libraries intact.
