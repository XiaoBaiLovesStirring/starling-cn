use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `Mob.checkDespawn` is about to run for mob `entity` (NeoForge's
    /// `MobDespawnEvent`): set `result` to force or forbid the despawn. `kind`
    /// and `pos` are the mob's, given as data because a mob taken out for its
    /// tick does not resolve through its handle (a #29 follow-up).
    pub(in crate::game) fn native_mob_despawn(
        &self,
        dimension: &str,
        mob: MobRef,
        kind: &str,
        pos: [f64; 3],
        result: &mut Despawn,
    ) {
        self.fire_mob_despawn(dimension, mob, kind, pos, result);
        // JS mods: `starlingOn("mob_despawn", …)`. The handler's JSON return
        // may set `{"despawn":"allow"}` (despawn now) or
        // `{"despawn":"deny"}` (stay); anything else is vanilla's.
        if *result == Despawn::Default {
            let payload = format!(
                "{{\"dimension\":{},\"kind\":{},\"pos\":[{},{},{}]}}",
                js_mods::js_json_str(dimension),
                js_mods::js_json_str(kind),
                pos[0], pos[1], pos[2],
            );
            if let Some(reply) = js_mods::js_reply("mob_despawn", payload)
                && let Some(despawn) = reply.get("despawn").and_then(|d| d.as_str())
            {
                match despawn {
                    "allow" => *result = Despawn::Allow,
                    "deny" => *result = Despawn::Deny,
                    _ => {}
                }
            }
        }
    }
}
