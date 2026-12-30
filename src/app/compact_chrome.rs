use super::root_view::SearchTooltip;
use super::*;
use crate::ui::icon::{Icon, icon};
#[cfg(not(windows))]
use gpui::WindowBackgroundAppearance;

pub(super) const COMPACT_BAR_HEIGHT: f32 = markion_ui::BAR;
pub(super) const COMPACT_MENU_LEFT: f32 = 8.;

// On macOS, GPUI's BlurredView strips Apple's own material fill and tone layers
// so only raw behind-window blur remains beneath our surface tint. On Linux,
// KWin's blur likewise has no Windows Acrylic luminosity veil (and compositors
// without blur expose raw transparency), so Linux uses higher tint opacities to
// keep sidebars and toolbars calmly frosted and legible across light and dark
// themes.
#[cfg(target_os = "macos")]
pub(super) const SECONDARY_PANEL_BACKDROP_ALPHA: f32 = 0.85;
#[cfg(target_os = "linux")]
pub(super) const SECONDARY_PANEL_BACKDROP_ALPHA: f32 = 0.90;
#[cfg(target_os = "linux")]
pub(super) const SECONDARY_PANEL_UNBLURRED_BACKDROP_ALPHA: f32 = 0.94;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) const SECONDARY_PANEL_BACKDROP_ALPHA: f32 = 0.82;

#[cfg(target_os = "macos")]
const CHROME_ITEM_SURFACE_ALPHA: f32 = 0.56;
#[cfg(target_os = "linux")]
pub(super) const CHROME_ITEM_SURFACE_ALPHA: f32 = 0.66;
#[cfg(target_os = "linux")]
pub(super) const CHROME_ITEM_UNBLURRED_SURFACE_ALPHA: f32 = 0.74;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
const CHROME_ITEM_SURFACE_ALPHA: f32 = 0.46;

#[cfg(target_os = "macos")]
const CHROME_ITEM_ACTIVE_ALPHA: f32 = 0.58;
#[cfg(target_os = "linux")]
pub(super) const CHROME_ITEM_ACTIVE_ALPHA: f32 = 0.68;
#[cfg(target_os = "linux")]
pub(super) const CHROME_ITEM_UNBLURRED_ACTIVE_ALPHA: f32 = 0.76;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
const CHROME_ITEM_ACTIVE_ALPHA: f32 = 0.56;

impl MarkionApp {
    pub(super) fn compact_uses_window_backdrop(&self) -> bool {
        self.compact_backdrop_applied == Some(true)
    }

    pub(super) fn sync_compact_backdrop(&mut self, window: &Window) {
        if self.compact_interface && self.compact_translucency {
            if self.compact_backdrop_applied.is_none() {
                self.compact_backdrop_blurred = window.backdrop_blur_supported();
                self.compact_backdrop_applied = Some(set_compact_backdrop(window, true));
            }
        } else if self.compact_backdrop_applied.take() == Some(true) {
            self.compact_backdrop_blurred = true;
            set_compact_backdrop(window, false);
        }
    }

    fn secondary_panel_backdrop_alpha(&self) -> f32 {
        #[cfg(target_os = "linux")]
        if !self.compact_backdrop_blurred {
            return SECONDARY_PANEL_UNBLURRED_BACKDROP_ALPHA;
        }
        SECONDARY_PANEL_BACKDROP_ALPHA
    }

    fn chrome_item_surface_alpha(&self) -> f32 {
        #[cfg(target_os = "linux")]
        if !self.compact_backdrop_blurred {
            return CHROME_ITEM_UNBLURRED_SURFACE_ALPHA;
        }
        CHROME_ITEM_SURFACE_ALPHA
    }

    fn chrome_item_active_alpha(&self) -> f32 {
        #[cfg(target_os = "linux")]
        if !self.compact_backdrop_blurred {
            return CHROME_ITEM_UNBLURRED_ACTIVE_ALPHA;
        }
        CHROME_ITEM_ACTIVE_ALPHA
    }

