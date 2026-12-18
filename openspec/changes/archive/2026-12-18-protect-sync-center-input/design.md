## Context

The center can open while GPUI still routes platform input to the editor. Pointer occlusion does not transfer input focus.

## Goals / Non-Goals

Protect the covered document without interfering with commit and setup fields. Keep Git operations independent of view state.

## Decisions

Extend the existing document editing guard shared by text, IME, undo and checked mutations. It runs after focused field handling. Explicit version restore dismisses the center once the target is validated. A shared close path clears transient input and returns focus.

## Risks / Trade-offs

A guard that outlives the overlay can prevent restoration. Exercise the existing restore suite and verify input after dismissal.
