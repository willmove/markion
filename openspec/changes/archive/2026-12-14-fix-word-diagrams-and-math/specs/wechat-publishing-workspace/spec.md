## ADDED Requirements

### Requirement: Publishing preview renders diagrams and math locally
The browser SHALL render supported Mermaid and math fences, inline dollar formulas and double-dollar display formulas from the current editor text offline. Ordinary code SHALL stay literal. Failed renders SHALL retain readable source without affecting other blocks or overwriting a newer edit.

#### Scenario: Preview tracks edited Markdown
- **WHEN** the user changes a Mermaid diagram and a math fence in the workspace
- **THEN** the preview shows their latest rendered content without sending edits to the desktop or a remote service

#### Scenario: Independent failures
- **WHEN** invalid input and literal code occur alongside valid formulas
- **THEN** the invalid content and code remain readable and the valid formulas still render
