## Context

Visual Edit already keeps a painted source mapping for each visible block. The ordinary context menu captures a document version and selection for later activation. The link form shares the app's drafting, selection, and IME handlers with other overlays.

## Goals / Non-Goals

Use the rendered label under the pointer to identify the authored link, and keep long drafts editable within the floating form. Keep serialization and source mutation in their existing paths.

## Decisions

- Resolve the glyph under the right-click from the current painted text. A proven link or anchor range belongs to that glyph's source run. Store the range with the existing menu context and use its document and selection validation on activation.
- Remove the inline pencil and its mixed-layout dependency. Ordinary linked prose can use the same shaped text surface with the preference on or off.
- Use structured link fields for inline Markdown links and simple HTML anchors. Use the exact-token editor for proven spans that cannot be expressed in those fields.
- Shape each field as a single line in a clipped viewport. The caret and pointer mapping share the painted line and its horizontal offset. Keep the form on-screen using the same anchor constraints as the token editor.
- Dismiss the link draft in the outside pointer capture phase so the underlying document can handle the click. Opening and dismissing either editor use the existing cached derivation and preserve the document version.

## Risks / Trade-offs

At a link boundary, a caret can belong to several source positions. Use the glyph hit and its source range for the link action so a click in neighboring prose or blank space cannot select the preceding link.
