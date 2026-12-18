//! Customizable menu-action shortcuts: override sanitizing, capture-based
//! reassignment with conflict detection, per-action reset, and live
//! rebinding. The registry itself lives in `mod.rs` (`menu_shortcuts`), the
//! binding code path in `bootstrap.rs` (`bind_app_keys`).

use super::*;

use markion::keystroke::{KeystrokeParts, format_keystroke_label};

/// Fixed bindings that are never customizable; a captured keystroke matching
/// any of these is rejected just like a conflict with a registry action, so
/// typing, navigation, and file-tree keys can never be hijacked.
const RESERVED_BINDINGS: &[&str] = &[
    "backspace",
    "delete",
    "left",
    "ctrl-left",
    "ctrl-right",
    "ctrl-shift-left",
    "ctrl-shift-right",
    "ctrl-backspace",
    "ctrl-delete",
    "secondary-shift-up",
    "secondary-shift-down",
    "secondary-shift-z",
    "shift-enter",
    "shift-f10",
    "pageup",
    "pagedown",
    "shift-pageup",
    "shift-pagedown",
    "shift-home",
    "shift-end",
    "right",
    "up",
    "down",
    "shift-left",
    "shift-right",
    "shift-up",
    "shift-down",
    "home",
    "end",
    "enter",
    "tab",
    "shift-tab",
    "escape",
    "f5",
    "secondary-alt-n",
    "secondary-alt-shift-n",
    "f2",
    "secondary-shift-delete",
    "ctrl-shift-alt-m",
];

const MAC_WORD_KEYS: &[&str] = &[
    "alt-left",
    "alt-right",
    "alt-shift-left",
    "alt-shift-right",
    "alt-backspace",
    "alt-delete",
];

fn reserved(parts: &KeystrokeParts, platform: ShortcutPlatform) -> Option<&'static str> {
    let extra = match platform {
        ShortcutPlatform::MacOS => MAC_WORD_KEYS,
        ShortcutPlatform::WindowsLinux => &[],
    };
    RESERVED_BINDINGS
        .iter()
        .chain(extra)
        .copied()
        .find(|key| KeystrokeParts::parse(key, platform).as_ref() == Some(parts))
}

impl MenuShortcut {
    // Only migrated assignments can displace these defaults. New captures
    // still check every effective binding before adding an override.
    pub(super) fn default_claimed(
        &self,
        overrides: &BTreeMap<String, String>,
        platform: ShortcutPlatform,
    ) -> bool {
        let Some(default) = self.binding else {
            return false;
        };
        if self.id == menu_shortcuts::PASTE_PLAIN.id {
            return overrides
                .get(menu_shortcuts::SOURCE_SPLIT_MODE.id)
                .is_some_and(|key| bindings_equivalent(key, default, platform));
        }
        self.id == menu_shortcuts::QUICK_OPEN.id
            && overrides.iter().any(|(id, key)| {
                id != self.id
                    && shortcut_by_id(id).is_some()
                    && bindings_equivalent(key, default, platform)
            })
    }
}

pub(super) fn shortcut_keystroke_is_valid(binding: &str) -> bool {
    use gpui::OperatingSystem;

    let os = match std::env::consts::OS {
        "macos" => OperatingSystem::Mac,
        "windows" => OperatingSystem::Windows,
        "linux" => OperatingSystem::Linux,
        _ => OperatingSystem::Unknown,
    };
    gpui::Keystroke::parse_with_os(binding, os).is_ok()
}

