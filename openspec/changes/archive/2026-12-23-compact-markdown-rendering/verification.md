# Windows verification

The original 70-line Chinese Linux directory handbook was opened in the installed Winc and the worktree build of Markion. The article's SHA-256 was unchanged before and after the session. Isolated Markion configuration directories kept the user's settings intact.

| Check | Result |
| --- | --- |
| Code height | With 14 px rendered text, 100% line spacing and 8 px paragraph spacing, Markion measured about 47 px for one line and 66 px for two. Winc measured about 48 px and 67 px. With the saved 115% spacing, Markion measured about 50 px and 72 px. |
| Visual Edit | References aligned to the first two commands on lines 10 and 11 and all eight configuration lines from 50 through 57. List continuation, bold and inline paths remained rendered. |
| Read | The heading highlight followed the viewport to the second method and the final warning. Clicking the third heading brought it to the top. Unlabelled configuration text stayed monochrome. |
| Split Preview | The short command name moved intact to the next line. A first pass revealed that actions could cover the final option. Rechecking a roughly 440 px pane with actions visible confirmed the complete command including its final option. |
| Appearance | The existing dark selection remained in effect on Paper. Selecting automatic colors switched the code to light on Paper and dark on GitHub Dark. The compact shortcut applied both spacing values. |
| Counts | The source contains 1,866 characters. The detail popup reported 744 prose units using Unicode word boundaries, excluding fenced code. Winc displayed 814. Its counting convention was not assumed. |

Root package tests passed with 2,085 successes, four ignored and no failures. Formatting and whitespace checks passed. The Windows development build used process-local profile overrides for unoptimized dependencies and no debug symbols. The executable tested had SHA-256 `2554639FE4578D2904A3B47EC821913A7600DA1F5C9F19494538AEB741D703A0`.
