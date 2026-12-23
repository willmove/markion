# Verification for issue #161

## Windows desktop

The local debug build opened a disposable Markdown document under an isolated profile. It contained a 54-row weather table with five columns, a heading, and a 25-row table with three columns.

| View | Observed behavior |
| --- | --- |
| Visual Edit | After scrolling to station S-011, clicking and typing in the pinned city label kept S-011 in place. Down revealed the first city's cell below the header. One Undo restored the label and clean state. |
| Read | The five labels stayed aligned through the middle and final rows. The header left with the grid, the intervening heading remained visible, and the second table pinned its own three labels. |
| Split Preview | Scrolling the right pane back from the second table to station S-039 restored the five labels. Dragging across the first label selected its text. The source pane stayed at its original position with scroll sync off. |

The native checks ran on Windows. macOS and Linux were not exercised.

## Automated coverage

Run `cargo test --locked --bin markion sticky_table` for geometry and GPUI window tests. They cover header-only and oversized cases, pinning and release, column alignment, scroll restoration, read-only selection, editing a pinned label, and keyboard movement into covered rows.

On Windows with Rust 1.100.1, all three focused tests passed. The default-profile `cargo test --workspace --locked --no-fail-fast` run finished with 2,713 passed, 6 ignored, and no failures. The ignored tests cover external export tools, native backdrop rendering, and live network services. Formatting and strict OpenSpec validation passed.
