use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A mob or a player is about to change the block at `pos`: a landing's
    /// trampling (farmland to dirt, a turtle egg breaking), before its
    /// neighbour updates and events. `player` is the player whose landing it
    /// was, `entity` and `kind` the mob for a mob's landing (`None` and the
    /// player's type here). `from` and `to` are engine states; dispatch lifts both to owned API values. Set `cancel`
    /// and the block stays as it was and nothing the change would have caused
    /// happens, as Bukkit's `EntityChangeBlockEvent` (@API:entity_change_block_pre@).
    pub(in crate::game) fn native_entity_change_block_pre(
        &mut self,
        call: super::fire::EntityChangeBlockPreCall<'_>,
    ) {
        // JS mods: `starlingOn("entity_change_block_pre", …)`. The handler's
        // JSON return may set `{"cancel":true}`: the block stays as it was
        // and nothing the change would have caused happens. `from` and `to`
        // are the numeric state ids; `player` is empty when it is a mob's.
        let payload = format!(
            "{{\"player\":\"{}\",\"entity\":{},\"kind\":{},\"pos\":[{},{},{}],\"from\":{},\"to\":{}}}",
            call.player.map_or(String::new(), |player| format!("{player:032x}")),
            call.entity.map_or(0, |entity| entity),
            js_mods::js_json_str(call.kind),
            call.pos[0],
            call.pos[1],
            call.pos[2],
            call.from.0,
            call.to.0,
        );
        let super::fire::EntityChangeBlockPreCall {
            player,
            entity,
            kind,
            pos,
            from,
            to,
            cancel,
        } = call;
        self.fire_entity_change_block_pre(super::fire::EntityChangeBlockPreCall {
            player,
            entity,
            kind,
            pos,
            from,
            to,
            cancel: &mut *cancel,
        });
        if let Some(reply) = js_mods::js_reply("entity_change_block_pre", payload)
            && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
        {
            *cancel = true;
        }
    }
}
