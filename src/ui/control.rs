//! Stateless controls. The caller binds events and owns focus and action lifetimes.
use gpui::{Div, Rgba, Role, SharedString, div, prelude::*, px};
use markion_ui::{LABEL, Palette, RADIUS, ROW, SPACE, State, TOOL};

pub type Colors = Palette<Rgba>;

/// An accessible name is mandatory even when the only child is a glyph.
pub fn button(
    id: impl Into<gpui::ElementId>,
    colors: Colors,
    name: impl Into<SharedString>,
    state: State,
) -> gpui::Stateful<Div> {
    let style = state.style(&colors, false, false);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .aria_selected(style.checked)
        .flex_none()
        .h(px(TOOL))
        .min_w(px(TOOL))
        .rounded(px(RADIUS))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(SPACE))
        .text_size(px(LABEL))
        .text_color(style.text)
        .when(state.selected || state.focused, |v| v.bg(style.fill))
        .when_some(style.ring, |v, ring| v.border_1().border_color(ring))
        .when(!state.disabled, |v| {
            v.cursor_pointer()
                .hover(move |s| s.bg(state.style(&colors, true, false).fill))
        })
}

pub fn menu_row(
    id: impl Into<gpui::ElementId>,
    colors: Colors,
    label: SharedString,
    state: State,
) -> gpui::Stateful<Div> {
    let style = state.style(&colors, false, false);
    div()
        .id(id)
        .role(Role::MenuItem)
        .aria_label(label)
        .aria_selected(state.selected)
        .flex_none()
        .w_full()
        .h(px(ROW))
        .px(px(SPACE * 2.))
        .gap(px(SPACE * 2.))
        .flex()
        .items_center()
        .rounded(px(RADIUS))
        .text_size(px(LABEL))
        .text_color(style.text)
        .border_1()
        .border_color(style.ring.unwrap_or(colors.surface))
        .when(state.selected || state.focused, |v| v.bg(style.fill))
        .when(!state.disabled, |v| {
            v.cursor_pointer()
                .hover(move |s| s.bg(state.style(&colors, true, false).fill))
        })
}

pub fn shortcut(colors: Colors, text: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .text_size(px(markion_ui::CAPTION))
        .text_color(colors.disabled)
        .child(text.into())
}

pub fn popup(colors: Colors) -> Div {
    div()
        .occlude()
        .flex()
        .flex_col()
        .bg(colors.surface)
        .text_color(colors.text)
        .border_1()
        .border_color(colors.edge)
        .rounded_lg()
        .shadow_lg()
}

pub fn setting_row(colors: Colors, label: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_1()
        .py_1()
        .text_size(px(LABEL))
        .child(div().min_w_0().text_color(colors.text).child(label.into()))
}

pub fn input_frame(colors: Colors, active: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .rounded(px(RADIUS))
        .border_1()
        .border_color(if active { colors.focus } else { colors.edge })
        .bg(colors.surface)
}

#[cfg(test)]
pub(crate) fn samples(colors: Colors, name: &'static str) -> Div {
    let mut panel = popup(colors);
    for (index, state) in [
        State::default(),
        State {
            selected: true,
            focused: true,
            ..State::default()
        },
        State {
            destructive: true,
            ..State::default()
        },
        State {
            disabled: true,
            ..State::default()
        },
    ]
    .into_iter()
    .enumerate()
    {
        panel = panel
            .child(button(("button", index), colors, name, state).child(name))
            .child(
                menu_row(("menu", index), colors, name.into(), state)
                    .child(name)
                    .child(shortcut(colors, "Ctrl+C")),
            );
    }
    panel
}
