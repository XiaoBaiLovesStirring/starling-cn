use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `BlockBehaviour.useItemOn`: the block's own behaviour, with the
    /// held item, on the server for each player. An answer replaces the
    /// template's behaviour; `TryWithEmptyHand` tries `useWithoutItem` on
    /// the main hand, and `Pass` goes on to the item's `useOn`.
    pub(in crate::game) fn native_use_item_on(
        &mut self,
        state: BlockStateId,
        click: &BlockClick<'_>,
        answer: &mut Option<mod_api::InteractionResult>,
    ) {
        self.fire_use_item_on(state, click, answer);
        // JS mods: `starlingOn("block_use_item_on", …)`. The handler's JSON
        // return may set `{"result":"success"}` (`success_server`,
        // `consume`, `fail`, `pass`, `try_with_empty_hand`) to answer that,
        // or `{"cancel":true}` (`Fail`).
        let item = click.stack.map(|s| {
            js_mods::js_json_str(
                mod_api::__private::item_key_id(s.item()).unwrap_or("unknown"),
            )
        });
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"state\":{},\"hand\":{},\"item\":{}}}",
            click.pos[0],
            click.pos[1],
            click.pos[2],
            state.0,
            js_mods::js_json_str(match click.hand {
                Hand::Main => "main",
                Hand::Off => "off",
            }),
            item.unwrap_or_else(|| "null".to_owned()),
        );
        if let Some(reply) = js_mods::js_reply("block_use_item_on", payload) {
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
