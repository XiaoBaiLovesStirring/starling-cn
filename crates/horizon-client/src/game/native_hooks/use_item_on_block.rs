use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `UseItemOnBlockEvent`: after a phase was chosen, before its Part or
    /// vanilla behaviour. Cancel skips that behaviour and returns
    /// `cancellation_result` (initially `TryWithEmptyHand`). In `ItemBeforeBlock`,
    /// `Pass` continues to the block, skipping the item's `on_item_use_first`
    /// Part; only `Fail` or a consuming result ends the block interaction.
    /// A block-phase `TryWithEmptyHand` can still try the empty-hand behaviour.
    pub(in crate::game) fn native_use_item_on_block(
        &mut self,
        click: &BlockClick<'_>,
        phase: UsePhase,
        cancellation_result: &mut mod_api::InteractionResult,
        canceled: &mut bool,
    ) {
        self.fire_use_item_on_block(click, phase, cancellation_result, canceled);
        // JS mods: `starlingOn("use_item_on_block", …)`. The handler's JSON
        // return may set `{"cancel":true}` (skip the behaviour, answer
        // `cancellation_result`, which `{"result":…}` may set) or
        // `{"result":"success"}` (…).
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"phase\":{}}}",
            click.pos[0],
            click.pos[1],
            click.pos[2],
            js_mods::js_json_str(match phase {
                UsePhase::ItemBeforeBlock => "item_before_block",
                UsePhase::Block => "block",
                UsePhase::ItemAfterBlock => "item_after_block",
                _ => "unknown",
            }),
        );
        if let Some(reply) = js_mods::js_reply("use_item_on_block", payload) {
            if reply.get("cancel").and_then(|c| c.as_bool()) == Some(true) {
                *canceled = true;
            }
            if let Some(result) = reply.get("result").and_then(|r| r.as_str()) {
                *cancellation_result = match result {
                    "success" => mod_api::InteractionResult::Success,
                    "success_server" => mod_api::InteractionResult::SuccessServer,
                    "consume" => mod_api::InteractionResult::Consume,
                    "fail" => mod_api::InteractionResult::Fail,
                    "pass" => mod_api::InteractionResult::Pass,
                    "try_with_empty_hand" => mod_api::InteractionResult::TryWithEmptyHand,
                    _ => *cancellation_result,
                };
            }
        }
    }
}
