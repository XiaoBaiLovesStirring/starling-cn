use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// NeoForge's `SweepAttackEvent`: a player's damaging melee hit on a
    /// `target` (`minecraft:zombie`, `minecraft:oak_boat`) is about to sweep or
    /// not, after `native_critical_hit`. `vanilla_sweep` is `Player.isSweepAttack`
    /// (a charged, grounded, not critical sword hit below the speed limit);
    /// `sweeping` starts as it and may force or stop the sweep; `canceled` skips
    /// the later mods and keeps `sweeping` as it is (a mod doing its own sweep
    /// cancels with `sweeping` false). A critical hit that sweeps has both
    /// sounds. Fires on the Game that runs the attack, and on the attacking
    /// client, which only asks.
    pub(in crate::game) fn native_sweep_attack(
        &mut self,
        target: &str,
        vanilla_sweep: bool,
        sweeping: &mut bool,
        canceled: &mut bool,
    ) {
        self.fire_sweep_attack(target, vanilla_sweep, sweeping, canceled);
        // JS mods: `starlingOn("sweep_attack", …)`. The handler's JSON return
        // may set `{"sweeping":true|false}` to force or stop the sweep, or
        // `{"cancel":true}` to leave vanilla's as it is.
        if !*canceled {
            let payload = format!(
                "{{\"target\":{},\"vanilla_sweep\":{},\"sweeping\":{}}}",
                js_mods::js_json_str(target),
                vanilla_sweep,
                sweeping,
            );
            if let Some(reply) = js_mods::js_reply("sweep_attack", payload) {
                if let Some(value) = reply.get("sweeping").and_then(|s| s.as_bool()) {
                    *sweeping = value;
                }
                if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                    *canceled = true;
                }
            }
        }
    }
}
