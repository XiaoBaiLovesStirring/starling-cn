use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The server player `player` (UUID) and `player_entity_id` took a
    /// grindstone's result at `pos` (`GrindstoneEvent.OnTakeItem`, in its
    /// result slot's `onTake`): `take` holds the inputs, the experience (-1
    /// for vanilla's, or what `grindstone_place` set) and what the inputs
    /// hold afterwards (empty). Set `xp` (0 or more) to give that much
    /// experience, `new_top` and `new_bottom` to leave items in the inputs.
    /// Set `cancel` to skip the rest of `onTake`: the result is still taken,
    /// but no experience, no sound, and the inputs stay. Server-side.
    pub(in crate::game) fn native_grindstone_take(
        &mut self,
        player: u128,
        player_entity_id: i32,
        pos: [i32; 3],
        take: &mut mod_api::item::menu::GrindstoneTake,
        cancel: &mut bool,
    ) {
        self.fire_grindstone_take(player, player_entity_id, pos, take, cancel);
        // JS mods: `starlingOn("grindstone_take", …)`. The handler's JSON
        // return may set `{"cancel":true}` (no experience, no sound, the
        // inputs stay) or `{"xp":n}` for that much experience instead.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"top\":{},\"bottom\":{},\"xp\":{}}}",
            pos[0],
            pos[1],
            pos[2],
            take.top
                .as_ref()
                .map(|s| format!(
                    "{{\"item\":{},\"count\":{}}}",
                    js_mods::js_json_str(
                        mod_api::__private::item_key_id(s.item()).unwrap_or("unknown")
                    ),
                    s.count(),
                ))
                .unwrap_or_else(|| "null".to_owned()),
            take.bottom
                .as_ref()
                .map(|s| format!(
                    "{{\"item\":{},\"count\":{}}}",
                    js_mods::js_json_str(
                        mod_api::__private::item_key_id(s.item()).unwrap_or("unknown")
                    ),
                    s.count(),
                ))
                .unwrap_or_else(|| "null".to_owned()),
            take.xp,
        );
        if let Some(reply) = js_mods::js_reply("grindstone_take", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(xp) = reply.get("xp").and_then(|x| x.as_i64()) {
                take.xp = xp.clamp(0, i32::MAX as i64) as i32;
            }
        }
    }
}
