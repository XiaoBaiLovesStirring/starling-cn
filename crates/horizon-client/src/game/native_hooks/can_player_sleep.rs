use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server player tries to sleep in the bed whose head is at `pos`
    /// (NeoForge's `CanPlayerSleepEvent`, vanilla's `ServerPlayer.startSleepInBed`).
    /// `problem` is what vanilla found, first problem only: `too_far_away`,
    /// `obstructed`, `not_possible_now` (not night or thunder, the bed rule),
    /// `not_safe` (monsters near), or `None`. A mod may set `None` to let the
    /// player sleep anyway, or one of those names (`other_problem` refuses
    /// without a message) to refuse. The spawn point is set before it fires,
    /// as in vanilla, only when vanilla found no problem. After it,
    /// `native_player_bed_enter` still fires and may cancel. Server-side.
    /// API 393.
    pub(in crate::game) fn native_can_player_sleep(
        &mut self,
        player: u128,
        name: &str,
        pos: [i32; 3],
        problem: &mut Option<String>,
    ) {
        self.fire_can_player_sleep(player, name, pos, problem);
        // JS mods: `starlingOn("can_player_sleep", …)`. The handler's JSON
        // return may set `{"allow":true}` (sleep anyway) or `{"problem":"…"}`
        // (`too_far_away`, `obstructed`, `not_possible_now`, `not_safe`) to
        // refuse; anything else is vanilla's finding.
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"name\":{},\"pos\":[{},{},{}],\"problem\":{}}}",
            js_mods::js_json_str(name),
            pos[0], pos[1], pos[2],
            problem.as_deref().map(js_mods::js_json_str).unwrap_or_else(|| "null".into()),
        );
        if let Some(reply) = js_mods::js_reply("can_player_sleep", payload) {
            if reply.get("allow").and_then(|a| a.as_bool()) == Some(true) {
                *problem = None;
            }
            if let Some(name) = reply.get("problem").and_then(|p| p.as_str()) {
                *problem = Some(name.to_owned());
            }
        }
    }
}
