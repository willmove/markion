## Context

Startup loads preferences and session data before creating the native window. The bootstrap uses an explicit intent to select the launch layout and run a file open, folder open, or session restore. The initial editor surface is already a blank draft, and file reads and workspace scans already use background tasks.

## Goals / Non-Goals

Use the existing open and restore pipeline for a persisted startup choice. The existing session file continues to hold layout, history, and recent workspace data.

## Decisions

- Store the startup mode and its target together in an optional `[startup]` table. Decode it independently so older configs and malformed startup values preserve other settings.
- Resolve the effective startup action once in the bootstrap with explicit CLI requests taking precedence. Use this action both for the first-frame Files visibility and for startup open or restore. Preserve explicit Files visibility overrides.
- Use the native file or folder picker from General preferences. Store the path and mode together after a valid selection. Keep a configured path visible so users can replace it after it becomes unusable.
- Reuse the asynchronous document read and workspace scan. Check configured targets without waiting on filesystem I/O during window creation. Apply a configured folder only if the user has not already established a workspace. Document installation retains the normal dirty-draft guard and versioned derived-state caching.

## Risks / Trade-offs

- A selected path can become unavailable between launches. Keep the initial draft usable and report the failure without rewriting the preference.
- Restore can finish after the user starts editing. Keep the existing active-first ordering and draft protection.

## Migration Plan

Configs without a startup section continue to restore the previous session. The section is optional and existing session files need no migration.
