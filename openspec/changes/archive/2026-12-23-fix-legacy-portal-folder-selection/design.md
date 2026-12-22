## Context

An X11 rehearsal on Ubuntu 20.04 with xdg-desktop-portal 1.6 and its GTK backend reproduced a successful Open File and Save As followed by a file-only Open Folder dialog. The [FileChooser specification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html) introduces directory selection in interface version 3.

## Decisions

Use the same ashpd proxy to inspect capability and submit OpenFile. Only a confirmed legacy version for a directory request goes directly to the existing local chooser. ashpd can substitute version 1 on a failed property read, so confirm the version before treating a portal as legacy. Unknown capabilities retain the normal request and error handling.

Both optimized packages reproduced a separate issue under UKUI 3.26. The filename field contained `copy.md` but the save result was `copy.md.md`. The Linux rfd portal backend forwards filters and returns the first selected URI. On UKUI, display the target format and extensions in the title and omit the native extension filter. Keep Markion's format normalization and the exact selected filename for compatible extensions. Trimming repeated suffixes after the dialog could redirect a write to an existing file the user never chose. Other desktops retain the native filter.

## Risks / Trade-offs

A desktop without a local helper cannot select directories through a file-only portal. Preserve failure reporting. Do not retry cancellation or denial. Selection, session state and Markdown caches are unchanged.
