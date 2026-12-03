## Context

An empty source has no parse regions, but the Visual Edit projection still needs a zero-length insertion row. The debug-only comparison with full derivation restores the row in development builds.

## Decisions

Route empty source through the existing full Visual Edit builder before iterating regions. It already returns the canonical `0..0` whitespace row, which paints the localized prompt and caret. The document still shares the resulting rows through its versioned cache.

## Risks / Trade-offs

The debug comparison masks the regression. Run the Visual Edit prompt check with debug assertions disabled in the Markion crate, including the transition back to empty text.
