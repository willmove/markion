## Context

Visual Edit pointer handlers set the tab's existing selection flag before moving the caret on mouse-down, then extend the source selection on mouse-move and clear the flag on mouse-up. The caret and selection commands request typewriter centering on press and move. Centering uses the current rendered caret geometry and can scroll the list before the next pointer hit test.

## Goals / Non-Goals

Keep centering policy at the boundary between caret navigation and the existing typewriter geometry. Source-editor selection, list layout, and geometry calculations are outside the scope.

## Decisions

Reuse the Visual Edit text-selection gesture state at the shared caret-navigation step. A move or selection update during that gesture clears any pending typewriter recenter request and uses ordinary caret reveal. The mouse-up handler ends the gesture without scheduling a recenter. The editing path continues to request centering from the resulting caret and current document geometry.

The data flow is pointer hit test → source selection → ordinary caret reveal, or source edit → updated source selection and document version → typewriter request → measured caret → centered viewport. Pointer input only updates per-tab interaction state and reuses the existing Markdown caches.

## Risks / Trade-offs

A guard applied only during mouse-move would still allow the initial mouse-down to move the row before the selection is extended. The rendered regression checks the scroll offset at press, move, and release, then checks centering after input.
