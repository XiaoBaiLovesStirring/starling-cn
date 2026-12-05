use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `BlockBehaviour.useWithoutItem`: the captured state's empty-hand method,
    /// after useItemOn asks for it, on the server and main hand only.
    pub(in crate::game) fn native_use_without_item(
        &mut self,
        state: BlockStateId,
        click: &BlockClick<'_>,
        answer: &mut Option<mod_api::InteractionResult>,
    ) {
        self.fire_use_without_item(state, click, answer);
        // JS mods: `starlingOn("block_use_without_item", …)`. The handler's
        // JSON return may set `{"result":"success"}` (`success_server`,
        // `consume`, `fail`, `pass`, `try_with_empty_hand`) to answer that,
        // or `{"cancel":true}` (`Fail`).
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"state\":{}}}",
            click.pos[0], click.pos[1], click.pos[2], state.0,
        );
        if let Some(reply) = js_mods::js_reply("block_use_without_item", payload) {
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
