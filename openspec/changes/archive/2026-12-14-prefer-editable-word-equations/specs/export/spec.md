## MODIFIED Requirements

### Requirement: Built-in DOCX fallback renders math as OMML
The built-in DOCX writer SHALL convert supported inline and display math into editable OMML (`m:oMath` / `m:oMathPara`), including nested fractions, radicals, scripts, sums, integrals, limits, accents, styled symbols, matrices, cases and aligned equations. Conversion SHALL preserve the mathematical structure even when image embedding is disabled. Only when conversion cannot preserve the notation and embedding is enabled SHALL the writer embed a rendered formula with its LaTeX description if the native renderer accepts it. Otherwise the math zone SHALL contain the authored LaTeX source without a prefix. Each failure SHALL be local.

#### Scenario: Display math becomes a native equation
- **WHEN** a document contains a supported `$$`-fenced formula
- **THEN** `word/document.xml` contains an `m:oMathPara` representing the formula

#### Scenario: Structured math remains editable
- **WHEN** the document contains an inline matrix, a piecewise definition and a multiline derivation with nested fractions and limits
- **THEN** each expression uses editable equation structures without a raster copy, including under the text-only image policy

#### Scenario: Formulas beyond the editable subset
- **WHEN** an inline or display formula outside the editable subset can be rendered and embedding is enabled
- **THEN** the equation appears inline or centered as appropriate with its source available as alternative text

#### Scenario: Unconvertible math preserves its source
- **WHEN** neither conversion nor image embedding can provide the formula
- **THEN** the math zone text is the byte-identical authored LaTeX and the export succeeds
