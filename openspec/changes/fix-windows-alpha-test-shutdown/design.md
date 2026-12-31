## Context

The Win32 event loop returns on WM_QUIT. GPUI then clears the window map during shutdown. Dropping a WindowsWindow hides the HWND and schedules DestroyWindow on its foreground executor. Late activation messages during COM shutdown can reach AccessKit after its thread-local state has been destroyed.

## Goals / Non-Goals

The alpha test must run its normal sampling sequence and release its own HWND with the foreground loop still available. Leave ordinary app shutdown and the rendering and caching paths unchanged.

## Decisions

Check the native handle in the regression, since disposal of the Rust window alone does not prove native teardown. Use explicit quit mode in the isolated test so removing the last window cannot race ahead of asynchronous cleanup. Yield to GPUI while the HWND is live, bound the wait and report a failure if it outlives the deadline. Keep the sampling errors and the original assertions observable.

## Risks / Trade-offs

Window handles can be recycled. Only query liveness in the owning test, never act on a saved raw handle. Timeout or a failed render must end the run with a diagnostic. Accessibility client activity varies across runs, so record both the lifecycle invariant and process outcomes.
