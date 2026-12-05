use super::*;

impl Game<'_> {
    /// Before a living entity is drawn (NeoForge's `RenderLivingEvent.Pre`): once a frame for each
    /// mob and player in view, before its pose, model and layers, with its render state and a draw
    /// posed at its feet, turned with its body. `canceled` skips all of the entity's drawing this
    /// frame and its `render_living_post`; uncanceled, `hidden` names the vanilla model's parts to
    /// leave out.
    pub(in crate::game) fn native_render_living_pre(
        &self,
        entity: &MobRender<'_>,
        draw: &mut BlockEntityDraw,
        hidden: &mut HiddenParts,
        canceled: &mut bool,
    ) {
        self.fire_render_living_pre(entity, draw, hidden, canceled);
        // JS mods: `starlingOn("render_living_pre", …)`. The handler's JSON
        // return may set `{"cancel":true}` (skip the entity's drawing) or
        // `{"hidden":["part",…]}` (hide named vanilla model parts).
        if !*canceled {
            let name = entity
                .custom_name
                .map(js_mods::js_json_str)
                .unwrap_or_else(|| "null".into());
            let payload = format!(
                "{{\"id\":{},\"kind\":{},\"custom_name\":{},\"baby\":{}}}",
                entity.id,
                js_mods::js_json_str(entity.kind),
                name,
                entity.baby,
            );
            if let Some(reply) = js_mods::js_reply("render_living_pre", payload) {
                if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                    *canceled = true;
                } else if let Some(list) = reply.get("hidden").and_then(|h| h.as_array()) {
                    for part in list.iter().filter_map(|p| p.as_str()) {
                        // hide by part name; unknown parts are ignored
                        let _ = hidden.hide_named(part);
                    }
                }
            }
        }
    }
}
