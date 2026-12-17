## 1. Bounded LaTeX list rendering

- [x] 1.1 Render list environments in `render_latex_list` from an explicit stack of open environments, closing each environment innermost-first.
- [x] 1.2 Keep sibling runs, mixed-kind children, task markers, and ordered start values emitted exactly as before.

## 2. Deterministic gates

- [x] 2.1 Add a test that pins the new output to the previous recursive result for mixed list shapes.
- [x] 2.2 Add a test that exports a list nested thousands of levels deep and asserts balanced environments.

## 3. Verification

- [x] 3.1 Run the root-package suite (`cargo test`) and the workspace suite (`cargo test --workspace`).
- [x] 3.2 Record the before/after outcome for the deeply nested list export.
