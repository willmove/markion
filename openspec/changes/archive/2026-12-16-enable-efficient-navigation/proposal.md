## Why

Finding a menu action, a duplicate filename or a distant heading currently requires separate tools. Restoring a workspace reopens files but loses the paragraph the reader was using.

## What Changes

- Offer Quick Open from View and the shortcut registry. Search files, switch tabs, run menu actions with `>` and jump to headings with `#`.
- Respect existing bindings and prevent conflicts with reserved keys and effective overrides.
- Remember reading positions locally, support clearing or disabling them and pin workspaces independently of recency.
- Keep navigation keyboard accessible, localized and independent of document composition, save and recovery.

Non-goals include full-text indexing, cloud storage, export and general performance changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `keyboard-shortcuts` — Quick Open binding, override precedence and conflict checks.
- `chrome-platform` — transient localized navigation and command selection.
- `workspace` — file and heading scope, reading positions and workspace pins.

## Impact

Desktop menus, shortcut capture, focus routing, tree projection invalidation and local session state. Reuse existing document actions, cached versioned outlines, text handles and GPUI input. No new dependencies, directory walk on typing, new sync policy or Markdown changes.
