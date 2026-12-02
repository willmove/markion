## Why

Users need to adjust the size of menus, icons, buttons, and panels together for readability and available screen space. Document typography alone cannot resize these controls. See [#142](https://github.com/willmove/markion/issues/142).

## What Changes

- Add a persistent interface zoom control in General preferences with a 100% default.
- Scale and reflow Markion's window content, including controls and the editor surface, while keeping the configured document typography values independent.
- Keep native window geometry and system controls in operating-system coordinates.

Non-goals include changing system DPI and export dimensions.

## Capabilities

### New Capabilities

### Modified Capabilities

- `theme-preferences` adds the live interface zoom setting, persistence, and fallback behavior.

## Impact

Affects preferences and the vendored GPUI window's layout, painting, pointer, and IME coordinate conversion. Derived Markdown state remains cached per document version.
