## Context

Markion renders its own menu strip and installs a native application menu model. The tab strip currently sits in the document column beside the sidebar. Menus already dispatch the same actions as keyboard shortcuts, and Preferences already applies and saves settings from the active window.

## Goals / Non-Goals

The shared row must retain tab scrolling, fixed actions, existing sidebar semantics, and client-side window controls. Window decoration policy and document rendering stay on their current paths.

## Decisions

- Add Paragraph beside Format in both menu models. Compact mode reuses the existing category panels and handlers. A persistent category panel opens a neighboring command panel on hover. Nested menus use the command column and a back row. Both columns shrink with the viewport and long menus scroll.
- Route inline style commands through the existing undoable Markdown formatting path. Clear formatting uses exact parser-backed style boundaries and keeps links, formulas, images, and block structure intact.
- Reuse the existing Outline action from an always-visible icon. Right docking retains independent Files visibility, and left docking restores the shared sidebar on its Outline tab.
- Store a default-on Compact interface flag in the existing preferences file. The flag changes where the existing tab strip is rendered, enables the shared-row controls, and drives the platform background appearance.
- Apply theme tint with alpha to the shared row, side panes, and status area. Use GPUI window background composition on non-Windows platforms. On Windows, request Desktop Acrylic through the documented DWM system backdrop attribute when the window has a DirectComposition surface. Return to solid theme surfaces if the backdrop request is unsupported. Expose a separate default-on preference in Compact mode so users can compare the effects immediately. Normal rows and inactive document tabs inherit the parent tint. Selection and hover use translucent theme overlays, with opaque text and active borders. Retain fully painted document surfaces, including their container padding.
- Keep layout and theme updates on the UI state path. Per-version Markdown derivation, layout caches, and editor handles continue to depend on document and typography state.

## Risks / Trade-offs

- OS composition differs by renderer and window manager. A high-opacity tint keeps chrome readable and the platform's own title bar remains available.
- Menu lists can exceed a small window's height. Compact panels reserve width and height against the available viewport and use vertical scrolling.
- A tab strip can overflow when pinned row controls consume space. Reuse horizontal scrolling and keep New Tab outside that region.

## Migration Plan

Fresh or older configurations that omit the layout preference load Compact mode. A saved layout choice persists, and resetting preferences restores Compact mode.