fn bindings_equivalent(left: &str, right: &str, platform: ShortcutPlatform) -> bool {
    match (
        KeystrokeParts::parse(left, platform),
        KeystrokeParts::parse(right, platform),
    ) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

/// Drop stored overrides that cannot take effect — unknown action ids or
/// keystroke strings that fail validation — logging each dropped entry.
pub(super) fn sanitized_shortcut_overrides(
    overrides: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let platform = ShortcutPlatform::current();
    let mut clean: BTreeMap<_, _> = overrides
        .iter()
        .filter(|(id, binding)| {
            let known = shortcut_by_id(id).is_some();
            let parseable = KeystrokeParts::parse(binding, platform)
                .is_some_and(|key| key.is_assignable() && reserved(&key, platform).is_none())
                && shortcut_keystroke_is_valid(binding);
            if !(known && parseable) {
                tracing::warn!(
                    action = %id,
                    binding = %binding,
                    "ignoring invalid shortcut override"
                );
            }
            known && parseable
        })
        .map(|(id, binding)| (id.clone(), binding.clone()))
        .collect();
    // A rejected override restores a default which can itself be occupied.
    // Allow deliberate swaps, but never install two actions for one key.
    loop {
        let conflict = clean
            .iter()
            .find(|(id, key)| {
                menu_shortcuts::ALL.iter().any(|other| {
                    if other.id == id.as_str() {
                        return false;
                    }
                    let Some(bound) = other.effective_binding(&clean) else {
                        return false;
                    };
                    bindings_equivalent(key, bound, platform)
                        && (!clean.contains_key(other.id)
                            || other.id < id.as_str()
                            || id.as_str() == menu_shortcuts::QUICK_OPEN.id)
                })
            })
            .map(|(id, _)| id.clone());
        let Some(id) = conflict else { break };
        tracing::warn!(action = %id, "ignoring conflicting shortcut override");
        clean.remove(&id);
    }
    clean
}

/// Serialize a captured key event into a GPUI binding string. Modifier-only
/// presses return `None` so the user can keep holding keys to compose a
/// combination.
fn binding_from_capture(event: &KeyDownEvent) -> Option<String> {
    let keystroke = &event.keystroke;
    // Ignore presses of the modifier keys themselves.
    if matches!(
        keystroke.key.as_str(),
        "control" | "shift" | "alt" | "meta" | "super" | "fn" | "capslock" | "numlock"
    ) {
        return None;
    }
    let modifiers = keystroke.modifiers;
    let mut binding = String::new();
    if modifiers.control {
        binding.push_str("ctrl-");
    }
    if modifiers.platform {
        binding.push_str(if cfg!(target_os = "macos") {
            "cmd-"
        } else {
            "win-"
        });
    }
    if modifiers.alt {
        binding.push_str("alt-");
    }
    if modifiers.shift {
        binding.push_str("shift-");
    }
    if modifiers.function {
        binding.push_str("fn-");
    }
    binding.push_str(&keystroke.key);
    Some(binding)
}

impl MarkionApp {
    /// Rebuild the whole keymap from the current overrides. Used after any
    /// shortcut change and when capture mode ends.
    pub(super) fn rebind_keys(&self, cx: &mut Context<Self>) {
        cx.clear_key_bindings();
        bind_app_keys(cx, &self.shortcut_overrides);
    }

    /// The effective label for a registry action (curated default or
    /// formatted override), used by menu rows and the shortcut reference.
    pub(super) fn shortcut_label(
        &self,
        shortcut: &MenuShortcut,
        platform: ShortcutPlatform,
    ) -> String {
        shortcut.effective_label(&self.shortcut_overrides, platform)
    }

    /// Localized catalog label of the row containing `action_id`, for
    /// conflict feedback.
    fn shortcut_action_name(&self, action_id: &str) -> Option<String> {
        let catalog = shortcut_catalog(self.language, self.heading_menu_max_level);
        catalog
            .sections
            .iter()
            .flat_map(|section| section.actions.iter())
            .find(|action| action.ids().contains(&action_id))
            .map(|action| action.label.to_string())
    }

    /// Rejection reason when `binding` may not be assigned to `action_id`.
    pub(super) fn shortcut_assignment_error(
        &self,
        action_id: &str,
        binding: &str,
    ) -> Option<ShortcutCaptureError> {
        let platform = ShortcutPlatform::current();
        let Some(parts) = KeystrokeParts::parse(binding, platform) else {
            return Some(ShortcutCaptureError::NotAssignable);
        };
        if !shortcut_keystroke_is_valid(binding) {
            return Some(ShortcutCaptureError::NotAssignable);
        }
        if let Some(key) = reserved(&parts, platform) {
            return Some(ShortcutCaptureError::Conflict(format_keystroke_label(
                key, platform,
            )));
        }
        if !parts.is_assignable() {
            return Some(ShortcutCaptureError::NotAssignable);
        }
        // Same binding as the action already has: not an error, no change.
        for shortcut in menu_shortcuts::ALL {
            if shortcut.id == action_id {
                continue;
            }
            let Some(other) = shortcut.effective_binding(&self.shortcut_overrides) else {
                continue;
            };
            if KeystrokeParts::parse(other, platform).is_some_and(|candidate| candidate == parts) {
                let name = self
                    .shortcut_action_name(shortcut.id)
                    .unwrap_or_else(|| shortcut.id.to_string());
                return Some(ShortcutCaptureError::Conflict(name));
            }
        }
        None
    }

    /// Enter capture mode for a shortcut row. The application keymap is
    /// cleared while capturing so the pressed combination cannot dispatch an
    /// action; every exit path calls `rebind_keys`.
    pub(super) fn begin_shortcut_capture(
        &mut self,
        action_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if shortcut_by_id(action_id).is_none() {
            return;
        }
        self.shortcut_capture = Some(ShortcutCapture {
            action_id: action_id.to_string(),
            error: None,
        });
        cx.clear_key_bindings();
        window.focus(&self.preferences_panel_focus, cx);
        cx.notify();
    }

    /// Leave capture mode without changing anything and restore the keymap.
    pub(super) fn cancel_shortcut_capture(&mut self, cx: &mut Context<Self>) {
        if self.shortcut_capture.take().is_some() {
            self.rebind_keys(cx);
            cx.notify();
        }
    }

    /// Handle a key press while a row is capturing.
    pub(super) fn handle_shortcut_capture_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(capture) = self.shortcut_capture.clone() else {
            return;
        };
        // Clearing GPUI bindings leaves native menu equivalents active on macOS.
        // Consume even a rejected binding before AppKit can run the command.
        cx.stop_propagation();
        window.prevent_default();
        if event.keystroke.key == "escape" {
            self.cancel_shortcut_capture(cx);
            return;
        }
        let Some(binding) = binding_from_capture(event) else {
            // Modifier-only press: keep waiting for the full combination.
            return;
        };
        let platform = ShortcutPlatform::current();
        if shortcut_by_id(&capture.action_id).is_some_and(|shortcut| {
            shortcut
                .effective_binding(&self.shortcut_overrides)
                .is_some_and(|current| bindings_equivalent(&binding, current, platform))
        }) {
            // Pressed the binding it already has: just close capture.
            self.cancel_shortcut_capture(cx);
            return;
        }
        match self.shortcut_assignment_error(&capture.action_id, &binding) {
            Some(error) => {
                if let Some(capture) = self.shortcut_capture.as_mut() {
                    capture.error = Some(error);
                }
                cx.notify();
            }
            None => {
                self.shortcut_capture = None;
                if shortcut_by_id(&capture.action_id).is_some_and(|shortcut| {
                    shortcut
                        .binding
                        .is_some_and(|default| bindings_equivalent(&binding, default, platform))
                }) {
                    // Same as the default: store nothing, drop any override.
                    self.shortcut_overrides.remove(&capture.action_id);
                } else {
                    self.shortcut_overrides
                        .insert(capture.action_id.clone(), binding.clone());
                }
                self.persist_preferences();
                self.rebind_keys(cx);
                self.status = self.trf(
                    Msg::StatusShortcutUpdated,
                    &[&format_keystroke_label(
                        &binding,
                        ShortcutPlatform::current(),
                    )],
                );
                window.focus(&self.preferences_panel_focus, cx);
                cx.notify();
            }
        }
    }

    /// Restore a single action to its default binding. Overrides occupying
    /// that default return to their own defaults so the reset cannot collide.
    pub(super) fn reset_shortcut(&mut self, action_id: &str, cx: &mut Context<Self>) {
        let capture_was_active = self.shortcut_capture.take().is_some();
        if !self.shortcut_overrides.contains_key(action_id) && !capture_was_active {
            return;
        }
        let platform = ShortcutPlatform::current();
        let default_binding = shortcut_by_id(action_id)
            .filter(|s| !s.default_claimed(&self.shortcut_overrides, platform))
            .and_then(|shortcut| shortcut.binding);
        let conflicts = default_binding.map(|default| {
            menu_shortcuts::ALL
                .iter()
                .filter(|shortcut| shortcut.id != action_id)
                .filter_map(|shortcut| {
                    shortcut
                        .effective_binding(&self.shortcut_overrides)
                        .filter(|binding| bindings_equivalent(binding, default, platform))
                        .map(|_| shortcut.id.to_string())
                })
                .collect::<Vec<_>>()
        });
        self.shortcut_overrides.remove(action_id);
        for action in conflicts.unwrap_or_default() {
            self.shortcut_overrides.remove(&action);
        }
        self.shortcut_overrides = sanitized_shortcut_overrides(&self.shortcut_overrides);
        self.persist_preferences();
        self.rebind_keys(cx);
        self.status = t(self.language, Msg::StatusShortcutReset).into();
        cx.notify();
    }

    /// Clear every shortcut override (preferences reset path).
    pub(super) fn clear_shortcut_overrides(&mut self, cx: &mut Context<Self>) {
        let capture_was_active = self.shortcut_capture.take().is_some();
        if self.shortcut_overrides.is_empty() && !capture_was_active {
            return;
        }
        self.shortcut_overrides.clear();
        self.rebind_keys(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_equivalence_resolves_secondary_per_platform() {
        assert!(bindings_equivalent(
            "secondary-b",
            "ctrl-b",
            ShortcutPlatform::WindowsLinux,
        ));
        assert!(bindings_equivalent(
            "secondary-b",
            "cmd-b",
            ShortcutPlatform::MacOS,
        ));
        assert!(!bindings_equivalent(
            "secondary-b",
            "ctrl-b",
            ShortcutPlatform::MacOS,
        ));
    }

    #[test]
    fn sanitize_drops_unknown_ids_and_bad_keystrokes() {
        let mut overrides = BTreeMap::new();
        overrides.insert("bold".to_string(), "ctrl-alt-b".to_string());
        overrides.insert("no-such-action".to_string(), "ctrl-1".to_string());
        overrides.insert("italic".to_string(), "bogus-mod-x".to_string());
        let clean = sanitized_shortcut_overrides(&overrides);
        assert_eq!(clean.len(), 1);
        assert_eq!(clean.get("bold").map(String::as_str), Some("ctrl-alt-b"));
    }

    #[test]
    fn legacy_source_owns_only_the_platform_plain_paste_default() {
        let source = menu_shortcuts::SOURCE_SPLIT_MODE;
        let paste = menu_shortcuts::PASTE_PLAIN;
        let platform = ShortcutPlatform::current();
        let mut old = BTreeMap::from([(source.id.into(), "secondary-alt-v".into())]);
        assert_eq!(sanitized_shortcut_overrides(&old), old);
        assert_eq!(paste.effective_binding(&old), None);
        assert!(paste.effective_label(&old, platform).is_empty());
        assert_eq!(
            source.effective_label(&old, platform),
            paste.label(platform)
        );
        old.insert(paste.id.into(), "secondary-alt-b".into());
        assert_eq!(sanitized_shortcut_overrides(&old), old);
        assert_eq!(paste.effective_binding(&old), Some("secondary-alt-b"));

        let linux = BTreeMap::from([(source.id.into(), "ctrl-alt-v".into())]);
        assert!(paste.default_claimed(&linux, ShortcutPlatform::WindowsLinux));
        assert!(!paste.default_claimed(&linux, ShortcutPlatform::MacOS));
        let unrelated = BTreeMap::from([("bold".into(), "secondary-alt-v".into())]);
        assert!(sanitized_shortcut_overrides(&unrelated).is_empty());
    }

    #[test]
    fn quick_open_yields_to_legacy_bindings_and_filters_fixed_aliases() {
        for platform in ShortcutPlatform::ALL {
            let key = if platform == ShortcutPlatform::MacOS {
                "cmd-p"
            } else {
                "ctrl-p"
            };
            let old = BTreeMap::from([("bold".into(), key.into())]);
            assert!(menu_shortcuts::QUICK_OPEN.default_claimed(&old, platform));
            assert!(
                menu_shortcuts::QUICK_OPEN
                    .effective_label(&old, platform)
                    .is_empty()
            );
            for key in [
                "secondary-shift-z",
                "shift-f10",
                "secondary-shift-up",
                "ctrl-right",
            ] {
                assert!(
                    reserved(&KeystrokeParts::parse(key, platform).unwrap(), platform).is_some()
                );
            }
            let word = KeystrokeParts::parse("alt-shift-right", platform).unwrap();
            assert_eq!(
                reserved(&word, platform).is_some(),
                platform == ShortcutPlatform::MacOS
            );
        }
        let old = BTreeMap::from([("bold".into(), "secondary-p".into())]);
        assert_eq!(sanitized_shortcut_overrides(&old), old);
        assert_eq!(menu_shortcuts::QUICK_OPEN.effective_binding(&old), None);
        for key in ["secondary-shift-p", "secondary-shift-z", "shift-f10", "p"] {
            let map = BTreeMap::from([("quick-open".into(), key.into())]);
            assert!(sanitized_shortcut_overrides(&map).is_empty(), "{key}");
        }
    }

    #[test]
    fn reserved_bindings_are_not_registry_defaults() {
        // Every reserved binding must stay out of the registry defaults, or a
        // default shortcut would be flagged as conflicting with itself.
        for shortcut in menu_shortcuts::ALL {
            let Some(binding) = shortcut.binding else {
                continue;
            };
            assert!(
                !RESERVED_BINDINGS.contains(&binding),
                "{} is both reserved and a registry default",
                shortcut.id
            );
        }
    }
}
