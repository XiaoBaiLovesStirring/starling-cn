use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.onItemUseFirst`: the held item's first say on a click
    /// on a block, after `use_item_on_block` (`ItemBeforeBlock`) passed and
    /// before the block's `useItemOn`. An answer ends the click; `Pass` goes
    /// on to the block.
    pub(in crate::game) fn native_on_item_use_first(
        &mut self,
        stack: &mod_api::ItemStack,
        click: &BlockClick<'_>,
        answer: &mut Option<mod_api::InteractionResult>,
    ) {
        self.fire_on_item_use_first(stack, click, answer);
        // JS mods: `starlingOn("on_item_use_first", …)`. The handler's JSON
        // return may set `{"result":"success"}` (`success_server`,
        // `consume`, `fail`, `pass`, `try_with_empty_hand`) to answer that,
        // or `{"cancel":true}` (`Fail`).
        let item = mod_api::__private::item_key_id(stack.item()).unwrap_or("unknown");
        let payload = format!(
            "{{\"item\":{},\"count\":{},\"pos\":[{},{},{}]}}",
            js_mods::js_json_str(item),
            stack.count(),
            click.pos[0],
            click.pos[1],
            click.pos[2],
        );
        if let Some(reply) = js_mods::js_reply("on_item_use_first", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *answer = Some(mod_api::InteractionResult::Fail);
            }
            if let Some(result) = reply.get("result").and_then(|r| r.as_str()) {
                *answer = Some(match result {
                    "success" => mod_api::InteractionResult::Success,
                    "success_server" => mod_api::InteractionResult::SuccessServer,
                    "consume" => mod_api::InteractionResult::Consume,
                    "fail" => mod_api::InteractionResult::Fail,
                    "pass" => mod_api::InteractionResult::Pass,
                    "try_with_empty_hand" => mod_api::InteractionResult::TryWithEmptyHand,
                    _ => return,
                });
            }
        }
    }
}
