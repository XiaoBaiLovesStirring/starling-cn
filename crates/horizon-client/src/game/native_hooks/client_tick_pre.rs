use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Once a client tick, before the window's tick runs (`ClientTickEvent.Pre`).
    pub(in crate::game) fn native_client_tick_pre(&mut self) {
        self.fire_client_tick_pre();
        // JS mods: drain the `starling.*` actions queued since last tick —
        // `openScreen`/`closeScreen` open and close the JS mods' own screen
        // here, where a screen may open.
        for command in horizon_mod_js::drain_commands() {
            match command {
                horizon_mod_js::Command::OpenScreen => {
                    self.mod_screen_open("js");
                }
                horizon_mod_js::Command::CloseScreen => {
                    self.mod_screen_close("js");
                }
            }
        }
    }
}
