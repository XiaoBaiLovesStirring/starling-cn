use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.shouldCauseBlockBreakReset`: does the break that began
    /// with `stack` restart now that the main hand holds `held`? `reset`
    /// arrives with vanilla's answer; the parts of `stack`'s item may set it.
    /// Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_should_cause_block_break_reset(
        &self,
        stack: &ItemStack,
        held: Option<&ItemStack>,
        reset: &mut bool,
    ) {
        self.fire_should_cause_block_break_reset(stack, held, reset);
        // JS mods: `starlingOn("should_cause_block_break_reset", …)`. The
        // handler's JSON return may set `{"reset":true}` or
        // `{"reset":false}`.
        let payload = format!(
            "{{\"item\":{},\"held\":{},\"reset\":{}}}",
            js_mods::js_json_str(&stack.item),
            held.map(|h| js_mods::js_json_str(&h.item))
                .unwrap_or_else(|| "null".to_owned()),
            reset,
        );
        if let Some(reply) = js_mods::js_reply("should_cause_block_break_reset", payload)
            && let Some(answer) = reply.get("reset").and_then(|r| r.as_bool())
        {
            *reset = answer;
        }
    }
}
