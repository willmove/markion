## Why

Windows v0.7.6 candidate 378644a left part of a double-clicked word behind on replacement (WIN-076-04). Following the copied daily template's index link opened an unrelated README in a different program (WIN-076-05).

## What Changes

- Preserve Source and Visual Edit word and block selections across stationary or slightly moving pointer events until an intentional drag starts.
- Open relative Markdown links from saved documents against their parent directory, including links in copied examples. Respect open document identity, fragments, and unsaved edits.
- Add event and document navigation tests, and keep the Windows acceptance cases reproducible.

Non-goals include changing word boundaries, editing the bundled documents, handling arbitrary files as Markdown, and changing packaging or version numbers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` specifies how a multi-click becomes a drag and how saved documents follow relative Markdown links. The existing offline copy contract in `bundled-examples` already requires the correct destination.

## Impact

The root editor tracks transient pointer state and routes links through the existing tab loader. No new dependencies, persisted preferences or changes to per-version Markdown and text caches are needed.
