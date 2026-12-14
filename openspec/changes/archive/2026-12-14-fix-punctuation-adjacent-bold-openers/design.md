## Context

The first pass already retains `**` after a word and before punctuation as a possible closer. The inline matcher discards it as text when no opener matches. The option is available in the inline pass, where the existing exception for closing pairs lives.

## Goals / Non-Goals

Keep closing precedence and bounded delimiter searches. Leave first-pass tokenization, preference storage and rendering code unchanged.

## Decisions

- After attempting to close, retain a qualifying untouched pair as a strong-only opener on the existing stack. An unconditional opening flag would allow a single star to consume part of the pair. Keep matching searches for pairs independent of failed searches that cannot use these openers.
- Use the parser's existing punctuation classification and inline boundaries. Rewriting source with spaces would shift offsets and require a second mapping.
- Standard strong events flow to the existing per-version preview and Visual Edit caches and HTML renderer. No extra parsing or cache invalidation is required.

## Risks / Trade-offs

- Ambiguous pairs can already close standard formatting. Give that match priority and test separate adjacent phrases.
- A failed search can hide an available pair from a later closer. Exercise mixed delimiter lengths, incomplete input and nesting.
