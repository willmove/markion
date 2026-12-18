## Context

The URL and delimiter rules already produce optional edit actions. The document can identify dedicated fields using its versioned visual blocks.

## Goals / Non-Goals

Keep literal fields literal in every view. Preserve the shared checked mutation path and existing input exclusions.

## Decisions

Resolve cheap action candidates first. Query the existing field classifier only when a transformation could actually fire. Apply the same restriction to both actions and leave normal input untouched.

## Risks / Trade-offs

Looking up field ownership on every Source keystroke could rebuild derived Markdown state. Lazy evaluation avoids this for plain input. Verify a separate whitespace key, normal prose, and representative restricted fields.
