## ADDED Requirements

### Requirement: Automatic writes wait for IME completion
While a document has an active nonempty IME marked range, a due autosave SHALL defer capture of the provisional text for the destination and recovery snapshot. After composition ends, normal dirty, delay, generation and conflict checks SHALL still apply.

#### Scenario: Pause then commit a candidate
- **WHEN** the user pauses beyond the save delay with a Pinyin candidate open and then commits
- **THEN** the destination retains its previous bytes during composition and an eligible automatic save writes only the committed result

#### Scenario: Cancel provisional input
- **WHEN** the user cancels composition after a due timer
- **THEN** no provisional string from the pause is saved
