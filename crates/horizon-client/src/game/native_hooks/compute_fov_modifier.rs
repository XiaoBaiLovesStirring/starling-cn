use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Player FOV scale, after vanilla effects and before zoom and easing.
    /// Invalid values or values outside 0.01..=10 revert to base. API 362.
    pub(in crate::game) fn native_compute_fov_modifier(
        &self,
        player: &mod_api::client::camera::FovPlayer,
        base: f32,
        modifier: &mut f32,
    ) {
        self.fire_compute_fov_modifier(player, base, modifier);
        // JS mods: `starlingOn("compute_fov_modifier", …)`. The handler's
        // JSON return may set `{"new_fov":n}`; anything outside 0.01..=10
        // or a non-number reverts to base.
        let payload = format!("{{\"base\":{base},\"modifier\":{modifier}}}");
        if let Some(reply) = js_mods::js_reply("compute_fov_modifier", payload)
            && let Some(new) = reply.get("new_fov").and_then(|f| f.as_f64())
        {
            *modifier = new as f32;
        }
    }
}
