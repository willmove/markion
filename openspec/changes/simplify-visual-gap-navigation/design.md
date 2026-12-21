## Context

A final GFM cell with no closing pipe can end at the start of a whitespace block. Field edits include that offset while the original caret lookup assigned it to whitespace. Also, paragraph blocks usually consume their line ending while tables leave it in the following range.

## Goals / Non-Goals

Make every visible caret predict where typing goes. Preserve source editing, mapped selections, IME and the #158 continuation commands. Keep the Markdown parser and document format unchanged.

## Decisions

1. Give an exact cell endpoint to its table. Resolve explicit whitespace hits past a preceding line ending, keeping CRLF together. Share these targets between paint, pointer handling and navigation.
2. Compute ordinary arrow stops from actual extra blank lines between blocks. Skip the separating line even if it still has a pointer hit area. Keep explicit insertion, leading and trailing rows available.
3. Expose a transient writing position when Down leaves a terminal table without a following row. Only a committed edit may add separators. Use the current document version to invalidate transient state.

Reusing the same offset indiscriminately would let a click outside the table edit a cell. Dropping all whitespace blocks would lose editable empty lines. Keep the per-version block cache and resolve navigation from its existing spans.

## Risks / Trade-offs

Check missing cells, preferred horizontal position, Shift selection, mixed block types, offscreen blocks, LF/CRLF and input cancellation. Older tests expect a keyboard stop on paragraph spacing. Update those expectations while retaining pointer and extra-line coverage.
