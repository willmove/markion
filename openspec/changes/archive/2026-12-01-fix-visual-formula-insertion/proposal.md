## Why

In Visual Edit, the ordinary block context menu opens an inline formula editor from Insert → Formula. Long LaTeX drafts can also paint outside the floating editor.

## What Changes

- Insert a standalone display formula through the ordinary block context menu and select its starter payload for immediate editing.
- Wrap floating formula drafts to their field and allow scrolling when they exceed the available height.

## Capabilities

### Modified Capabilities

- `markdown-editing` gains a display formula action in the ordinary Insert flyout and bounded floating formula editing.

## Impact

The change affects Visual Edit menu dispatch, source-backed block insertion, and the floating token editor. It uses the existing checked mutation, undo, and version-keyed derivation paths.

## Non-goals

The scope is the ordinary block Insert flyout and the floating token editor. Slash completion, the table grip menu, and math parsing are outside scope.
