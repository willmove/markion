## Context

The real `rustfmt` and path-with-spaces assertions depend on child processes starting under parallel workspace test load. The application uses a five-second response budget for interactive formatting.

## Goals / Non-Goals

Give test subprocesses a generous but finite response budget. Application formatter settings and timeout behavior are outside the scope of the change.

## Decisions

Share test options with a 30-second deadline for the real formatter and for fixtures that should exit promptly. Keep the deliberately hanging fixture on its explicit 120 ms deadline and assert `TimedOut` as before.

## Risks / Trade-offs

A true integration hang can take up to 30 seconds to fail. Successful test subprocesses return when they exit, and the cancellation and timeout tests retain their short deadlines.
