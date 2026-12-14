## 1. Strong delimiter matching

- [x] 1.1 Reproduce missing quoted bold with parser tests and verify off-mode, literal escapes, code and incomplete delimiter behavior.
- [x] 1.2 Match qualifying opening pairs under the existing preference while preserving closing precedence and bounded searches. Run the vendored parser tests.

## 2. Document rendering

- [x] 2.1 Verify preview spans, HTML, exact Visual Edit markers, and incremental/full equivalence for neighboring bold phrases with a document regression test.
- [x] 2.2 Check the supplied Markdown and the unescaped variant against the updated renderer and run workspace tests.
