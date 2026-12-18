# Design

## Context

An empty marked replacement can remove the entire tentative input. A real replacement can also delete selected content.

## Goals / Non-Goals

Retire only the transient state owned by this composition. Preserve genuine changes.

## Decisions

Check the current source against the existing preedit snapshot once when marking ends. Use the normal in-memory dirty comparison and preserve monotonically increasing versions. Keep displaced history entries until the composition ends. Avoid cloning document text or refreshing Markdown caches for this check.

## Risks / Trade-offs

A comparison on cancellation is linear in the restored text. Comparing the exact bytes prevents an unrelated deletion from becoming clean.
