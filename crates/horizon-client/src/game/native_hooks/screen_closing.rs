use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The `screen` that was open is being replaced (`ScreenEvent.Closing`), after `native_screen_opening` let it.
    pub(in crate::game) fn native_screen_closing(&self, screen: &ScreenView<'_>) {
        self.fire_screen_closing(screen);
        // JS mods: `starlingOn("screen_closing", …)`. Listen only; the
        // payload is the screen's identifier.
        let payload = format!("{{\"screen\":{}}}", js_mods::js_json_str(&screen.id));
        js_mods::js_reply("screen_closing", payload);
    }
}
