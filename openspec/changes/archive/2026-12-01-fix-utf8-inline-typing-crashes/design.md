## Context

The shared text-input callback checks auto-pairing before it applies the document edit. In an isolated test of the previous rule with `传统**微凸点**`, the valid caret at byte 6 was reduced to byte 5 when the line prefix was sliced. Rust panicked because that index is inside `统`.

## Goals

Keep whitespace insertion and undo reliable on both editing surfaces and preserve the existing list-start conversion.

## Decisions

- Match the literal ASCII opener at the end of the proven UTF-8 prefix and the literal closer at the start of the suffix. A successful match proves both resulting byte offsets are safe before the rule inspects the line prefix.
- Keep the input flow from the mapped caret through the shared policy to one checked source mutation. The mutation continues to drive undo, the document version, and normal invalidation of cached derived Markdown.
- Exercise the shared rule directly, the application text-input callback, and the Windows interaction that reproduced the crash. Probe nearby delimiter and projection paths with Unicode text and source edits.

## Risks / Trade-offs

The bullet conversion must still work at an indented or quoted line start. Positive tests cover those cases alongside literal insertion next to authored asterisks.
