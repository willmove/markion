## Decision

Treat Enter as an explicit edit only when existing table-field traversal resolves back to the final cell and there is no following visual row. Reuse the checked whole-block paragraph insertion so its separator, caret, document version and undo handling match the existing Insert Below command. Do not add bytes when opening a file or on arrow navigation. A table with a following row/block still uses existing navigation and an active input composition must not start this structural edit.

## Risks

An unseparated line of prose can parse as a GFM table row. Use a complete blank separator, preserve LF/CRLF, and verify the authored table bytes and resulting block structure. Retain the dedicated Tab and Shift+Enter behaviors.

## Writing into a gap

The visual gap can start before the last table row's line ending. Typing there appends bytes after its last pipe. Typing one line later can create another GFM row. Use the versioned visual blocks to identify the gap immediately following a table. Reuse a safe blank line where available and supply missing separation as part of the checked input mutation. Preserve actual cell edits, keep IME marking confined to the payload and remove any tentative padding on cancellation. Arrow movement, pointer placement and Enter with a following row must not create history or rebuild the document.

When separation moves pasted Markdown, use the inserted payload range returned by the edit for image policies. The old selection no longer identifies the full pasted fragment. Keep a managed image rewrite separately undoable.
