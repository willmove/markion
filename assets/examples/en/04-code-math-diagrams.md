# Code, math, and diagrams

Use this guide for technical notes, coursework, or project documentation. Switch to Source to edit fences and delimiters directly. [Back to the index](README.md)

## Fenced code and language tags

The language tag after the opening fence selects syntax highlighting. Markion displays the code as text when you open the document.

```rust
fn completion(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    done as f64 / total as f64 * 100.0
}
```

```python
tasks = ["read the sources", "write a draft", "check the formatting"]
for number, task in enumerate(tasks, start=1):
    print(f"{number}. {task}")
```

```json
{
  "project": "Documentation refresh",
  "offline": true,
  "owners": ["Alex", "Casey"]
}
```

```text
Input: Three sets of meeting notes
Process: Collect decisions and action items
Output: One project summary
```

Add a `python` fence and change its language tag. Compare the highlighting, then try the code font and line number controls in Preferences.

## Inline and display math

Inline math fits a short equation such as $p = d / n$, where $d$ is the completed task count and $n$ is the total.

Use display math for a longer calculation.

$$
p = \frac{d}{n} \times 100\%
$$

$$
\bar{x} = \frac{1}{N}\sum_{i=1}^{N}x_i
$$

Substitute sample numbers for the variables and observe the rendered equation. Check the exported equation before sharing.

## Mermaid flowchart

Use a `mermaid` fence for a flowchart. Short node labels help keep the diagram readable.

```mermaid
flowchart TD
    A[Gather sources] --> B[Outline]
    B --> C[Write a draft]
    C --> D{Ready to share?}
    D -->|Yes| E[Export]
    D -->|No| C
```

Add a peer review node between “Write a draft” and the decision. Inspect the connections, then undo the change.

## Delivery checklist

- [ ] Fences identify the right languages and contain no credentials
- [ ] Equations define their variables and use consistent units
- [ ] Diagrams display in Read or Preview mode
- [ ] Exported code, equations, and diagrams are checked

Use the [troubleshooting record](18-troubleshooting.md) to combine code, logs, and evidence in a technical note.
