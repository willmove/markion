## Context

The Wuying logs show successful X11 EGL initialization followed by D-Bus ServiceUnknown for FileChooser and Request. The application receives an error from its shared Linux GPUI path prompt. Termior uses an asynchronous rfd chooser with a Zenity fallback. Markion already uses rfd for Save As.

## Goals / Non-Goals

Restore selection without desktop configuration changes or a mandatory GTK build dependency. Keep the working portal path, other platforms and the startup fix intact.

## Decisions

Keep the existing request and the single completion channel. At the Linux chooser boundary, recognize unavailable services separately from cancellation or access denial. Use the local chooser off the UI thread and return paths through the same channel. The existing actions apply the user's open preference, dirty-document protection and workspace scan. No derived state is rebuilt by the chooser.

Termior uses `rfd::AsyncFileDialog::pick_folder` and its portal backend can invoke Zenity. GPUI has already made the portal request. Calling rfd again here would resubmit it and return the same empty selection for cancellation and helper launch failure. Invoke Zenity directly with `smol::process`, pass arguments separately and keep the original graphical environment. No new library dependency is needed.

## Risks / Trade-offs

The local chooser is optional. A launch failure should be reported once. Treat returned paths as data, preserve spaces and non-ASCII names, and test that cancellation never opens a second dialog.
