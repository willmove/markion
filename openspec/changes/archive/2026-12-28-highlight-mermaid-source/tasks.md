# Tasks

## 1. Mermaid source fences

- [x] 1.1 Share the existing lexer across standalone files and visible Mermaid code, advertise the source aliases and verify tokens, case, whitespace and unlabelled text in highlighter tests.
- [x] 1.2 Document both forms in the bilingual guide and verify the examples remain ordinary code in preview, Visual Edit, copy and HTML export.

## 2. Diagram source editor

- [x] 2.1 Apply cached token colors to the visible diagram payload while preserving the editable projection. Test source expansion, text fidelity and normal diagram dispatch.

## 3. Integration

- [x] 3.1 Run Rust regression tests, formatting checks and strict OpenSpec validation. Review the scoped diff.

The root package passed 2,101 tests with three ignored. A separate check of the example verified both code blocks and rendered the copied inner fence as SVG. Workspace formatting and strict validation of this change passed. The repository-wide strict check reported the same 81 failing items as the unmodified checkout.

## Workflow follow-up

- Archive the completed change and verify the synced specs.
