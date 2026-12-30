## 1. Word section layout

- [x] 1.1 Reproduce incorrect section ownership with a wide editable canvas. Test direct section ancestry, page direction, dimensions and editability.
- [x] 1.2 Place section properties on the containing body paragraph and keep both representations within the section margins.

## 2. Verification

- [x] 2.1 Export the supplied document, check actual Word pages with rotation on and off and confirm the drawing stays editable.
- [x] 2.2 Run regression tests, build an updated Windows portable package and validate the OpenSpec change.

## Word verification

Microsoft Word 16 reproduced a landscape contents page and a clipped diagram on portrait page 14. In the corrected 16-page export, only page 14 used landscape. Its 726.45 × 469.30 pt canvas fit the 745.90 × 499.30 pt printable area. All 18 labels appeared. The following paragraph resumed on portrait page 15. With rotation disabled, the entire drawing fit a 451.30 × 291.50 pt portrait canvas. The captioned variant also kept its drawing on a landscape page.

Editing the rightmost node, saving, reopening and refreshing the contents preserved the change, 13 nodes, 16 attached connectors and the page directions. Compared with the affected DOCX, the only change in the standard export was the placement of the section properties in the document part. The supplied document remains outside the repository.
