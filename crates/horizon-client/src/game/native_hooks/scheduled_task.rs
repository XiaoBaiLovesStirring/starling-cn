use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A task a mod scheduled (`schedule_task`) is due: at the start of the server tick it was
    /// due on, after `native_server_tick`'s start phase. `owner` is the scheduling mod's id.
    pub(in crate::game) fn native_scheduled_task(&mut self, id: TaskId, owner: &str, token: u64) {
        self.fire_scheduled_task(id, owner, token);
        // JS mods: `starlingOn("scheduled_task", …)`. Listen-only: the
        // token belongs to the scheduling native mod.
        horizon_mod_js::dispatch(
            "scheduled_task",
            &format!(
                "{{\"id\":{},\"owner\":{},\"token\":{}}}",
                id.0,
                js_mods::js_json_str(owner),
                token,
            ),
        );
    }
}
