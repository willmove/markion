## Context

The file-launch path already reads text in the background. Startup session restore currently probes all paths and then reads the text files serially on the window thread. New windows build the full English syntax tour before either path runs.

## Goals / Non-Goals

Make a fresh sheet immediately writable, expose examples on demand, and prioritize the saved active document. Preserve workspace state, recovery, recent-file ordering and document-version caches. Status-bar and steady-state typing changes are outside this round.

## Decisions

- Use the normal empty document and a localized gallery action outside canonical text. Keep the comprehensive sample accessible through Help. Give the editor focus before GPUI paints its first window frame so characters arriving at that boundary reach its text input handler.
- Distinguish automatic launch layout from explicitly saved sidebar visibility. Older configuration files containing the previous visibility setting retain it. A file launch can hide Files without persisting a manual choice.
- Read the preferred saved tab first on the background executor. Publish it independently. Integrate later successful reads in snapshot order without activating them. Discard stale completions after a workspace change and preserve pending paths across intervening session saves.
- Use isolated profiles and the same build profile, machine and fixtures for both binaries. Measure process creation through an acknowledged edit in the target document. Report the first-frame character acknowledgement rate as a separate check. Report samples and measurement boundaries with the native results.

## Risks / Trade-offs

Missing and unreadable files must not block other tabs. A user can type, close a tab, or open a different folder while reads are pending. A background result must never replace those edits or reopen a deliberately closed document.
