## Why

The no-space bold setting already handles punctuation before a closing `**`. A phrase like `采用**“实拍”**` still shows its markers because the opening pair follows text and precedes a quote.

## What Changes

- Allow an otherwise unmatched pair in this position to open strong emphasis when the preference is enabled.
- Keep adjacent spans separate and support punctuation at both ends of the same phrase.
- Preserve literal escapes, code, normal closing matches, and the disabled behavior.

Non-goals include rewriting document source, changing preference defaults, or extending single-asterisk and underscore syntax.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` gains a complementary strong opening rule for the existing preference.

## Impact

The vendored pulldown-cmark matcher feeds Read, Split Preview, Visual Edit, and document HTML. The same source ranges and per-version caches continue to drive full and incremental rendering.