    pub(super) fn secondary_panel_background(&self, palette: ThemePalette) -> Rgba {
        if self.compact_uses_window_backdrop() {
            Rgba {
                a: self.secondary_panel_backdrop_alpha(),
                ..palette.panel_bg
            }
        } else {
            palette.panel_bg
        }
    }

    /// Item fills are painted over the shared panel, so ordinary rows can
    /// inherit its tint and state highlights need only a partial overlay.
    pub(super) fn chrome_item_palette(&self, palette: ThemePalette) -> ThemePalette {
        if self.compact_uses_window_backdrop() {
            ThemePalette {
                panel_bg: Rgba {
                    a: 0.,
                    ..palette.panel_bg
                },
                surface_bg: Rgba {
                    a: self.chrome_item_surface_alpha(),
                    ..palette.surface_bg
                },
                active_bg: Rgba {
                    a: self.chrome_item_active_alpha(),
                    ..palette.active_bg
                },
                ..palette
            }
        } else {
            palette
        }
    }

    /// Topmost title bar strip on macOS when `appears_transparent` extends
    /// `contentView` behind the traffic lights. Uses the same translucent or
    /// solid panel fill as `compact_row` so the top chrome reads as one piece.
    pub(super) fn macos_titlebar_row(
        &self,
        height: Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let palette = self.palette();
        div()
            .id("macos-titlebar")
            .debug_selector(|| "macos-titlebar".to_string())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w_full()
            .h(height)
            .px(px(80.) * window.content_zoom().recip())
            .bg(self.secondary_panel_background(palette))
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.text)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, event: &MouseDownEvent, window, cx| {
                    app.close_menu(event, window, cx);
                    if event.click_count >= 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                }),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(self.desired_window_title()),
            )
    }

    /// Topmost title bar strip on Linux X11 sessions where the compositor
    /// honors `_DEEPIN_NO_TITLEBAR` (such as UOS 25 `kwin_x11`), keeping native
    /// rounded corners, shadows, and resize borders while letting the title bar
    /// share the same translucent or solid panel fill as `compact_row`.
    pub(super) fn linux_titlebar_row(
        &self,
        height: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let palette = self.palette();
        let controls = window_controls::csd_window_controls(self, window, cx, px(0.));
        let right_cluster_width = window_controls::csd_controls_width(window);
        div()
            .id("linux-titlebar")
            .debug_selector(|| "linux-titlebar".to_string())
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(height)
            .bg(self.secondary_panel_background(palette))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.text)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, event: &MouseDownEvent, window, cx| {
                    app.close_menu(event, window, cx);
                    app.on_csd_drag_down(event, window, cx);
                }),
            )
            .on_mouse_move(cx.listener(MarkionApp::on_csd_drag_move))
            .on_click(cx.listener(MarkionApp::on_csd_drag_click))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|app, event: &MouseDownEvent, window, cx| {
                    app.close_menu(event, window, cx);
                    window.show_window_menu(event.position);
                }),
            )
            .child(div().flex_none().w(right_cluster_width))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(self.desired_window_title()),
                    ),
            )
            .child(controls)
    }

    pub(super) fn compact_row(
        &self,
        csd_radii: gpui::Corners<Pixels>,
        csd_drag: Option<Stateful<Div>>,
        csd_controls: Option<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = self.palette();
        let wide = window_controls::content_viewport_size(window).width >= px(620.)
            || self.active_tab().is_image()
            || self.active_document_kind().is_source_only();
        let sidebar_open = self.sidebar_is_open(SidebarPane::Left, window);
        let sidebar_label = if sidebar_open {
            Msg::CompactHideSidebar
        } else {
            Msg::CompactShowSidebar
        };
        div()
            .debug_selector(|| "compact-chrome-row".to_string())
            .flex()
            .flex_none()
            .items_center()
            .h(px(COMPACT_BAR_HEIGHT))
            .pl(px(COMPACT_MENU_LEFT))
            .when(csd_controls.is_none(), |row| row.pr_2())
            .gap_1()
            .relative()
            .rounded_tl(csd_radii.top_left)
            .rounded_tr(csd_radii.top_right)
            .bg(self.secondary_panel_background(palette))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::close_menu))
            .child(
                chrome_button(
                    "compact-menu-button",
                    Icon::Menu,
                    self.tr(Msg::CompactApplicationMenu),
                    self.active_menu.is_some(),
                    palette,
                    cx.listener(|app, _: &ClickEvent, _, cx| {
                        if !app.dismiss_application_menu() {
                            app.toggle_menu(AppMenu::All, cx);
                        } else {
                            cx.notify();
                        }
                    }),
                )
                .aria_expanded(self.active_menu.is_some())
                .on_a11y_action(gpui::AccessibleAction::Expand, {
                    let listener = cx.listener(|app, _, _, cx| {
                        if app.active_menu.is_none() {
                            app.toggle_menu(AppMenu::All, cx);
                        }
                    });
                    move |_, window, cx| listener(&(), window, cx)
                })
                .on_a11y_action(gpui::AccessibleAction::Collapse, {
                    let listener = cx.listener(|app, _, _, cx| {
                        if app.dismiss_application_menu() {
                            cx.notify();
                        }
                    });
                    move |_, window, cx| listener(&(), window, cx)
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
            )
            .child(chrome_button(
                "compact-sidebar-button",
                Icon::PanelLeft,
                self.tr(sidebar_label),
                sidebar_open,
                palette,
                cx.listener(|app, _: &ClickEvent, window, cx| {
                    if app.outline_position == OutlinePosition::Right {
                        app.toggle_file_tree(&ToggleFileTree, window, cx);
                    } else {
                        app.toggle_sidebar(&ToggleSidebar, window, cx);
                    }
                }),
            ))
            .when(self.outline_position == OutlinePosition::Left, |row| {
                row.child(self.outline_toggle_button(window, cx))
            })
            .child(self.tab_bar_view(csd_drag.is_some(), cx))
            .child(self.quick_open_button(window, cx))
            .child(self.writing_controls(window, cx))
            .when(self.outline_position == OutlinePosition::Right, |row| {
                row.child(self.outline_toggle_button(window, cx))
            })
            .when(wide && self.active_tab().is_document(), |row| {
                row.child(chrome_button(
                    "compact-immersion-button",
                    Icon::Immersive,
                    self.tr(Msg::Immersive),
                    false,
                    palette,
                    cx.listener(|app, _: &ClickEvent, window, cx| {
                        app.toggle_immersion(&ToggleImmersion, window, cx);
                    }),
                ))
            })
            .when(wide, |row| {
                row.child(chrome_button(
                    "compact-preferences-button",
                    Icon::Settings,
                    self.tr(Msg::ItemPreferences),
                    false,
                    palette,
                    cx.listener(|app, _: &ClickEvent, window, cx| {
                        app.show_preferences(&ShowPreferences, window, cx);
                    }),
                ))
            })
            .when_some(csd_drag, |row, drag| row.child(drag.flex_none().w(px(30.))))
            .when_some(csd_controls, |row, controls| row.child(controls))
            .child(self.document_tab_divider(palette.border))
    }

    pub(super) fn quick_open_button(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = self.chrome_item_palette(self.palette());
        let label = self.tr(Msg::QuickOpen);
        // The tab strip scrolls in the remaining space. Give it priority
        // on narrow windows and when several documents are open.
        let width = f32::from(window_controls::content_viewport_size(window).width);
        let full = self.compact_interface && quick_open_expanded(width, self.tabs.len());
        let action = cx.listener(|app, _: &(), w, cx| app.quick_open(&QuickOpen, w, cx));
        let button = div()
            .id("writing-quick-open")
            .debug_selector(|| "writing-quick-open".into())
            .role(gpui::Role::Button)
            .aria_label(label)
            .aria_expanded(self.picker.open)
            .on_a11y_action(gpui::AccessibleAction::Click, move |_, w, cx| {
                action(&(), w, cx)
            })
            .h(px(26.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .cursor_pointer()
            .text_color(p.text)
            .hover(move |style| style.bg(p.active_bg).text_color(p.active_text))
            .on_click(cx.listener(|app, _: &ClickEvent, w, cx| app.quick_open(&QuickOpen, w, cx)))
            .child(icon(
                Icon::Search,
                15.,
                if full { p.active_text } else { p.text },
            ));
        if !full {
            return button.w(px(26.)).tooltip(move |_, cx| {
                cx.new(|_| SearchTooltip {
                    label: label.into(),
                    palette: p,
                })
                .into()
            });
        }
        let binding = window
            .bindings_for_action_in(&QuickOpen, &self.focus_handle)
            .first()
            .map(|b| {
                b.keystrokes()
                    .iter()
                    .map(|k| k.display(cx.platform_info().os).to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|key| !key.is_empty());
        button
            .px_2()
            .gap_2()
            .border_1()
            .border_color(p.border)
            .bg(p.surface_bg)
            .w(px(184.))
            .text_size(px(12.))
            .child(div().flex_1().min_w_0().truncate().child(label))
            .when_some(binding, |row, shortcut| {
                row.child(
                    div()
                        .max_w(px(78.))
                        .truncate()
                        .rounded_sm()
                        .bg(p.panel_bg)
                        .px_1()
                        .text_color(p.muted)
                        .text_size(px(11.))
                        .child(shortcut),
                )
            })
    }

    pub(super) fn outline_toggle_button(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let visible = self.outline_panel_visible()
            && self.sidebar_is_open(
                if self.outline_position == OutlinePosition::Right {
                    SidebarPane::RightOutline
                } else {
                    SidebarPane::Left
                },
                window,
            );
        chrome_button(
            "outline-toggle-button",
            Icon::List,
            self.tr(if visible {
                Msg::HideOutlinePane
            } else {
                Msg::ShowOutlinePane
            }),
            visible,
            self.palette(),
            cx.listener(|app, _: &ClickEvent, window, cx| {
                app.toggle_outline(&ToggleOutline, window, cx);
            }),
        )
    }
}

fn chrome_button(
    id: &'static str,
    glyph: Icon,
    label: &'static str,
    active: bool,
    palette: ThemePalette,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    crate::ui::control::button(
        id,
        palette.controls(),
        label,
        markion_ui::State {
            selected: active,
            ..Default::default()
        },
    )
    .debug_selector(move || id.to_string())
    .size(px(markion_ui::TOOL))
    .child(icon(
        glyph,
        16.,
        if active {
            palette.active_text
        } else {
            palette.text
        },
    ))
    .tooltip(move |_, cx| {
        cx.new(|_| SearchTooltip {
            label: label.into(),
            palette,
        })
        .into()
    })
    .on_click(click)
}

#[cfg(not(windows))]
fn set_compact_backdrop(window: &Window, enabled: bool) -> bool {
    window.set_background_appearance(if enabled {
        WindowBackgroundAppearance::Blurred
    } else {
        WindowBackgroundAppearance::Opaque
    });
    enabled
}

#[cfg(windows)]
fn set_compact_backdrop(window: &Window, enabled: bool) -> bool {
    window.set_desktop_acrylic(enabled)
}

fn quick_open_expanded(width: f32, tabs: usize) -> bool {
    width >= 940. + 92. * tabs.saturating_sub(3).min(5) as f32
}

#[test]
fn navigation_collapses_before_squeezing_tabs() {
    assert!(quick_open_expanded(1180., 1));
    assert!(!quick_open_expanded(1180., 12));
    assert!(!quick_open_expanded(720., 1));
}
