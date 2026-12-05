use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The HUD (not drawn under F1), after the minimap (`RenderGuiEvent.Post`):
    /// place a box with `corners.place` (boxes stack away from their edge) and
    /// draw it with `native_fill` and `native_text`. Skip a corner
    /// `native_corner_shown` says is taken.
    pub(in crate::game) fn native_render_gui_post(
        &self,
        draw: &mut HudBatch,
        corners: &mut Corners,
    ) {
        self.fire_render_gui_post(draw, corners);
        // JS mods: hear the HUD (`starlingOn("render_hud", …)`), then draw the
        // registered HUI documents over it — the JS mods' HUD overlay, always
        // on (their screens draw the same documents again, on top of theirs).
        horizon_mod_js::dispatch("render_hud", "{}");
        self.js_hui_draw(draw);
    }
}
