use std::default::Default;

use x11rb::protocol::{Event, xproto};
use xim::{AHashMap, AttributeName, Client, ClientError, ClientHandler, InputStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XimSpot {
    pub x: i16,
    pub y: i16,
}

impl From<xim::Point> for XimSpot {
    fn from(point: xim::Point) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<XimSpot> for xim::Point {
    fn from(spot: XimSpot) -> Self {
        Self {
            x: spot.x,
            y: spot.y,
        }
    }
}

pub trait XimOperations {
    fn xim_open(&mut self, locale: &str) -> Result<(), ClientError>;
    fn xim_get_im_values(
        &mut self,
        input_method_id: u16,
        names: &[AttributeName],
    ) -> Result<(), ClientError>;
    fn xim_create_ic(
        &mut self,
        input_method_id: u16,
        window: xproto::Window,
        spot: Option<XimSpot>,
    ) -> Result<(), ClientError>;
    fn xim_set_spot(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
        spot: XimSpot,
    ) -> Result<(), ClientError>;
    fn xim_set_focus(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError>;
    fn xim_unset_focus(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError>;
    fn xim_reset_ic(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError>;
    fn xim_destroy_ic(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError>;
    fn xim_disconnect(&mut self) -> Result<(), ClientError>;
}

impl<C: Client> XimOperations for C {
    fn xim_open(&mut self, locale: &str) -> Result<(), ClientError> {
        self.open(locale)
    }

    fn xim_get_im_values(
        &mut self,
        input_method_id: u16,
        names: &[AttributeName],
    ) -> Result<(), ClientError> {
        self.get_im_values(input_method_id, names)
    }

    fn xim_create_ic(
        &mut self,
        input_method_id: u16,
        window: xproto::Window,
        spot: Option<XimSpot>,
    ) -> Result<(), ClientError> {
        let mut builder = self
            .build_ic_attributes()
            .push(AttributeName::InputStyle, InputStyle::PREEDIT_CALLBACKS)
            .push(AttributeName::ClientWindow, window)
            .push(AttributeName::FocusWindow, window);
        if let Some(spot) = spot {
            builder = builder.nested_list(AttributeName::PreeditAttributes, |b| {
                b.push(AttributeName::SpotLocation, xim::Point::from(spot));
            });
        }
        let attributes = builder.build();
        self.create_ic(input_method_id, attributes)
    }

    fn xim_set_spot(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
        spot: XimSpot,
    ) -> Result<(), ClientError> {
        let attributes = self
            .build_ic_attributes()
            .nested_list(AttributeName::PreeditAttributes, |b| {
                b.push(AttributeName::SpotLocation, xim::Point::from(spot));
            })
            .build();
        self.set_ic_values(input_method_id, input_context_id, attributes)
    }

    fn xim_set_focus(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.set_focus(input_method_id, input_context_id)
    }

    fn xim_unset_focus(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.unset_focus(input_method_id, input_context_id)
    }

    fn xim_reset_ic(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.reset_ic(input_method_id, input_context_id)
    }

    fn xim_destroy_ic(
        &mut self,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.destroy_ic(input_method_id, input_context_id)
    }

    fn xim_disconnect(&mut self) -> Result<(), ClientError> {
        self.disconnect()
    }
}

pub enum XimCallbackEvent {
    XimXEvent(x11rb::protocol::Event),
    XimPreeditEvent(xproto::Window, String),
    XimCommitEvent(xproto::Window, String),
}

pub struct XimHandler {
    pub im_id: u16,
    pub ic_id: u16,
    pub im_ready: bool,
    pub connected: bool,
    pub window: xproto::Window,
    pub ic_window: Option<xproto::Window>,
    pub creating_window: Option<xproto::Window>,
    pub discard_creating_ic: bool,
    pub focused: bool,
    pub desired_focus_window: Option<xproto::Window>,
    pub desired_spot: Option<XimSpot>,
    pub last_sent_spot: Option<XimSpot>,
    pub last_callback_event: Option<XimCallbackEvent>,
}

impl XimHandler {
    pub fn new() -> Self {
        Self {
            im_id: Default::default(),
            ic_id: Default::default(),
            im_ready: false,
            connected: false,
            window: Default::default(),
            ic_window: None,
            creating_window: None,
            discard_creating_ic: false,
            focused: false,
            desired_focus_window: None,
            desired_spot: None,
            last_sent_spot: None,
            last_callback_event: None,
        }
    }

    pub fn is_ready_for_window(&self, window: xproto::Window) -> bool {
        self.connected && self.ic_window == Some(window)
    }

    fn send_spot<C: XimOperations>(
        &mut self,
        client: &mut C,
        spot: XimSpot,
    ) -> Result<(), ClientError> {
        self.last_sent_spot = Some(spot);
        client.xim_set_spot(self.im_id, self.ic_id, spot)
    }

    fn start_create_ic<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
    ) -> Result<(), ClientError> {
        self.creating_window = Some(window);
        self.discard_creating_ic = false;
        self.last_sent_spot = self.desired_spot;
        client.xim_create_ic(self.im_id, window, self.desired_spot)
    }

    fn destroy_active_ic<C: XimOperations>(
        &mut self,
        client: &mut C,
        reset_before_destroy: bool,
    ) -> Result<(), ClientError> {
        if !self.connected {
            return Ok(());
        }
        let im_id = self.im_id;
        let ic_id = self.ic_id;
        let was_focused = self.focused;
        self.connected = false;
        self.ic_id = 0;
        self.ic_window = None;
        self.focused = false;
        self.last_sent_spot = None;

        if reset_before_destroy && was_focused {
            let _ = client.xim_reset_ic(im_id, ic_id);
        }
        if was_focused {
            let _ = client.xim_unset_focus(im_id, ic_id);
        }
        client.xim_destroy_ic(im_id, ic_id)
    }

    pub fn focus_window<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
        spot: Option<impl Into<XimSpot>>,
    ) -> Result<(), ClientError> {
        let spot = spot.map(Into::into);
        self.window = window;
        self.desired_focus_window = Some(window);
        if spot.is_some() {
            self.desired_spot = spot;
        }
        if !self.im_ready {
            return Ok(());
        }

        if self.connected && self.ic_window == Some(window) {
            if let Some(spot) = spot.or(self.desired_spot) {
                let _ = self.send_spot(client, spot);
            }
            if !self.focused {
                self.focused = true;
                client.xim_set_focus(self.im_id, self.ic_id)?;
            }
            return Ok(());
        }

        if self.connected {
            self.destroy_active_ic(client, true)?;
        }

        if self.creating_window == Some(window) {
            self.discard_creating_ic = false;
            return Ok(());
        }

        if self.creating_window.is_some() {
            return Ok(());
        }

        self.start_create_ic(client, window)
    }

    pub fn unfocus_window<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
    ) -> Result<(), ClientError> {
        if self.desired_focus_window == Some(window) {
            self.desired_focus_window = None;
        }
        if self.connected && self.ic_window == Some(window) {
            // Reset while the IC still holds focus so servers such as Fcitx5
            // do not ignore the reset request.
            let reset_result = client.xim_reset_ic(self.im_id, self.ic_id);
            let unset_result = if self.focused {
                self.focused = false;
                client.xim_unset_focus(self.im_id, self.ic_id)
            } else {
                Ok(())
            };
            reset_result?;
            unset_result?;
        }
        Ok(())
    }

    pub fn reset_active_ic<C: XimOperations>(&mut self, client: &mut C) -> Result<(), ClientError> {
        if self.connected {
            client.xim_reset_ic(self.im_id, self.ic_id)?;
        }
        Ok(())
    }

    pub fn update_spot<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
        spot: impl Into<XimSpot>,
    ) -> Result<(), ClientError> {
        let spot = spot.into();
        if self.desired_focus_window == Some(window) || self.ic_window == Some(window) {
            self.desired_spot = Some(spot);
        }
        if self.connected && self.ic_window == Some(window) {
            self.send_spot(client, spot)?;
        }
        Ok(())
    }

    pub fn ensure_focused<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
    ) -> Result<(), ClientError> {
        if self.connected && self.ic_window == Some(window) && !self.focused {
            self.focused = true;
            client.xim_set_focus(self.im_id, self.ic_id)?;
        }
        Ok(())
    }

    pub fn drop_window<C: XimOperations>(
        &mut self,
        client: &mut C,
        window: xproto::Window,
    ) -> Result<(), ClientError> {
        if self.desired_focus_window == Some(window) {
            self.desired_focus_window = None;
        }
        if self.creating_window == Some(window) {
            self.discard_creating_ic = true;
        }
        if self.connected && self.ic_window == Some(window) {
            self.destroy_active_ic(client, false)?;
        }
        Ok(())
    }

    fn on_connect<C: XimOperations>(&mut self, client: &mut C) -> Result<(), ClientError> {
        client.xim_open("C")
    }

    fn on_open<C: XimOperations>(
        &mut self,
        client: &mut C,
        input_method_id: u16,
    ) -> Result<(), ClientError> {
        self.im_id = input_method_id;
        client.xim_get_im_values(input_method_id, &[AttributeName::QueryInputStyle])
    }

    fn on_get_im_values<C: XimOperations>(
        &mut self,
        client: &mut C,
        input_method_id: u16,
    ) -> Result<(), ClientError> {
        self.im_id = input_method_id;
        self.im_ready = true;

        // Defer IC creation until a real X11 window has focus so we never create
        // an unnamed placeholder IC bound to window 0.
        if let Some(window) = self.desired_focus_window
            && self.creating_window.is_none()
            && !self.connected
        {
            self.start_create_ic(client, window)?;
        }
        Ok(())
    }

    fn on_create_ic<C: XimOperations>(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        let created_window = self.creating_window.take();
        let discard = std::mem::take(&mut self.discard_creating_ic);

        let Some(created_window) = created_window else {
            return client.xim_destroy_ic(input_method_id, input_context_id);
        };

        if discard
            || (self.desired_focus_window.is_some()
                && self.desired_focus_window != Some(created_window))
        {
            client.xim_destroy_ic(input_method_id, input_context_id)?;
            if let Some(next_window) = self.desired_focus_window {
                self.start_create_ic(client, next_window)?;
            }
            return Ok(());
        }

        self.im_id = input_method_id;
        self.ic_id = input_context_id;
        self.ic_window = Some(created_window);
        self.window = created_window;
        self.connected = true;

        if self.desired_focus_window == Some(created_window) {
            if let Some(spot) = self.desired_spot
                && Some(spot) != self.last_sent_spot
            {
                let _ = self.send_spot(client, spot);
            }
            self.focused = true;
            client.xim_set_focus(input_method_id, input_context_id)?;
        } else {
            self.focused = false;
        }
        Ok(())
    }

    fn on_close<C: XimOperations>(&mut self, client: &mut C) -> Result<(), ClientError> {
        self.im_ready = false;
        self.connected = false;
        self.focused = false;
        self.ic_id = 0;
        self.ic_window = None;
        self.creating_window = None;
        self.discard_creating_ic = false;
        client.xim_disconnect()
    }
}

impl<C: Client<XEvent = xproto::KeyPressEvent>> ClientHandler<C> for XimHandler {
    fn handle_connect(&mut self, client: &mut C) -> Result<(), ClientError> {
        self.on_connect(client)
    }

    fn handle_open(&mut self, client: &mut C, input_method_id: u16) -> Result<(), ClientError> {
        self.on_open(client, input_method_id)
    }

    fn handle_get_im_values(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        _attributes: AHashMap<AttributeName, Vec<u8>>,
    ) -> Result<(), ClientError> {
        self.on_get_im_values(client, input_method_id)
    }

    fn handle_create_ic(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        self.on_create_ic(client, input_method_id, input_context_id)
    }

    fn handle_commit(
        &mut self,
        _client: &mut C,
        _input_method_id: u16,
        _input_context_id: u16,
        text: &str,
    ) -> Result<(), ClientError> {
        self.last_callback_event = Some(XimCallbackEvent::XimCommitEvent(
            self.ic_window.unwrap_or(self.window),
            String::from(text),
        ));
        Ok(())
    }

    fn handle_forward_event(
        &mut self,
        _client: &mut C,
        _input_method_id: u16,
        _input_context_id: u16,
        _flag: xim::ForwardEventFlag,
        xev: C::XEvent,
    ) -> Result<(), ClientError> {
        match xev.response_type {
            x11rb::protocol::xproto::KEY_PRESS_EVENT => {
                self.last_callback_event = Some(XimCallbackEvent::XimXEvent(Event::KeyPress(xev)));
            }
            x11rb::protocol::xproto::KEY_RELEASE_EVENT => {
                self.last_callback_event =
                    Some(XimCallbackEvent::XimXEvent(Event::KeyRelease(xev)));
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_close(&mut self, client: &mut C, _input_method_id: u16) -> Result<(), ClientError> {
        self.on_close(client)
    }

    fn handle_preedit_draw(
        &mut self,
        _client: &mut C,
        _input_method_id: u16,
        _input_context_id: u16,
        _caret: i32,
        _chg_first: i32,
        _chg_len: i32,
        _status: xim::PreeditDrawStatus,
        preedit_string: &str,
        _feedbacks: Vec<xim::Feedback>,
    ) -> Result<(), ClientError> {
        // XIMReverse: 1, XIMPrimary: 8, XIMTertiary: 32: selected text
        // XIMUnderline: 2, XIMSecondary: 16: underlined text
        // XIMHighlight: 4: normal text
        // XIMVisibleToForward: 64, XIMVisibleToBackward: 128, XIMVisibleCenter: 256: text align position
        // XIMPrimary, XIMHighlight, XIMSecondary, XIMTertiary are not specified,
        // but interchangeable as above
        // Currently there's no way to support these.
        self.last_callback_event = Some(XimCallbackEvent::XimPreeditEvent(
            self.ic_window.unwrap_or(self.window),
            String::from(preedit_string),
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    enum Op {
        Open,
        GetImValues(u16),
        CreateIc {
            im_id: u16,
            window: xproto::Window,
            spot: Option<XimSpot>,
        },
        SetSpot {
            im_id: u16,
            ic_id: u16,
            spot: XimSpot,
        },
        SetFocus(u16, u16),
        UnsetFocus(u16, u16),
        ResetIc(u16, u16),
        DestroyIc(u16, u16),
        Disconnect,
    }

    #[derive(Default)]
    struct FakeXimClient {
        ops: Vec<Op>,
    }

    impl XimOperations for FakeXimClient {
        fn xim_open(&mut self, _locale: &str) -> Result<(), ClientError> {
            self.ops.push(Op::Open);
            Ok(())
        }

        fn xim_get_im_values(
            &mut self,
            input_method_id: u16,
            _names: &[AttributeName],
        ) -> Result<(), ClientError> {
            self.ops.push(Op::GetImValues(input_method_id));
            Ok(())
        }

        fn xim_create_ic(
            &mut self,
            input_method_id: u16,
            window: xproto::Window,
            spot: Option<XimSpot>,
        ) -> Result<(), ClientError> {
            self.ops.push(Op::CreateIc {
                im_id: input_method_id,
                window,
                spot,
            });
            Ok(())
        }

        fn xim_set_spot(
            &mut self,
            input_method_id: u16,
            input_context_id: u16,
            spot: XimSpot,
        ) -> Result<(), ClientError> {
            self.ops.push(Op::SetSpot {
                im_id: input_method_id,
                ic_id: input_context_id,
                spot,
            });
            Ok(())
        }

        fn xim_set_focus(
            &mut self,
            input_method_id: u16,
            input_context_id: u16,
        ) -> Result<(), ClientError> {
            self.ops
                .push(Op::SetFocus(input_method_id, input_context_id));
            Ok(())
        }

        fn xim_unset_focus(
            &mut self,
            input_method_id: u16,
            input_context_id: u16,
        ) -> Result<(), ClientError> {
            self.ops
                .push(Op::UnsetFocus(input_method_id, input_context_id));
            Ok(())
        }

        fn xim_reset_ic(
            &mut self,
            input_method_id: u16,
            input_context_id: u16,
        ) -> Result<(), ClientError> {
            self.ops
                .push(Op::ResetIc(input_method_id, input_context_id));
            Ok(())
        }

        fn xim_destroy_ic(
            &mut self,
            input_method_id: u16,
            input_context_id: u16,
        ) -> Result<(), ClientError> {
            self.ops
                .push(Op::DestroyIc(input_method_id, input_context_id));
            Ok(())
        }

        fn xim_disconnect(&mut self) -> Result<(), ClientError> {
            self.ops.push(Op::Disconnect);
            Ok(())
        }
    }

    fn complete_handshake(handler: &mut XimHandler, client: &mut FakeXimClient, im_id: u16) {
        handler.on_connect(client).unwrap();
        handler.on_open(client, im_id).unwrap();
        handler.on_get_im_values(client, im_id).unwrap();
    }

    #[test]
    fn handshake_before_focus_does_not_create_zero_window_ic() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();

        complete_handshake(&mut handler, &mut client, 1);
        assert!(handler.im_ready);
        assert!(!handler.connected);
        assert_eq!(client.ops, vec![Op::Open, Op::GetImValues(1)]);

        client.ops.clear();
        let spot = XimSpot { x: 40, y: 80 };
        handler.focus_window(&mut client, 0x101, Some(spot)).unwrap();
        assert_eq!(
            client.ops,
            vec![Op::CreateIc {
                im_id: 1,
                window: 0x101,
                spot: Some(spot),
            }]
        );

        // Duplicate FocusIn while CreateIc is in-flight does not issue a second CreateIc.
        client.ops.clear();
        handler.focus_window(&mut client, 0x101, Some(spot)).unwrap();
        assert!(client.ops.is_empty());

        handler.on_create_ic(&mut client, 1, 7).unwrap();
        assert!(handler.is_ready_for_window(0x101));
        assert!(handler.focused);
        assert_eq!(client.ops, vec![Op::SetFocus(1, 7)]);
    }

    #[test]
    fn focus_before_handshake_creates_and_focuses_once_ready() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();

        let initial = XimSpot { x: 10, y: 20 };
        handler
            .focus_window(&mut client, 0x202, Some(initial))
            .unwrap();
        assert!(client.ops.is_empty());

        complete_handshake(&mut handler, &mut client, 3);
        assert_eq!(
            client.ops,
            vec![
                Op::Open,
                Op::GetImValues(3),
                Op::CreateIc {
                    im_id: 3,
                    window: 0x202,
                    spot: Some(initial),
                },
            ]
        );

        client.ops.clear();
        let moved = XimSpot { x: 55, y: 90 };
        handler.update_spot(&mut client, 0x202, moved).unwrap();
        assert!(client.ops.is_empty());

        handler.on_create_ic(&mut client, 3, 9).unwrap();
        assert_eq!(
            client.ops,
            vec![
                Op::SetSpot {
                    im_id: 3,
                    ic_id: 9,
                    spot: moved,
                },
                Op::SetFocus(3, 9),
            ]
        );
    }

    #[test]
    fn repeated_focus_cycles_reuse_single_ic_and_sync_focus() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();
        complete_handshake(&mut handler, &mut client, 1);
        handler
            .focus_window(&mut client, 0x301, Some(XimSpot { x: 12, y: 24 }))
            .unwrap();
        handler.on_create_ic(&mut client, 1, 4).unwrap();
        client.ops.clear();

        for i in 0..5 {
            handler.unfocus_window(&mut client, 0x301).unwrap();
            assert!(!handler.focused);
            assert!(handler.connected);

            let spot = XimSpot { x: 20 + i, y: 40 };
            handler.focus_window(&mut client, 0x301, Some(spot)).unwrap();
            assert!(handler.focused);
        }

        let create_count = client
            .ops
            .iter()
            .filter(|op| matches!(op, Op::CreateIc { .. }))
            .count();
        assert_eq!(create_count, 0);

        for (i, chunk) in client.ops.chunks(4).enumerate() {
            assert_eq!(
                chunk,
                [
                    Op::ResetIc(1, 4),
                    Op::UnsetFocus(1, 4),
                    Op::SetSpot {
                        im_id: 1,
                        ic_id: 4,
                        spot: XimSpot {
                            x: 20 + i as i16,
                            y: 40,
                        },
                    },
                    Op::SetFocus(1, 4),
                ]
            );
        }
    }

    #[test]
    fn switching_to_another_window_and_dropping_destroy_prior_ic() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();
        complete_handshake(&mut handler, &mut client, 2);

        handler
            .focus_window(&mut client, 0x401, None::<XimSpot>)
            .unwrap();
        handler.on_create_ic(&mut client, 2, 11).unwrap();
        client.ops.clear();

        // Focus moves directly to a second window in the same process.
        let w2_spot = XimSpot { x: 5, y: 15 };
        handler
            .focus_window(&mut client, 0x402, Some(w2_spot))
            .unwrap();
        assert_eq!(
            client.ops,
            vec![
                Op::ResetIc(2, 11),
                Op::UnsetFocus(2, 11),
                Op::DestroyIc(2, 11),
                Op::CreateIc {
                    im_id: 2,
                    window: 0x402,
                    spot: Some(w2_spot),
                },
            ]
        );

        // Late FocusOut for the old window must not disturb the new window.
        client.ops.clear();
        handler.unfocus_window(&mut client, 0x401).unwrap();
        assert!(client.ops.is_empty());

        handler.on_create_ic(&mut client, 2, 12).unwrap();
        assert_eq!(client.ops, vec![Op::SetFocus(2, 12)]);
        assert!(handler.is_ready_for_window(0x402));

        // Dropping the focused window unfocuses and destroys its IC.
        client.ops.clear();
        handler.drop_window(&mut client, 0x402).unwrap();
        assert_eq!(client.ops, vec![Op::UnsetFocus(2, 12), Op::DestroyIc(2, 12)]);
        assert!(!handler.connected);
        assert!(!handler.focused);
    }

    #[test]
    fn dropping_window_while_create_in_flight_destroys_reply_ic() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();
        complete_handshake(&mut handler, &mut client, 1);

        handler
            .focus_window(&mut client, 0x501, None::<XimSpot>)
            .unwrap();
        handler.drop_window(&mut client, 0x501).unwrap();
        client.ops.clear();

        handler.on_create_ic(&mut client, 1, 15).unwrap();
        assert_eq!(client.ops, vec![Op::DestroyIc(1, 15)]);
        assert!(!handler.connected);
        assert!(!handler.focused);
    }

    #[test]
    fn unfocus_while_create_in_flight_keeps_ic_unfocused_for_reuse() {
        let mut client = FakeXimClient::default();
        let mut handler = XimHandler::new();
        complete_handshake(&mut handler, &mut client, 1);

        handler
            .focus_window(&mut client, 0x601, None::<XimSpot>)
            .unwrap();
        handler.unfocus_window(&mut client, 0x601).unwrap();
        client.ops.clear();

        handler.on_create_ic(&mut client, 1, 16).unwrap();
        assert!(client.ops.is_empty());
        assert!(handler.is_ready_for_window(0x601));
        assert!(!handler.focused);
    }
}
