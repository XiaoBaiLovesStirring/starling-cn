use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A grindstone at `pos` made its result after its inputs changed, for
    /// the server player `player` (UUID) and `player_entity_id`
    /// (`GrindstoneEvent.OnPlaceItem`, in `GrindstoneMenu.createResult`):
    /// `place` holds the inputs, the vanilla result and an initially empty
    /// override. Set `output` to replace the result and `xp` (0 or more)
    /// for what taking it gives; set `cancel` for no result.
    /// Server-side.
    pub(in crate::game) fn native_grindstone_place(
        &mut self,
        player: u128,
        player_entity_id: i32,
        pos: [i32; 3],
        place: &mut mod_api::item::menu::GrindstonePlace,
        cancel: &mut bool,
    ) {
        self.fire_grindstone_place(player, player_entity_id, pos, place, cancel);
        // JS mods: `starlingOn("grindstone_place", …)`. The handler's JSON
        // return may set `{"cancel":true}` (no result) or `{"xp":n}` for
        // what taking the result gives. The output stack is not expressible
        // as JSON, so a JS mod cannot replace it.
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"top\":{},\"bottom\":{},\"xp\":{}}}",
            pos[0],
            pos[1],
            pos[2],
            place
                .top
                .as_ref()
                .map(|s| format!(
                    "{{\"item\":{},\"count\":{}}}",
                    js_mods::js_json_str(
                        mod_api::__private::item_key_id(s.item()).unwrap_or("unknown")
                    ),
                    s.count(),
                ))
                .unwrap_or_else(|| "null".to_owned()),
            place
                .bottom
                .as_ref()
                .map(|s| format!(
                    "{{\"item\":{},\"count\":{}}}",
                    js_mods::js_json_str(
                        mod_api::__private::item_key_id(s.item()).unwrap_or("unknown")
                    ),
                    s.count(),
                ))
                .unwrap_or_else(|| "null".to_owned()),
            place.xp,
        );
        if let Some(reply) = js_mods::js_reply("grindstone_place", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *cancel = true;
            }
            if let Some(xp) = reply.get("xp").and_then(|x| x.as_i64()) {
                place.xp = xp.clamp(0, i32::MAX as i64) as i32;
            }
        }
    }
}
