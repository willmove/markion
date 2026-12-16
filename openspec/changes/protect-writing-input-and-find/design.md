## Context

The macOS Edit menu uses generic application selectors. A native text field should have first refusal. Text layouts may include CR as the last character on a line. Tab changes refresh matches separately from the status message.

## Goals / Non-Goals

Prevent background writes without disabling ordinary paste, round-trip all line endings and use existing Find results.

## Decisions

Use GPUI native edit selectors so AppKit can deliver editing commands directly to the sheet. Clamp a pointer endpoint between CR and LF to the preceding content boundary in constant time, keeping offsets into the original bytes. Publish the active search summary from the existing refresh, including empty results. Avoid an extra scan.

## Risks / Trade-offs

A blanket key block would break native text fields. Recheck sheet and normal editor independently. Check LF and UTF-8 boundaries and the first tab on return.
