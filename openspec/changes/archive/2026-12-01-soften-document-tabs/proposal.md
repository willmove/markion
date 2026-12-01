## Why

Full outlines around document tabs make the strip feel crowded. The selected tab should read as part of the document area below, with a softer outline and a clear visual distinction from neighboring tabs.

## What Changes

- Give the selected tab rounded upper corners and curved transitions into the strip divider, with no divider showing through the selected tab.
- Give inactive tabs a quiet resting state and rounded hover feedback. Present the close affordance with the same visual language.
- Apply the treatment to Compact and Standard layouts using the current theme and Compact backdrop preference.

Non-goals cover tab opening policy, shortcuts, and native window decoration.

## Capabilities

### New Capabilities

### Modified Capabilities

- `document-tab-bar` gains requirements for the shape and interaction states of document tabs.

## Impact

The shared GPUI document tab renderer and Compact row divider supply the presentation. The geometry follows the existing strip scroll handle. Markdown derivation, syntax highlighting, and per-tab editor state remain on their existing paths.
