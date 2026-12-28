## Context

Rendered prose uses Unicode break positions across spans. Code longer than 32 bytes can produce several independently selectable and editable children. Each child currently receives a complete padded, rounded background. Visual Edit already projects the first fence token into an editable field and shares that header with expanded diagram source.

## Goals / Non-Goals

Keep the current text geometry and mapping model, with spacing only at the true edges of a code span. Keep keyboard text input available independently of the list. No new persistent state or language detection is needed.

## Decisions

- Carry the fragment's first and last edges through the shared inline decoration path. Only the outer edges get padding and rounded corners. Disabling splitting would lose valid soft breaks, and a length threshold change would just move the problem.
- Add a separate arrow to the existing field. Use a bounded, themed overlay with plain text and alphabetized, safe fence identifiers from the existing highlighting registry plus Mermaid. Reuse the existing field for free text so users can still enter custom identifiers. Only build the choice list on demand.
- Capture the document, version and fence target on open. Revalidate the field on selection, then use a single checked edit of the language range with normal history and reparse. Layout and transient menu state have no effect on versioned caches. Dismiss using the existing Visual Edit menu lifecycle.

## Risks / Trade-offs

- A possible break may become a visible wrap. Square continuation edges preserve the visual connection across lines.
- A grammar display name may contain spaces. Offer valid single tokens and preserve manual entry.
- A menu might outlive its target. Reject changed versions and documents, and close the menu on dismissal or a mode change.
