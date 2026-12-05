use super::*;
use super::js_mods;

impl Game<'_> {
    /// Per-stack ingredient and fuel remainder, initialized from item data.
    pub(in crate::game) fn native_crafting_remainder(
        &self,
        stack: &ItemStack,
        remainder: &mut Option<ItemStack>,
    ) {
        self.fire_crafting_remainder(stack, remainder);
        // JS mods: `starlingOn("crafting_remainder", …)` — listen only: the
        // remainder's components are not expressible as JSON, so a JS mod
        // cannot rewrite it.
        let payload = format!(
            "{{\"item\":{},\"count\":{},\"remainder\":{}}}",
            js_mods::js_json_str(&stack.item),
            stack.count,
            remainder
                .as_ref()
                .map(|r| js_mods::js_json_str(&r.item))
                .unwrap_or_else(|| "null".to_owned()),
        );
        horizon_mod_js::dispatch("crafting_remainder", &payload);
    }
}
