use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `PlayerInteractEvent.RightClickItem`, immediately before `Item.use`.
    /// Cancel skips its Part and vanilla behaviour; its result defaults to
    /// `Pass`. On the client `Success`, `SuccessServer` and `Consume` end the
    /// hand loop; only `Success` predicts a swing.
    pub(in crate::game) fn native_right_click_item(
        &mut self,
        click: &ItemClick<'_>,
        cancellation_result: &mut mod_api::InteractionResult,
        canceled: &mut bool,
    ) {
        self.fire_right_click_item(click, cancellation_result, canceled);
        // JS mods: `starlingOn("right_click_item", …)`. The handler's JSON
        // return may set `{"cancel":true}`: `Item.use` and vanilla behaviour
        // are skipped.
        if !*canceled {
            let item = mod_api::__private::item_key_id(click.stack.item())
                .unwrap_or_else(|| "unknown".into());
            let payload = format!(
                "{{\"item\":{},\"count\":{},\"hand\":{},\"pos\":[{},{},{}]}}",
                js_mods::js_json_str(&item),
                click.stack.count(),
                js_mods::js_json_str(&format!("{:?}", click.hand)),
                click.pos[0], click.pos[1], click.pos[2],
            );
            if let Some(reply) = js_mods::js_reply("right_click_item", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *canceled = true;
            }
        }
    }
}
