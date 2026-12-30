use super::*;

impl MarkionApp {
    pub(super) fn set_interface_zoom(
        &mut self,
        zoom: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.interface_zoom = zoom;
        window.set_content_zoom(f32::from(zoom) / 100.);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_compact_translucency(&mut self, cx: &mut Context<Self>) {
        self.compact_translucency = !self.compact_translucency;
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_compact_interface(&mut self, cx: &mut Context<Self>) {
        self.compact_interface = !self.compact_interface;
        self.dismiss_application_menu();
        self.reveal_active_tab_in_strip();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn configured_system_theme_name(&self, slot: SystemAppearanceSlot) -> &str {
        match slot {
            SystemAppearanceSlot::Light => &self.system_light_theme,
            SystemAppearanceSlot::Dark => &self.system_dark_theme,
        }
    }

    pub(super) fn resolve_system_theme_definition(
        &self,
        slot: SystemAppearanceSlot,
    ) -> ThemeDefinition {
        Self::resolve_theme_definition_with_fallback(
            self.configured_system_theme_name(slot),
            &self.custom_themes,
            slot.default_theme_name(),
        )
    }

    pub(super) fn apply_system_theme(&mut self, appearance: WindowAppearance) {
        let slot = SystemAppearanceSlot::from_window_appearance(appearance);
        let configured = self.configured_system_theme_name(slot).to_owned();
        self.apply_effective_theme_with_fallback(&configured, slot.default_theme_name());
    }

    pub(super) fn observe_system_appearance(&mut self, window: &mut Window, cx: &Context<Self>) {
        self.appearance_subscription =
            Some(cx.observe_window_appearance(window, |app, window, cx| {
                #[cfg(target_os = "linux")]
                if app.compact_uses_window_backdrop() {
                    let blurred = window.backdrop_blur_supported();
                    if blurred != app.compact_backdrop_blurred {
                        app.compact_backdrop_blurred = blurred;
                        cx.notify();
                    }
                }
                app.on_system_appearance_changed(window.appearance(), cx);
            }));
    }

    pub(super) fn on_system_appearance_changed(
        &mut self,
        appearance: WindowAppearance,
        cx: &mut Context<Self>,
    ) {
        if !self.follow_system_appearance {
            return;
        }
        let slot = SystemAppearanceSlot::from_window_appearance(appearance);
        let resolved = self.resolve_system_theme_definition(slot);
        if !self
            .selected_theme_name
            .eq_ignore_ascii_case(&resolved.name)
        {
            self.apply_effective_theme_with_fallback(&resolved.name, slot.default_theme_name());
            cx.notify();
        }
    }

    pub(super) fn toggle_follow_system_appearance(
        &mut self,
        appearance: WindowAppearance,
        cx: &mut Context<Self>,
    ) {
        self.follow_system_appearance = !self.follow_system_appearance;
        if self.follow_system_appearance {
            self.system_theme_slot = SystemAppearanceSlot::from_window_appearance(appearance);
            self.apply_system_theme(appearance);
        } else {
            self.apply_manual_theme();
        }
        self.status = self.trf(Msg::StatusTheme, &[&self.theme_label()]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn select_system_theme_slot(
        &mut self,
        slot: SystemAppearanceSlot,
        cx: &mut Context<Self>,
    ) {
        if self.system_theme_slot != slot {
            self.system_theme_slot = slot;
            cx.notify();
        }
    }

    pub(super) fn set_system_theme(
        &mut self,
        slot: SystemAppearanceSlot,
        name: &str,
        appearance: WindowAppearance,
        cx: &mut Context<Self>,
    ) {
        let resolved = Self::resolve_theme_definition_with_fallback(
            name,
            &self.custom_themes,
            slot.default_theme_name(),
        );
        match slot {
            SystemAppearanceSlot::Light => self.system_light_theme = resolved.name.clone(),
            SystemAppearanceSlot::Dark => self.system_dark_theme = resolved.name.clone(),
        }
        let active_slot = SystemAppearanceSlot::from_window_appearance(appearance);
        let label = self.theme_display_label(&resolved.name);
        if self.follow_system_appearance && slot == active_slot {
            self.apply_effective_theme_with_fallback(&resolved.name, slot.default_theme_name());
            self.status = self.trf(Msg::StatusTheme, &[&label]);
        } else {
            let msg = match slot {
                SystemAppearanceSlot::Light => Msg::StatusSystemLightTheme,
                SystemAppearanceSlot::Dark => Msg::StatusSystemDarkTheme,
            };
            self.status = self.trf(msg, &[&label]);
        }
        self.persist_preferences();
        cx.notify();
    }

    fn apply_manual_theme(&mut self) {
        let name = Self::configured_theme_name(
            &self.manual_theme,
            self.manual_custom_theme.as_deref(),
            &self.custom_themes,
        )
        .to_owned();
        self.apply_effective_theme(&name);
    }

    pub(super) fn cycle_theme(&mut self, _: &CycleTheme, _: &mut Window, cx: &mut Context<Self>) {
        // Cycle through the full combined list (built-ins + user themes) so the
        // shortcut visits every theme the Preferences panel exposes.
        let themes = self.available_themes();
        if themes.is_empty() {
            return;
        }
        let current_index = themes
            .iter()
            .position(|theme| theme.name.eq_ignore_ascii_case(&self.selected_theme_name))
            .unwrap_or(0);
        let next = themes[(current_index + 1) % themes.len()].name.clone();
        self.apply_theme_by_name(&next, cx);
        self.active_menu = None;
    }

    pub(super) fn theme_label(&self) -> String {
        let name = self.active_theme_definition().name;
        self.theme_display_label(&name)
    }

    pub(super) fn theme_display_label(&self, name: &str) -> String {
        let is_custom = self
            .custom_themes
            .iter()
            .any(|theme| theme.name.eq_ignore_ascii_case(name))
            && !builtin_theme_definitions()
                .iter()
                .any(|theme| theme.name.eq_ignore_ascii_case(name));
        if is_custom {
            tf(self.language, Msg::CustomThemeLabel, &[name])
        } else {
            name.to_string()
        }
    }

    pub(super) fn show_preferences(
        &mut self,
        _: &ShowPreferences,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The Preferences panel is rendered in-app (see `preferences_panel_view`),
        // so opening it is just a flag flip. Refresh the custom-theme list so a
        // theme file dropped into the themes dir since launch shows up, and the
        // installed-font list so the panel's advisory warning stays current.
        self.ensure_sample_custom_theme();
        self.custom_themes = list_theme_definitions(&self.themes_dir).unwrap_or_default();
        if self.follow_system_appearance {
            self.system_theme_slot =
                SystemAppearanceSlot::from_window_appearance(window.appearance());
            self.apply_system_theme(window.appearance());
        } else {
            self.apply_manual_theme();
        }
        self.installed_font_names = cx.text_system().all_font_names();
        self.font_picker = None;
        self.preferences_tab = PreferencesTab::General;
        if self.shortcut_capture.take().is_some() {
            self.rebind_keys(cx);
        }
        self.reload_single_instance_preference();
        self.preference_search.reset(cx);
        self.preference_tab_changed();
        self.preferences_panel_open = true;
        self.detect_git_executable(cx);
        self.active_menu = None;
        self.dismiss_visual_block_menu();
        window.focus(&self.preferences_panel_focus, cx);
        cx.notify();
    }

    /// Installs the sample custom theme on first use: when the themes
    /// directory does not exist yet, create it and write `typewriter.toml` —
    /// a light palette that also demonstrates the optional `[fonts]` table
    /// (source/editor/rendered/code font contributions). Users edit or add
    /// files beside it to author their own themes.
    pub(super) fn ensure_sample_custom_theme(&mut self) {
        if self.themes_dir.exists() {
            return;
        }
        let sample = ThemeDefinition {
            name: "Typewriter".to_string(),
            is_dark: false,
            colors: ThemeColors {
                app_bg: 0xfaf6f0,
                panel_bg: 0xffffff,
                surface_bg: 0xfffdf8,
                text: 0x1f2937,
                muted: 0x78716c,
                border: 0xe7d8c0,
                active_bg: 0xf5e9d5,
                active_text: 0x92400e,
            },
            fonts: ThemeFonts {
                editor: Some("Cascadia Code".to_string()),
                rendered: Some("Georgia".to_string()),
                code: Some("Consolas".to_string()),
            },
        };
        let path = self.themes_dir.join("typewriter.toml");
        if let Err(err) = save_theme_definition(path, &sample) {
            self.status = self.trf(Msg::StatusSampleThemeSaveFailed, &[&err.to_string()]);
        }
    }

    pub(super) fn set_startup_behavior(
        &mut self,
        startup: StartupBehavior,
        cx: &mut Context<Self>,
    ) {
        self.startup = startup;
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn choose_startup_path(&mut self, files: bool, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files,
            directories: !files,
            multiple: false,
            prompt: Some(
                self.tr(if files {
                    Msg::PrefPanelStartupFile
                } else {
                    Msg::PrefPanelStartupFolder
                })
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let selection = receiver.await;
            let _ = this.update(cx, |app, cx| match selection {
                Ok(Ok(paths)) => {
                    app.apply_startup_path_selection(
                        paths.and_then(|paths| paths.into_iter().next()),
                        files,
                        cx,
                    );
                }
                Ok(Err(error)) => {
                    app.status = app.trf(
                        if files {
                            Msg::StatusOpenFailed
                        } else {
                            Msg::StatusOpenFolderFailed
                        },
                        &[&error.to_string()],
                    );
                    cx.notify();
                }
                Err(_) => {}
            });
        })
        .detach();
    }

    pub(super) fn apply_startup_path_selection(
        &mut self,
        path: Option<PathBuf>,
        files: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = path else {
            return;
        };
        if !path.is_absolute() || path.to_str().is_none() {
            self.status = self.tr(Msg::StatusConfiguredStartupUnavailable).into();
            cx.notify();
        } else if files && !is_openable_text_path(&path) {
            self.status = self.trf(Msg::StatusUnsupportedFile, &[&path.to_string_lossy()]);
            cx.notify();
        } else {
            let startup = if files {
                StartupBehavior::OpenFile(Some(path))
            } else {
                StartupBehavior::OpenFolder(Some(path))
            };
            self.set_startup_behavior(startup, cx);
        }
    }

    pub(super) fn reset_preferences(
        &mut self,
        _: &ResetPreferences,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            PromptLevel::Warning,
            self.tr(Msg::DialogResetTitle),
            Some(self.tr(Msg::DialogResetDetail)),
            &[
                PromptButton::ok(self.tr(Msg::DialogButtonReset)),
                PromptButton::cancel(self.tr(Msg::DialogButtonCancel)),
            ],
            cx,
        );
        self.active_menu = None;
        self.status = t(self.language, Msg::StatusWaitingPreferenceResetConfirm).into();
        cx.notify();

        let window_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let confirmed = matches!(answer.await, Ok(0));
            let _ = this.update(cx, |app, cx| {
                if confirmed {
                    let preferences = AppPreferences::default();
                    app.set_theme_selection(&preferences.theme);
                    app.manual_theme = preferences.theme;
                    app.manual_custom_theme = preferences.custom_theme;
                    app.follow_system_appearance = preferences.follow_system_appearance;
                    app.system_light_theme = preferences.system_light_theme;
                    app.system_dark_theme = preferences.system_dark_theme;
                    app.system_theme_slot = SystemAppearanceSlot::Light;
                    app.preferences_panel_open = false;
                    app.focus_mode = preferences.focus_mode;
                    app.typewriter_mode = preferences.typewriter_mode;
                    app.code_line_numbers = preferences.code_line_numbers;
                    app.visual_source_lines = preferences.visual_source_lines;
                    app.read_outline_follows_scroll = preferences.read_outline_follows_scroll;
                    app.code_theme = preferences.code_theme;
                    app.code_long_line_wrap = preferences.code_long_line_wrap;
                    app.set_visual_code_folding(preferences.visual_code_folding);
                    app.code_font_size = preferences.code_font_size;
                    app.preview_adaptive_width = preferences.preview_adaptive_width;
                    app.reading_measure = preferences.reading_measure;
                    app.writing_draft = None;
                    app.editor_font_size = preferences.editor_font_size;
                    app.rendered_font_size = preferences.rendered_font_size;
                    app.paragraph_spacing = preferences.paragraph_spacing;
                    app.line_spacing = preferences.line_spacing;
                    app.editor_font_family = None;
                    app.rendered_font_family = None;
                    app.code_font_family = None;
                    app.recompute_resolved_font_families();
                    app.refresh_typography_measurements(true, true);
                    app.heading_menu_max_level = preferences.heading_menu_max_level;
                    app.compact_interface = preferences.compact_interface;
                    app.compact_translucency = preferences.compact_translucency;
                    app.interface_zoom = preferences.interface_zoom;
                    app.reveal_active_tab_in_strip();
                    app.sync_scroll = preferences.sync_scroll;
                    app.stable_visual_inline = preferences.stable_visual_inline;
                    app.selection_toolbar_enabled = preferences.selection_toolbar_enabled;
                    app.set_punctuation_adjacent_bold(preferences.punctuation_adjacent_bold);
                    app.block_handle_menu = preferences.block_handle_menu;
                    app.slash_commands_enabled = preferences.slash_commands_enabled;
                    app.open_in_current_tab = preferences.open_in_current_tab;
                    app.startup = preferences.startup;
                    app.markdown_auto_pair = preferences.markdown_auto_pair;
                    app.sidebar_visibility_override = preferences.sidebar_visible;
                    app.sidebar_visible = app.file_tree.is_some();
                    app.sidebar_tab = preferences.sidebar_tab;
                    app.outline_position = preferences.outline_position;
                    app.outline_visible = preferences.outline_visible;
                    app.auto_save_preferences = preferences.auto_save;
                    app.automatically_download_updates = preferences.automatically_download_updates;
                    app.code_block_preferences = preferences.code_blocks;
                    app.code_formatter_availability_cached = None;
                    if app.preferences_panel_open && app.preferences_tab == PreferencesTab::Editor {
                        app.refresh_code_formatter_availability(cx);
                    }
                    app.image_preferences = preferences.images;
                    app.ai_preferences = preferences.ai;
                    app.ai_ui.invalidate();
                    app.ai_ui.sync_draft(&app.ai_preferences, cx);
                    app.ai_ui
                        .set_guidance(&app.ai_preferences.writing_guidance.clone(), cx);
                    // Reset also restores the default interface language.
                    app.language = Language::from_code(&preferences.language);
                    app.clear_shortcut_overrides(cx);
                    app.single_instance = preferences.single_instance;
                    app.persist_preferences_with_open_routing();
                    install_menus(app.language, app.heading_menu_max_level, cx);
                    app.status = t(app.language, Msg::StatusPreferencesReset).into();
                } else {
                    app.status = t(app.language, Msg::StatusPreferenceResetCanceled).into();
                }
                cx.notify();
            });
            if confirmed {
                let _ = window_handle.update(cx, |_, window, _| window.set_content_zoom(1.));
            }
        })
        .detach();
    }

    pub(super) fn toggle_focus_mode(
        &mut self,
        _: &ToggleFocusMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_mode = !self.focus_mode;
        self.status = t(
            self.language,
            if self.focus_mode {
                Msg::StatusFocusModeOn
            } else {
                Msg::StatusFocusModeOff
            },
        )
        .into();
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn toggle_typewriter_mode(
        &mut self,
        _: &ToggleTypewriterMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.typewriter_mode = !self.typewriter_mode;
        self.center_cursor_if_typewriter();
        self.status = t(
            self.language,
            if self.typewriter_mode {
                Msg::StatusTypewriterModeOn
            } else {
                Msg::StatusTypewriterModeOff
            },
        )
        .into();
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn toggle_code_line_numbers(
        &mut self,
        _: &ToggleCodeLineNumbers,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.code_line_numbers = !self.code_line_numbers;
        self.status = t(
            self.language,
            if self.code_line_numbers {
                Msg::StatusCodeLineNumbersOn
            } else {
                Msg::StatusCodeLineNumbersOff
            },
        )
        .into();
        self.persist_preferences();
        self.active_menu = None;
        cx.notify();
    }

    pub(super) fn use_compact_spacing(&mut self, cx: &mut Context<Self>) {
        self.paragraph_spacing = 8;
        self.line_spacing = 100;
        self.refresh_typography_measurements(true, true);
        self.center_cursor_if_typewriter();
        self.status = self.tr(Msg::PrefCompactSpacing).into();
        self.persist_preferences();
        cx.notify();
    }

    /// Selects the code display theme. Presentation-only: the
    /// palette is applied at render time, so no measurement invalidation is
    /// needed.
    pub(super) fn set_code_theme(&mut self, theme: CodeTheme, cx: &mut Context<Self>) {
        if self.code_theme == theme {
            return;
        }
        self.code_theme = theme;
        self.status = t(
            self.language,
            match theme {
                CodeTheme::Follow => Msg::PrefPanelFontFollowThemeAction,
                CodeTheme::Light => Msg::StatusCodeThemeLight,
                CodeTheme::Dark => Msg::StatusCodeThemeDark,
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_code_wrap(&mut self, cx: &mut Context<Self>) {
        self.code_long_line_wrap = !self.code_long_line_wrap;
        self.status = t(
            self.language,
            if self.code_long_line_wrap {
                Msg::StatusCodeWrapOn
            } else {
                Msg::StatusCodeWrapOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_code_font_size(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_code_font_size(value);
        if self.code_font_size == Some(value) {
            return;
        }
        self.code_font_size = Some(value);
        self.refresh_typography_measurements(false, true);
        self.status = self.trf(Msg::StatusCodeFontSize, &[&format!("{value}px")]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_visual_code_folding(&mut self, cx: &mut Context<Self>) {
        self.set_visual_code_folding(!self.visual_code_folding);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_visual_code_folding(&mut self, enabled: bool) {
        if self.visual_code_folding == enabled {
            return;
        }
        self.visual_code_folding = enabled;
        for tab in &mut self.tabs {
            let Some(tab) = tab.document_tab_mut() else {
                continue;
            };
            if !enabled {
                tab.folded_visual_code_blocks.clear();
                if let Some(dormant) = tab.dormant_visual_state.as_mut() {
                    dormant.folded_code.clear();
                }
            }
            tab.invalidate_visual_layout();
        }
    }

    /// Clears the explicit code size, returning to reading-size derivation.
    pub(super) fn clear_code_font_size(&mut self, cx: &mut Context<Self>) {
        if self.code_font_size.is_none() {
            return;
        }
        self.code_font_size = None;
        self.refresh_typography_measurements(false, true);
        self.status = self.tr(Msg::StatusCodeFontSizeFollowReading).into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_preview_adaptive_width(&mut self, cx: &mut Context<Self>) {
        self.preview_adaptive_width = !self.preview_adaptive_width;
        self.status = t(
            self.language,
            if self.preview_adaptive_width {
                Msg::StatusPreviewAdaptiveWidthOn
            } else {
                Msg::StatusPreviewAdaptiveWidthOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_editor_font_size(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_editor_font_size(value);
        if self.editor_font_size == value {
            return;
        }
        self.editor_font_size = value;
        self.refresh_typography_measurements(true, false);
        self.center_cursor_if_typewriter();
        self.status = self.trf(Msg::StatusEditorFontSize, &[&format!("{value}px")]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_rendered_font_size(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_rendered_font_size(value);
        if self.rendered_font_size == value {
            return;
        }
        self.rendered_font_size = value;
        self.refresh_typography_measurements(false, true);
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            self.center_cursor_if_typewriter();
        }
        self.status = self.trf(Msg::StatusRenderedFontSize, &[&format!("{value}px")]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_paragraph_spacing(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_paragraph_spacing(value);
        if self.paragraph_spacing == value {
            return;
        }
        self.paragraph_spacing = value;
        self.refresh_typography_measurements(false, true);
        if matches!(self.rendered_view_mode(), ViewMode::VisualEdit) {
            self.center_cursor_if_typewriter();
        }
        self.status = self.trf(Msg::StatusParagraphSpacing, &[&format!("{value}px")]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_line_spacing(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_line_spacing(value);
        if self.line_spacing == value {
            return;
        }
        self.line_spacing = value;
        self.refresh_typography_measurements(true, true);
        self.center_cursor_if_typewriter();
        self.status = self.trf(Msg::StatusLineSpacing, &[&format!("{value}%")]);
        self.persist_preferences();
        cx.notify();
    }

    /// Localized row label for one font slot (shared by panel rows and the
    /// apply/follow-theme status messages).
    pub(super) fn font_slot_label(&self, slot: FontSlot) -> &'static str {
        t(
            self.language,
            match slot {
                FontSlot::Word => return markion::i18n::WordLabel::Font.text(self.language),
                FontSlot::Editor => Msg::PrefPanelEditorFontFamily,
                FontSlot::Rendered => Msg::PrefPanelRenderedFontFamily,
                FontSlot::Code => Msg::PrefPanelCodeFontFamily,
            },
        )
    }

    /// Sets or clears one slot's explicit font-family preference. `None`
    /// (or an empty string) returns the slot to follow-theme resolution.
    pub(super) fn set_font_family(
        &mut self,
        slot: FontSlot,
        family: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let family = markion::normalize_font_family(family.as_deref());
        let current = match slot {
            FontSlot::Word => {
                self.export_preferences.docx.layout.font = family;
                self.persist_preferences();
                cx.notify();
                return;
            }
            FontSlot::Editor => &mut self.editor_font_family,
            FontSlot::Rendered => &mut self.rendered_font_family,
            FontSlot::Code => &mut self.code_font_family,
        };
        if *current == family {
            return;
        }
        *current = family;
        let previous = self.resolved_font_families.clone();
        let resolved = self.recompute_resolved_font_families();
        if resolved != previous {
            self.refresh_typography_measurements(true, true);
            self.center_cursor_if_typewriter();
        }
        let resolved_name = slot.select(&resolved);
        self.status = if resolved_name != SYSTEM_UI_FONT_FAMILY {
            self.trf(
                Msg::StatusFontFamilyApplied,
                &[self.font_slot_label(slot), resolved_name],
            )
        } else {
            self.trf(
                Msg::StatusFontFamilyFollowTheme,
                &[self.font_slot_label(slot)],
            )
        };
        self.persist_preferences();
        cx.notify();
    }

    /// Opens (or closes, when already open for the same slot) the installed-
    /// font selection list for one slot. Only one list is open at a time.
    pub(super) fn toggle_font_picker(&mut self, slot: FontSlot, cx: &mut Context<Self>) {
        self.font_picker = match self.font_picker {
            Some(open) if open == slot => None,
            _ => Some(slot),
        };
        cx.notify();
    }

    /// Chooses a family from a slot's selection list (`None` = follow theme),
    /// applying and persisting it, then closes the list.
    pub(super) fn choose_font_family(
        &mut self,
        slot: FontSlot,
        family: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.font_picker = None;
        self.set_font_family(slot, family, cx);
    }

    /// Invalidates only presentation measurements affected by typography.
    /// Document versions, derived Markdown caches, highlights, shared text,
    /// selection/history, and the list block `Arc`s remain untouched.
    pub(super) fn refresh_typography_measurements(
        &mut self,
        editor_changed: bool,
        rendered_changed: bool,
    ) {
        let metrics = self.typography_metrics();
        for tab in &mut self.tabs {
            let Some(tab) = tab.document_tab_mut() else {
                continue;
            };
            if editor_changed {
                tab.invalidate_source_layout();
                tab.line_height = px(metrics.editor_line_height);
                *tab.measured_height_cache.borrow_mut() = None;
            }
            if rendered_changed {
                invalidate_list_measurements_around_scroll_anchor(&tab.preview_list);
                tab.invalidate_visual_layout();
                tab.sync_scroll_state.invalidate_geometry();
            }
        }
    }

    pub(super) fn toggle_sync_scroll(&mut self, cx: &mut Context<Self>) {
        self.sync_scroll = !self.sync_scroll;
        // Seed from the current pane positions on the next Split frame; toggling
        // the preference never yanks either pane immediately.
        for tab in &mut self.tabs {
            let Some(tab) = tab.document_tab_mut() else {
                continue;
            };
            tab.sync_scroll_state.reset();
        }
        self.status = t(
            self.language,
            if self.sync_scroll {
                Msg::StatusSyncScrollOn
            } else {
                Msg::StatusSyncScrollOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_show_hidden_files(&mut self, cx: &mut Context<Self>) {
        self.show_hidden_files = !self.show_hidden_files;
        self.status = t(
            self.language,
            if self.show_hidden_files {
                Msg::StatusShowHiddenFilesOn
            } else {
                Msg::StatusShowHiddenFilesOff
            },
        )
        .into();
        self.persist_preferences();
        // Re-scan under the new visibility rule so hidden entries appear or
        // disappear on the next render, before notifying the view.
        self.refresh_file_tree(cx);
        // The watcher filters events by the hidden-entry rule it was armed
        // with, so re-arm it under the new rule.
        self.arm_file_tree_watch(cx);
        cx.notify();
    }

    pub(super) fn toggle_show_code_files(&mut self, cx: &mut Context<Self>) {
        self.show_code_files = !self.show_code_files;
        self.status = t(
            self.language,
            if self.show_code_files {
                Msg::StatusShowCodeFilesOn
            } else {
                Msg::StatusShowCodeFilesOff
            },
        )
        .into();
        self.persist_preferences();
        self.refresh_file_tree(cx);
        cx.notify();
    }

    pub(super) fn toggle_stable_visual_inline(&mut self, cx: &mut Context<Self>) {
        self.stable_visual_inline = !self.stable_visual_inline;
        self.status = t(
            self.language,
            if self.stable_visual_inline {
                Msg::StatusStableVisualInlineOn
            } else {
                Msg::StatusStableVisualInlineOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_selection_toolbar(&mut self, cx: &mut Context<Self>) {
        self.selection_toolbar_enabled = !self.selection_toolbar_enabled;
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_punctuation_adjacent_bold(&mut self, cx: &mut Context<Self>) {
        self.set_punctuation_adjacent_bold(!self.punctuation_adjacent_bold);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_punctuation_adjacent_bold(&mut self, enabled: bool) {
        if self.punctuation_adjacent_bold == enabled {
            return;
        }
        self.punctuation_adjacent_bold = enabled;
        for tab in self.tabs.iter_mut().filter_map(EditorTab::document_tab_mut) {
            tab.document.set_punctuation_adjacent_bold(enabled);
            // The text version is unchanged, so explicitly discard work for
            // the old parser setting and bypass preview debounce on repaint.
            tab.preview_parse_inflight = None;
            tab.preview_reflects_version = None;
            tab.clear_preview_selection();
        }
        if self.search_visible && matches!(self.rendered_view_mode(), ViewMode::Read) {
            self.search_generation = None;
            self.refresh_search_matches();
        }
    }

    pub(super) fn toggle_block_handle_menu(&mut self, cx: &mut Context<Self>) {
        self.block_handle_menu = !self.block_handle_menu;
        if !self.block_handle_menu && self.block_menu.as_ref().is_some_and(|menu| menu.from_grip) {
            self.dismiss_visual_block_menu();
        }
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_slash_commands(&mut self, cx: &mut Context<Self>) {
        self.slash_commands_enabled = !self.slash_commands_enabled;
        self.slash_commands = None;
        self.dismissed_slash_query = None;
        self.sync_slash_command_state(cx);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_single_instance(&mut self, cx: &mut Context<Self>) {
        let current = load_app_preferences(&self.preferences_path)
            .map_or(self.single_instance, |preferences| {
                preferences.single_instance
            });
        self.single_instance = !current;
        self.persist_preferences_with_open_routing();
        cx.notify();
    }

    pub(super) fn toggle_open_in_current_tab(&mut self, cx: &mut Context<Self>) {
        self.open_in_current_tab = !self.open_in_current_tab;
        self.status = t(
            self.language,
            if self.open_in_current_tab {
                Msg::StatusOpenInCurrentTabOn
            } else {
                Msg::StatusOpenInCurrentTabOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_markdown_auto_pair(&mut self, cx: &mut Context<Self>) {
        self.markdown_auto_pair = !self.markdown_auto_pair;
        self.status = t(
            self.language,
            if self.markdown_auto_pair {
                Msg::StatusMarkdownAutoPairOn
            } else {
                Msg::StatusMarkdownAutoPairOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_silent_save(&mut self, cx: &mut Context<Self>) {
        self.auto_save_preferences.silent_save = !self.auto_save_preferences.silent_save;
        self.status = t(
            self.language,
            if self.auto_save_preferences.silent_save {
                Msg::StatusSilentSaveOn
            } else {
                Msg::StatusSilentSaveOff
            },
        )
        .into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn toggle_git_background_check(&mut self, cx: &mut Context<Self>) {
        self.git_preferences.background_check = !self.git_preferences.background_check;
        let enabled = self.git_preferences.background_check;
        if !self.git_preferences.background_check {
            self.git_background_scheduler.deactivate();
        }
        let workspace_root = self.workspace_root.clone();
        if let Err(error) = PolicyStore::new(default_git_sync_policy_path()).update(|policies| {
            if let Some(policy) = policies
                .repositories
                .iter_mut()
                .filter(|policy| workspace_root.starts_with(&policy.identity.worktree_root))
                .max_by_key(|policy| policy.identity.worktree_root.components().count())
            {
                policy.background_fetch = enabled;
            }
        }) {
            self.status = self.trf(Msg::StatusGitSyncFailed, &[&error.to_string()]);
            cx.notify();
            return;
        }
        self.status = self.tr(Msg::PrefPanelGitBackgroundCheck).into();
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn set_auto_save_delay_secs(&mut self, value: i64, cx: &mut Context<Self>) {
        let value = normalize_auto_save_delay_secs(value);
        if self.auto_save_preferences.delay_secs == value {
            return;
        }
        self.auto_save_preferences.delay_secs = value;
        self.status = self.trf(Msg::StatusAutoSaveDelay, &[&value.to_string()]);
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn mark_sync_scroll_driver(&mut self, driver: PaneScrollTarget) {
        if !matches!(driver, PaneScrollTarget::Editor | PaneScrollTarget::Preview) {
            return;
        }
        if matches!(driver, PaneScrollTarget::Preview) {
            // Manual scrolling cancels a late alignment but keeps Return available.
            self.cancel_read_entry();
        }
        if let Some(tab) = self.active_tab_mut().document_tab_mut() {
            if matches!(driver, PaneScrollTarget::Preview) {
                tab.read_outline_jump = None;
            }
            tab.sync_scroll_state.mark_driver(driver);
        }
    }

    /// Source-mapped Split Preview coupling. Each render observes the two
    /// independent scroll states, resolves one driver, maps its top content
    /// edge through preview block source ranges, and writes only the follower.
    pub(super) fn reconcile_sync_scroll(&mut self, cx: &mut Context<Self>) {
        if !sync_scroll_is_active(self.rendered_view_mode(), self.sync_scroll) {
            return;
        }
        let Some(tab) = self.tabs[self.active_tab].document_tab_mut() else {
            return;
        };
        let editor_max = f32::from(tab.editor_scroll.max_offset().y.max(px(0.)));
        let preview_max = f32::from(tab.preview_list.max_offset_for_scrollbar().y.max(px(0.)));
        let editor_offset = f32::from(-tab.editor_scroll.offset().y)
            .max(0.)
            .min(editor_max);
        let preview_offset = f32::from(-tab.preview_list.scroll_px_offset_for_scrollbar().y)
            .max(0.)
            .min(preview_max);
        let logical_top = tab.preview_list.logical_scroll_top();
        let preview_position = SyncPreviewPosition {
            item_ix: logical_top.item_ix,
            offset_in_item: f32::from(logical_top.offset_in_item),
        };

        // A newly measured/reflowed follower may normalize the target once
        // after our render-time write. Retry that expected target once before
        // raw-offset driver detection can mistake the normalization for input.
        if tab.sync_scroll_state.driver_hint.is_none()
            && !tab.sync_scroll_state.expected_follower_retried
            && let Some(expected) = tab.sync_scroll_state.expected_follower
        {
            let mismatched = match expected {
                ExpectedSyncFollower::Editor(expected_offset) => {
                    (editor_offset - expected_offset).abs() > SYNC_SCROLL_PIXEL_EPSILON
                }
                ExpectedSyncFollower::Preview(expected_position) => {
                    preview_position.item_ix != expected_position.item_ix
                        || (preview_position.offset_in_item - expected_position.offset_in_item)
                            .abs()
                            > SYNC_SCROLL_PIXEL_EPSILON
                }
            };
            if mismatched {
                match expected {
                    ExpectedSyncFollower::Editor(expected_offset) => {
                        tab.editor_scroll
                            .set_offset(point(px(0.), px(-expected_offset)));
                        tab.sync_scroll_state.last_editor_offset = Some(expected_offset);
                    }
                    ExpectedSyncFollower::Preview(expected_position) => {
                        tab.preview_list.scroll_to(gpui::ListOffset {
                            item_ix: expected_position.item_ix,
                            offset_in_item: px(expected_position.offset_in_item),
                        });
                        tab.sync_scroll_state.last_preview_position = Some(expected_position);
                    }
                }
                tab.sync_scroll_state.expected_follower_retried = true;
                cx.notify();
                return;
            }
        }

        // A coarse jump to an unmeasured virtual row is refined after the row
        // has gone through one layout. New user input cancels the pending step.
        if tab.sync_scroll_state.driver_hint.is_some() {
            tab.sync_scroll_state.pending_preview_refinement = None;
        } else if let Some(pending) = tab.sync_scroll_state.pending_preview_refinement {
            let valid = pending.version == tab.document.version()
                && tab.preview_reflects_version == Some(pending.version)
                && pending.item_ix < tab.preview_list_blocks.len();
            if !valid {
                tab.sync_scroll_state.pending_preview_refinement = None;
            } else if let Some(bounds) = tab.preview_list.bounds_for_item(pending.item_ix) {
                tab.sync_scroll_state.pending_preview_refinement = None;
                if bounds.size.height > px(0.) {
                    let offset = (f32::from(bounds.size.height) * pending.progress).max(0.);
                    tab.preview_list.scroll_to(gpui::ListOffset {
                        item_ix: pending.item_ix,
                        offset_in_item: px(offset),
                    });
                    let actual = SyncPreviewPosition {
                        item_ix: pending.item_ix,
                        offset_in_item: offset,
                    };
                    tab.sync_scroll_state.last_editor_offset = Some(editor_offset);
                    tab.sync_scroll_state.last_preview_position = Some(actual);
                    tab.sync_scroll_state.expected_follower =
                        Some(ExpectedSyncFollower::Preview(actual));
                    tab.sync_scroll_state.expected_follower_retried = false;
                    cx.notify();
                    return;
                }
            } else {
                // The coarse `scroll_to` makes this row the next layout's
                // anchor. Schedule exactly that post-layout refinement frame.
                cx.notify();
                return;
            }
        }

        let Some(driver) =
            select_sync_scroll_driver(&mut tab.sync_scroll_state, editor_offset, preview_position)
        else {
            return;
        };

        if matches!(driver, PaneScrollTarget::Visual)
            || (driver == PaneScrollTarget::Editor && editor_max <= 1.)
            || (driver == PaneScrollTarget::Preview && preview_max <= 1.)
        {
            return;
        }
        let version = tab.document.version();
        if !tab.source_layout_is_current()
            || !sync_scroll_mapping_is_current(
                version,
                tab.source_layout_key,
                tab.preview_reflects_version,
                !tab.preview_list_blocks.is_empty(),
            )
        {
            tab.sync_scroll_state.deferred_driver = Some(driver);
            return;
        }

        match driver {
            PaneScrollTarget::Editor => {
                let source_viewport_top =
                    (editor_offset - f32::from(tab.source_typewriter_inset)).max(0.);
                let source_offset = if editor_offset >= editor_max - SYNC_SCROLL_PIXEL_EPSILON {
                    tab.document.text().len()
                } else {
                    let Some(offset) = tab.source_offset_for_content_y(source_viewport_top) else {
                        tab.sync_scroll_state.deferred_driver = Some(driver);
                        return;
                    };
                    offset
                };
                let Some(anchor) = preview_anchor_for_source_offset(
                    &tab.preview_list_blocks,
                    source_offset,
                    tab.document.text().len(),
                ) else {
                    return;
                };
                match anchor {
                    PreviewScrollAnchor::Start => {
                        tab.preview_list.scroll_to(gpui::ListOffset::default());
                    }
                    PreviewScrollAnchor::End => {
                        tab.preview_list
                            .set_offset_from_scrollbar(point(px(0.), px(-preview_max)));
                    }
                    PreviewScrollAnchor::Block { item_ix } => {
                        let range = tab.preview_list_blocks[item_ix].source_range();
                        let Some(start_y) = tab.source_content_y_for_offset(range.start) else {
                            tab.sync_scroll_state.deferred_driver = Some(driver);
                            return;
                        };
                        let Some(mut end_y) = tab.source_content_y_for_offset(range.end) else {
                            tab.sync_scroll_state.deferred_driver = Some(driver);
                            return;
                        };
                        end_y = end_y.max(start_y + f32::from(tab.line_height));
                        let progress = if source_offset < range.start {
                            0.
                        } else {
                            sync_interval_progress(source_viewport_top, start_y, end_y)
                        };
                        if let Some(bounds) = tab.preview_list.bounds_for_item(item_ix) {
                            tab.preview_list.scroll_to(gpui::ListOffset {
                                item_ix,
                                offset_in_item: px(f32::from(bounds.size.height) * progress),
                            });
                        } else {
                            tab.preview_list.scroll_to(gpui::ListOffset {
                                item_ix,
                                offset_in_item: px(0.),
                            });
                            tab.sync_scroll_state.pending_preview_refinement =
                                Some(PendingPreviewRefinement {
                                    version,
                                    item_ix,
                                    progress,
                                });
                        }
                    }
                }
                let actual = tab.preview_list.logical_scroll_top();
                let actual = SyncPreviewPosition {
                    item_ix: actual.item_ix,
                    offset_in_item: f32::from(actual.offset_in_item),
                };
                tab.sync_scroll_state.last_preview_position = Some(actual);
                tab.sync_scroll_state.expected_follower =
                    Some(ExpectedSyncFollower::Preview(actual));
                tab.sync_scroll_state.expected_follower_retried = false;
            }
            PaneScrollTarget::Preview => {
                let target = if preview_offset <= SYNC_SCROLL_PIXEL_EPSILON {
                    0.
                } else if preview_offset >= preview_max - SYNC_SCROLL_PIXEL_EPSILON
                    || preview_position.item_ix >= tab.preview_list_blocks.len()
                {
                    editor_max
                } else {
                    let item_ix = preview_position.item_ix;
                    let Some(bounds) = tab.preview_list.bounds_for_item(item_ix) else {
                        tab.sync_scroll_state.deferred_driver = Some(driver);
                        cx.notify();
                        return;
                    };
                    let progress = sync_interval_progress(
                        preview_position.offset_in_item,
                        0.,
                        f32::from(bounds.size.height),
                    );
                    let range = tab.preview_list_blocks[item_ix].source_range();
                    let Some(start_y) = tab.source_content_y_for_offset(range.start) else {
                        tab.sync_scroll_state.deferred_driver = Some(driver);
                        return;
                    };
                    let Some(mut end_y) = tab.source_content_y_for_offset(range.end) else {
                        tab.sync_scroll_state.deferred_driver = Some(driver);
                        return;
                    };
                    end_y = end_y.max(start_y + f32::from(tab.line_height));
                    (sync_interpolate(start_y, end_y, progress)
                        + f32::from(tab.source_typewriter_inset))
                    .clamp(0., editor_max)
                };
                tab.editor_scroll.set_offset(point(px(0.), px(-target)));
                let actual = f32::from(-tab.editor_scroll.offset().y)
                    .max(0.)
                    .min(editor_max);
                tab.sync_scroll_state.last_editor_offset = Some(actual);
                tab.sync_scroll_state.expected_follower =
                    Some(ExpectedSyncFollower::Editor(actual));
                tab.sync_scroll_state.expected_follower_retried = false;
            }
            PaneScrollTarget::Visual
            | PaneScrollTarget::PreferencesGeneral
            | PaneScrollTarget::PreferencesAppearance
            | PaneScrollTarget::PreferencesImages
            | PaneScrollTarget::PreferencesShortcutCategories
            | PaneScrollTarget::PreferencesShortcutActions
            | PaneScrollTarget::PreferencesExport
            | PaneScrollTarget::PreferencesEditor
            | PaneScrollTarget::FileTree
            | PaneScrollTarget::Outline
            | PaneScrollTarget::MarkdownReference
            | PaneScrollTarget::ExamplesGallery => return,
        }
        cx.notify();
    }
}

/// Marks every virtual-list item unmeasured while keeping the current logical
/// item as the scroll anchor. Replacing the whole `0..count` range at once
/// makes GPUI move an anchor inside that range to item zero; splitting around
/// the anchor preserves the user's document position across typography reflow.
pub(super) fn invalidate_list_measurements_around_scroll_anchor(list: &ListState) {
    let count = list.item_count();
    if count == 0 {
        return;
    }
    let scroll_top = list.logical_scroll_top();
    let anchor = scroll_top.item_ix.min(count - 1);
    if anchor + 1 < count {
        list.splice(anchor + 1..count, count - anchor - 1);
    }
    if anchor > 0 {
        list.splice(0..anchor, anchor);
    }
    list.splice(anchor..anchor + 1, 1);
    list.scroll_to(gpui::ListOffset {
        item_ix: anchor,
        offset_in_item: scroll_top.offset_in_item,
    });
}
