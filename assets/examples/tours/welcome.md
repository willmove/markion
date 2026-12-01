# Welcome to Markion

This starter document is a quick tour of Markdown in Markion. Write directly in Visual Edit, or choose Split Preview to see source and preview side by side.

## Examples and templates

Choose **Help → Examples and Templates** to browse the offline library in Markion. Select a thumbnail to open its Markdown in a new draft tab, then save it to a location you choose. The index describes the guides, templates, and related resources.

## Heading hierarchy

### Level three heading

#### Level four heading

##### Level five heading

###### Level six heading

## Inline formatting

Write with *italic*, **bold**, ***bold italic***, ~~strikethrough~~, `inline code`, ==highlighted text==, H~2~O, and x^2^. Visit the [Markion project page](https://github.com/willmove/markion), or use the reference link below.[^links]

![Markion logo](../images/markion.png "Markion")

## Quotes and lists

> Markdown keeps ideas easy to read in plain text and in preview.

---

- Unordered list item
  - Nested list item
    - A deeper detail
1. Ordered list item
   1. Nested ordered item
2. Another ordered item

- [x] Draft in Markdown
- [x] Review in preview
- [ ] Export when ready

## Table

| Syntax | Example | Purpose |
| :--- | :---: | ---: |
| `**bold**` | **bold** | Emphasis |
| `[text](url)` | [link](https://github.com/willmove/markion) | Navigation |
| `- [ ] task` | - [ ] | Checklist |

## HTML table

Raw HTML tables render as a grid, including cells that span columns or rows.

<table>
<tr>
<th>Mode</th>
<th colspan="2">What you see</th>
</tr>
<tr>
<td rowspan="2">Split</td>
<td>Source</td>
<td>Preview</td>
</tr>
<tr>
<td>Left pane</td>
<td>Right pane</td>
</tr>
</table>

## Other HTML

<div>
<p>HTML inline styles: <strong>strong</strong>, <em>emphasis</em>, <u>underline</u>, and <kbd>Ctrl</kbd>+<kbd>S</kbd>.</p>
<p>A hard line break:<br>continues on the next visual line.</p>
<ul>
<li>HTML list item</li>
<li>Another item</li>
</ul>
<p align="center"><img src="../images/markion.png" alt="Markion logo" width="128" height="128"></p>
</div>

## Code and math

Use `cargo run` to start Markion locally.

```rust
fn greeting(name: &str) -> String {
    format!("Welcome, {name}!")
}
```

Inline math: $E = mc^2$.

$$
\sum_{n=1}^{10} n = 55
$$

## Notes

Reference-style links work too: [Markion repository][markion-repo].

[^links]: Links can point to project pages, files, and useful references.

[markion-repo]: https://github.com/willmove/markion
