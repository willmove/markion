## MODIFIED Requirements

### Requirement: Installed offline example library
Every supported native distribution SHALL include `assets/examples` under its application resource root. Each supported interface language SHALL have an index, five getting-started and format guides, and twelve reusable writing templates. Templates SHALL include meaningful starter sections and explicit replaceable placeholders. Every edition SHALL be readable without network access and without creating or modifying any user documents at launch.

#### Scenario: First installation includes useful documents
- **WHEN** a user installs or extracts a supported Markion distribution
- **THEN** the complete example collection is available locally under `assets/examples`
- **AND** each edition's index describes its guides and templates and how to reuse them

## REMOVED Requirements

### Requirement: English interface selects the English example collection
**Reason**: Every supported interface language now has a matching edition.
**Migration**: The English and Simplified Chinese resource paths remain valid. Other languages select their own editions.

## ADDED Requirements

### Requirement: Interface language selects the matching example collection
The gallery SHALL show the document titles and content previews from the active interface language and open the corresponding localized drafts. If the language changes while the gallery is visible, the gallery SHALL refresh to the selected edition. Open drafts SHALL keep their content and their original edition's relative links and images.

#### Scenario: Browse and open a localized example
- **WHEN** the user opens Help → Examples and Templates in any supported interface language
- **THEN** the gallery shows matching language titles and previews for the index, guides, and templates
- **AND** activating a thumbnail opens the corresponding localized Markdown draft

#### Scenario: Switch editions with an edited draft open
- **WHEN** the user changes the interface language after editing a bundled draft
- **THEN** the gallery offers the newly selected edition
- **AND** the previously edited draft retains its text and relative resources
- **AND** the corresponding document in the newly selected edition opens or focuses a separate draft

#### Scenario: Follow localized example resources offline
- **WHEN** the user follows a relative link from a bundled index or guide
- **THEN** the linked draft opens in the source document's edition
- **AND** guides and templates can resolve bundled images locally
