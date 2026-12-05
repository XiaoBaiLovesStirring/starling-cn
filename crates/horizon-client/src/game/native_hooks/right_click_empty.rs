use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The local player right-clicks empty space with an empty `hand`.
    /// Client-side only; the server does not receive this event.
    pub(in crate::game) fn native_right_click_empty(&mut self, hand: Hand) {
        self.fire_right_click_empty(hand);
        // JS mods: `starlingOn("right_click_empty", …)`. Listen-only.
        horizon_mod_js::dispatch(
            "right_click_empty",
            &format!("{{\"hand\":{}}}", js_mods::js_json_str(&format!("{:?}", hand))),
        );
    }
}
