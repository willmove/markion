## 1. Diagram presentation

- [x] 1.1 Schedule diagram requests from the rendered viewport and keep visible results stable within the bounded cache.

## 2. Regression verification

- [x] 2.1 Verify repeated frames and scrolling under cache pressure, including with the reported Markdown document. All three report diagrams stayed ready over five forced redraws per visit within the 32 MiB budget.
- [x] 2.2 Run the workspace tests and validate the OpenSpec change. The macOS run used a canonical temporary directory and passed 2,454 tests with five ignored after excluding the shortcut reset test, which also fails in the pre-change build.
