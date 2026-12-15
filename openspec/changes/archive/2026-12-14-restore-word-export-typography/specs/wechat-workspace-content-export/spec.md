## ADDED Requirements

### Requirement: Save as Word keeps quote alignment and table padding

The publishing workspace SHALL left-align normally justified blockquote text and prose containing manual line breaks when saving Word documents. Header and data cells SHALL retain positive horizontal padding from the selected theme. These rules SHALL hold whether or not an editable formula appears elsewhere in the article. Ordinary uninterrupted paragraphs SHALL retain their theme alignment and display equations SHALL remain centered.

#### Scenario: A report starts with multiple lines of quoted metadata
- **WHEN** a themed report contains a quote with manual breaks followed by ordinary prose and a supported equation
- **THEN** Word displays the quoted lines left aligned without stretching short lines and preserves their bold labels and breaks
- **AND** the prose keeps its theme alignment and the equation is editable

#### Scenario: Tables keep their insets across Word export paths
- **WHEN** the user saves a themed article containing a table, then adds an editable formula and saves again
- **THEN** both documents leave space between the text and the left and right borders of header and data cells
- **AND** the native Word table retains explicit column alignment and fits the text column including its insets
