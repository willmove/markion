## 1. Menus and preferences

- [x] 1.1 Split the native and in-window menus and verify the command groups, heading depth, localization, and shortcut labels with menu tests.
- [x] 1.2 Add the localized Compact interface preference and verify the default, round trip, and reset behavior.

## 2. Compact workspace

- [x] 2.1 Render the shared row, document tab strip, sidebar toggle, and Preferences shortcut. Verify their placement and click actions in the render harness.
- [x] 2.2 Add Compact category and nested-menu navigation with scroll bounds and dismissal. Verify the menu can reach existing commands and closes on outside click or Escape.
- [x] 2.3 Apply translucent theme tints and platform background composition. Verify the secondary and document surface styling and check the native Windows layout.

## 3. Integration

- [x] 3.1 Run formatting checks, the workspace test suite, and strict OpenSpec validation.

## 4. Format actions and workspace interaction

- [x] 4.1 Expose the localized inline commands in both menu surfaces and verify the canonical edits and undo behavior.
- [x] 4.2 Open Compact command panels on hover and verify navigation, viewport bounds, and click-away.
- [x] 4.3 Add an Outline toggle and verify both dock positions and independent Files visibility.
- [x] 4.4 Run formatting, workspace tests, and strict OpenSpec validation for these refinements.

## 5. Visible translucency

- [x] 5.1 Add the localized translucency control and verify preference defaults, persistence, and immediate fallback styling.
- [x] 5.2 Use the Windows system backdrop and verify rendering and native caption controls on a Windows window.
- [x] 5.3 Run workspace tests, formatting checks, and strict OpenSpec validation.

## 6. Consistent translucency and default layout

- [x] 6.1 Continue the backdrop through Files and Outline rows, tabs, and their highlights. Verify a subtler tint with a Windows window over contrasting colors.
- [x] 6.2 Default to Compact while preserving an explicit Standard choice. Verify fresh, saved, and reset preferences.
- [x] 6.3 Run workspace tests, formatting checks, and strict OpenSpec validation.

## 7. Exit command placement

- [x] 7.1 Move Exit and its separator below Help in the Compact menu, retaining the existing shortcut and quit flow. Keep Standard and native menus unchanged.
- [x] 7.2 Test Exit placement in both layouts and confirm that clicking the Compact command protects unsaved changes.
