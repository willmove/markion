//! Presentation values only. The host supplies its own color type, localized
//! labels and stable keys. Neither the window nor the document is accessible here.
#![forbid(unsafe_code)]

pub mod menu;

pub const SPACE: f32 = 4.;
pub const ICON: f32 = 16.;
pub const MIN_TARGET: f32 = 24.;
pub const TOOL: f32 = 30.;
pub const ROW: f32 = 32.;
pub const BAR: f32 = 40.;
pub const STATUS: f32 = 26.;
pub const RADIUS: f32 = 6.;
pub const LABEL: f32 = 13.;
pub const CAPTION: f32 = 12.;

#[derive(Clone, Copy, Debug)]
pub struct Palette<C> {
    pub surface: C,
    pub hover: C,
    pub pressed: C,
    pub text: C,
    pub disabled: C,
    pub accent: C,
    pub selection: C,
    pub focus: C,
    pub danger: C,
    pub edge: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    #[default]
    Surface,
    Popup,
    Dialog,
}

impl Layer {
    pub fn motion_ms(self, reduced: Option<bool>) -> u32 {
        if reduced != Some(false) {
            return 0;
        }
        match self {
            Self::Surface => 0,
            Self::Popup => 80,
            Self::Dialog => 120,
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub disabled: bool,
    pub selected: bool,
    pub focused: bool,
    pub destructive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style<C> {
    pub fill: C,
    pub text: C,
    pub ring: Option<C>,
    pub checked: bool,
}

impl State {
    pub fn style<C: Copy>(self, p: &Palette<C>, hover: bool, pressed: bool) -> Style<C> {
        let fill = if self.disabled {
            p.surface
        } else if pressed {
            p.pressed
        } else if self.selected || self.focused {
            p.selection
        } else if hover {
            p.hover
        } else {
            p.surface
        };
        let text = if self.disabled {
            p.disabled
        } else if self.destructive {
            p.danger
        } else if self.selected || self.focused {
            p.accent
        } else {
            p.text
        };
        Style {
            fill,
            text,
            ring: self.focused.then_some(p.focus),
            checked: self.selected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_matrix() {
        let p = Palette {
            surface: 0,
            hover: 1,
            pressed: 2,
            text: 3,
            disabled: 4,
            accent: 5,
            selection: 6,
            focus: 7,
            danger: 8,
            edge: 9,
        };
        for (s, h, d, fill, text, ring, checked) in [
            (State::default(), true, false, 1, 3, None, false),
            (State::default(), true, true, 2, 3, None, false),
            (
                State {
                    disabled: true,
                    destructive: true,
                    ..State::default()
                },
                true,
                true,
                0,
                4,
                None,
                false,
            ),
            (
                State {
                    selected: true,
                    focused: true,
                    ..State::default()
                },
                true,
                false,
                6,
                5,
                Some(7),
                true,
            ),
            (
                State {
                    destructive: true,
                    focused: true,
                    ..State::default()
                },
                false,
                false,
                6,
                8,
                Some(7),
                false,
            ),
        ] {
            assert_eq!(
                s.style(&p, h, d),
                Style {
                    fill,
                    text,
                    ring,
                    checked
                }
            );
        }
        for layer in [Layer::Surface, Layer::Popup, Layer::Dialog] {
            assert_eq!(layer.motion_ms(None), 0);
            assert_eq!(layer.motion_ms(Some(true)), 0);
        }
        assert_eq!(Layer::Surface.motion_ms(Some(false)), 0);
    }
}
