## Context

The document stores selections as UTF-8 byte ranges. The GPUI text services interface accepts UTF-16 ranges and validates their document instance and version against the last state reported to the platform.

## Goals

Apply synchronous editor commands at their current source positions and preserve the provenance of asynchronous input when both use the same mutation pipeline.

## Decisions

Editor actions pass current source byte ranges or use the current selection. The GPUI callback passes its platform range with its origin so the input path can validate the reported target before converting offsets. Both routes apply the existing visual field edits, typing rules, undo capture, and checked source replacement. An accepted change advances the document version through the existing path and derived Markdown data follows that version.

Platform callbacks advance the platform's recorded input version when accepted. Editor commands keep the version that the platform actually observed. A command with a composition from the current version retains the existing composition behavior. If the composition's target has expired, a fresh command discards its old marked range and uses the current source selection or range.

## Risks / Trade-offs

Forward and backward deletion need to preserve Unicode grapheme and CRLF boundaries, along with visual field and paired-marker behavior. Exercise those same command entry points with a stale platform query and verify exact text, caret, undo, and subsequent rejection of the delayed platform callback.
