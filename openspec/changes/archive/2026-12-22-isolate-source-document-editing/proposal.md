# Proposal

## Why

Data and Code tabs render source, but editing handlers still read the stored Markdown mode. A JSON colon can open emoji completion and Enter can corrupt the value. Ordinary navigation also derives Visual blocks.

## What Changes

- Route editing and geometry through the effective surface and reject Markdown-only completions, formatting and document overlays for source-only tabs.
- Test literal input, navigation, tab switches and cache isolation across stored modes.

Non-goals include changing explicit export, publishing or image management workflows.

## Capabilities

### Modified Capabilities
- `markdown-editing` — isolate source-only input and rendering from Markdown queries and commands.

## Impact

GPUI input, commands and rendering. Preserve Markdown mode restoration, per-version shared caches, highlighting, text handles and undo behavior.
