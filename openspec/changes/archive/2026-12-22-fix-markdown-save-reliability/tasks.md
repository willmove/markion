## 1. Native destination selection

- [x] 1.1 Prefer a valid document folder, workspace or user directory. Test named, untitled and unavailable folders.
- [x] 1.2 Correct macOS panel presentation and field handling. Check Unicode input, folder navigation, Save, Cancel and Escape on a local build.

## 2. Repository admission

- [x] 2.1 Separate idle recovery protection from active mutations and test affected paths, unrelated saves, read epochs and release.
- [x] 2.2 Apply recovery protection after sync and on restart. Exercise a temporary repository and verify the index and recovery data remain intact.

## 3. Explicit save lifecycle

- [x] 3.1 Share destination completion across normal, close and exit saves. Test a busy repository with a new destination, a named save, timeout and conflict feedback.
- [x] 3.2 Reject stale requests and colliding delayed writes. Test tab changes, supersession, competing creation and recovery preservation.

## 4. Integration

- [x] 4.1 Run the workspace test suite and OpenSpec validation. Record native reproduction, retest and unverified scope.
