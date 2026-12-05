use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `EnderManAngerEvent`: `player` stares at enderman `enderman`
    /// (`Enderman.isBeingStaredBy` passed). Set `cancel` and the stare
    /// doesn't count: no anger, no freezing in place, no teleport closer.
    pub(in crate::game) fn native_enderman_anger(
        &self,
        enderman: EntityRef,
        player: PlayerRef,
        cancel: &mut bool,
    ) {
        self.fire_enderman_anger(enderman, player, cancel);
        // JS mods: `starlingOn("enderman_anger", …)`. The handler's JSON
        // return may set `{"cancel":true}`: the stare doesn't count.
        if !*cancel {
            let payload = format!(
                "{{\"enderman\":{},\"player\":{}}}",
                enderman.id(),
                player.entity().id(),
            );
            if let Some(reply) = js_mods::js_reply("enderman_anger", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *cancel = true;
            }
        }
    }
}
