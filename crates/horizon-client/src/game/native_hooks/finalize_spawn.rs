use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `FinalizeSpawnEvent`: the mob of type `kind` at `pos` is about to be
    /// finalized (`Mob.finalizeSpawn`) for `reason`. `cancel` skips the
    /// finalization (the mob still spawns, uninitialised); `spawn_cancelled`
    /// stops the spawn. `difficulty` is what finalization will read; `mob` is
    /// the lent mob, changed through `edits`, and `group` the pack's group
    /// data finalization reads. Server-side.
    pub(in crate::game) fn native_finalize_spawn(
        &self,
        call: mod_api::__private::FinalizeSpawnCall<'_>,
    ) {
        // JS mods: `starlingOn("finalize_spawn", …)`, listen only: the
        // finalization edits go through the typed `edits`, which JSON cannot
        // carry.
        let payload = format!(
            "{{\"dimension\":{},\"kind\":{},\"reason\":{},\"pos\":[{},{},{}]}}",
            js_mods::js_json_str(call.dimension),
            js_mods::js_json_str(call.kind),
            js_mods::js_json_str(super::mob_spawn_checks::spawn_reason(call.reason)),
            call.pos[0],
            call.pos[1],
            call.pos[2],
        );
        self.fire_finalize_spawn(call);
        js_mods::js_reply("finalize_spawn", payload);
    }
}
