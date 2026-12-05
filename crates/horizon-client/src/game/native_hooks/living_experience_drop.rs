use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A dying mob or player `entity` of `kind` is about to drop `original`
    /// points of experience; the vanilla conditions have been checked.
    /// `attacking_player` is the player who last hurt it, if any. Change
    /// `amount` (0 or less drops nothing), or set `cancel` to drop none. A
    /// sculk catalyst that takes the experience does not call this.
    /// Server-side.
    pub(in crate::game) fn native_living_experience_drop(
        &mut self,
        entity: u32,
        kind: &str,
        attacking_player: Option<u128>,
        original: i32,
        amount: &mut i32,
        cancel: &mut bool,
    ) {
        self.fire_living_experience_drop(entity, kind, attacking_player, original, amount, cancel);
        // JS mods: `starlingOn("living_experience_drop", …)`. The handler's
        // JSON return may set `{"new_amount":n}` (0 or less drops nothing)
        // or `{"cancel":true}` (also none).
        if !*cancel {
            let payload = format!(
                "{{\"entity\":{},\"kind\":{},\"original\":{},\"amount\":{}}}",
                entity,
                js_mods::js_json_str(kind),
                original,
                amount,
            );
            if let Some(reply) = js_mods::js_reply("living_experience_drop", payload) {
                if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                    *cancel = true;
                }
                if let Some(new_amount) = reply.get("new_amount").and_then(|a| a.as_i64()) {
                    *amount = new_amount.max(0) as i32;
                }
            }
        }
    }
}
