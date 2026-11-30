# Tables and HTML

Practice in your copy of this guide. A Markdown table works well for simple data, while an HTML table can demonstrate merged cells. [Back to the index](README.md)

## Markdown table alignment

| Work item | Owner | Status | Estimated hours |
| :--- | :---: | :---: | ---: |
| Gather requirements | Alex | Done | 2 |
| Organize examples | Casey | In progress | 4 |
| Review the guide | Morgan | Planned | 3 |

In the delimiter row, `:---`, `:---:`, and `---:` set left, center, and right alignment. Right alignment makes numbers easier to compare.

1. Mark “Organize examples” as done.
2. Select a cell in Visual Edit and try the actions for inserting, deleting, and aligning rows or columns.
3. Add an “Actual hours” column, enter a value, and undo the change.
4. Switch to Source and inspect the delimiter row.

## Inline content in cells

| Example | Purpose |
| :--- | :--- |
| **Important** | Emphasize a conclusion |
| `status` | Show a field or variable name |
| [Project plan](13-project-plan.md) | Link to another example |
| Engineering \| documentation | Escape a pipe with a backslash |
| First line<br>Second line | Add an HTML line break |

Replace the last cell with two short lines of your own.

## HTML table with merged cells

This table uses `rowspan` and `colspan`. Edit the HTML in Source and check how many columns each row occupies.

<table>
<tr><th rowspan="2">Phase</th><th colspan="2">Deliverables</th></tr>
<tr><th>Document</th><th>Verification</th></tr>
<tr><td>Preparation</td><td>Requirements summary</td><td>Scope confirmed</td></tr>
<tr><td rowspan="2">Delivery</td><td>How-to guide</td><td>Steps can be repeated</td></tr>
<tr><td>Example files</td><td>Files open offline</td></tr>
</table>

Rename “Preparation” to “Research” and add a separate phase. Keep the existing merged cells and compare the grid in preview.

## HTML text and images

<div>
<p><strong>Bold conclusion</strong>, <em>italic note</em>, <u>underlined text</u>, and <s>outdated text</s>.</p>
<p>Keyboard example: <kbd>Ctrl</kbd> + <kbd>S</kbd> (usually Command on macOS).<br>See Preferences → Shortcuts for the current binding.</p>
<ul><li>First check</li><li>Second check</li></ul>
<p align="center"><img src="../images/markion.png" alt="Bundled Markion logo" width="96" height="96"></p>
</div>

Edit the first paragraph, then try changing the image's `width` and `height` together to preserve its proportions. Markion renders supported HTML for document display.
