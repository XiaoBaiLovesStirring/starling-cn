use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server entity is about to be teleported by `/tp` or `/teleport`
    /// (NeoForge's `EntityTeleportEvent.TeleportCommand`, in
    /// `TeleportCommand.performTeleport`, once per teleported entity):
    /// `dimension` is the level it arrives in, `entity` its network id,
    /// `from` its feet now and `to` where the command sends it. A mod may
    /// move `to` (a value that is not a number is ignored). Canceling leaves
    /// the entity where it is; the command still reports success.
    /// `native_entity_teleport` and `native_player_teleported` hear it after.
    pub(in crate::game) fn native_teleport_command(
        &mut self,
        dimension: &str,
        entity: u32,
        from: [f64; 3],
        to: &mut [f64; 3],
        cancel: &mut bool,
    ) {
        self.fire_teleport_command(dimension, entity, from, to, cancel);
        // JS mods: `starlingOn("teleport_command", …)`. The handler's JSON
        // return may set `{"cancel":true}` (the entity stays), or a
        // `{"new_x":n}`, `{"new_y":n}`, `{"new_z":n}` to move `to`.
        let payload = format!(
            "{{\"dimension\":{},\"entity\":{},\"from\":[{},{},{}],\"to\":[{},{},{}]}}",
            js_mods::js_json_str(dimension),
            entity,
            from[0], from[1], from[2],
            to[0], to[1], to[2],
        );
        if let Some(reply) = js_mods::js_reply("teleport_command", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(new) = reply.get("new_x").and_then(|v| v.as_f64()) {
                to[0] = new;
            }
            if let Some(new) = reply.get("new_y").and_then(|v| v.as_f64()) {
                to[1] = new;
            }
            if let Some(new) = reply.get("new_z").and_then(|v| v.as_f64()) {
                to[2] = new;
            }
        }
    }
}
