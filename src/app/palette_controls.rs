//! Shared native popup styling for completion and block context controls.
use super::root_view::SearchTooltip;
use super::*;

pub(super) fn panel(palette: ThemePalette, id: &'static str) -> Stateful<Div> {
    crate::ui::control::popup(palette.controls())
        .id(id)
        .debug_selector(move || id.to_string())
        .w(px(248.))
        .p_2()
        .gap_2()
}

pub(super) fn button(
    palette: ThemePalette,
    id: &'static str,
    selected: bool,
    enabled: bool,
    destructive: bool,
    label: SharedString,
) -> Stateful<Div> {
    crate::ui::control::button(
        id,
        palette.controls(),
        label.clone(),
        markion_ui::State {
            disabled: !enabled,
            selected,
            destructive,
            ..Default::default()
        },
    )
    .debug_selector(move || id.to_string())
    .tooltip(move |_, cx| {
        cx.new(|_| SearchTooltip {
            palette,
            label: label.clone(),
        })
        .into()
    })
    .text_size(px(15.))
}
