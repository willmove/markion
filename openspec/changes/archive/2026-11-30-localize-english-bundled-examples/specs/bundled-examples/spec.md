## ADDED Requirements

### Requirement: English interface selects the English example collection
Markion SHALL provide an English edition of the index and every bundled guide and template. The gallery SHALL show thumbnails and open drafts from the English edition when the active interface language is English and use the existing collection for other interface languages. If the language changes while the gallery is visible, the gallery SHALL refresh to the selected edition. Open drafts SHALL keep their content and their original edition's relative links and images.

#### Scenario: Browse and open an English example
- **WHEN** English is the active interface language and the user opens Help → Examples and Templates
- **THEN** the gallery shows English content previews for the index, guides, and templates
- **AND** activating a thumbnail opens the corresponding English Markdown draft

#### Scenario: Switch editions with an edited draft open
- **WHEN** the user switches between Simplified Chinese and English after editing a bundled draft
- **THEN** the gallery offers the newly selected edition
- **AND** the previously edited draft retains its text and relative resources
- **AND** opening the corresponding item from the newly selected edition opens or focuses a separate draft

#### Scenario: Follow English example resources offline
- **WHEN** a user opens the English index and follows its links to the English guides and templates
- **THEN** the linked drafts open in English inside Markion
- **AND** the image guide resolves its bundled image locally
