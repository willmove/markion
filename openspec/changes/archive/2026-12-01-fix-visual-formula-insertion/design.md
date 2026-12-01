## Decisions

- Give the ordinary Insert flyout a display formula action that uses the existing block insertion helpers for source units and blank paragraphs. Use a valid starter payload selected inside the new block so the source-backed editor opens with the normal caret and selection rules.
- Keep the draft text in the floating editor state. Use the wrapped text layout for painting, caret placement, and pointer selection. Bound the field to the popover width and cap its visible height with vertical scrolling.
- Route the insertion through the checked block transaction. One source edit creates the block, invalidates the version-keyed derivation once, and supplies the existing undo history entry. Floating layout and draft changes use presentation state until confirmation.
