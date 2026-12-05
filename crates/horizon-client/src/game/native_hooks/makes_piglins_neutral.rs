use super::*;
use super::js_mods;

impl Game<'_> {
    /// `IItemExtension.makesPiglinsNeutral`: does `stack`, worn by `wearer`,
    /// count as gold armour to a piglin? `neutral` arrives with vanilla's answer
    /// (`#minecraft:piglin_safe_armor`); the parts of the stack's item may set it.
    /// Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_makes_piglins_neutral(
        &self,
        stack: &ItemStack,
        wearer: LivingRef,
        neutral: &mut bool,
    ) {
        self.fire_makes_piglins_neutral(stack, wearer, neutral);
        // JS mods: `starlingOn("makes_piglins_neutral", …)`. The handler's
        // JSON return may set `{"neutral":true|false}`: the worn stack does
        // or doesn't count as gold armour to a piglin.
        let payload = format!(
            "{{\"item\":{},\"count\":{},\"wearer\":{},\"neutral\":{}}}",
            js_mods::js_json_str(&stack.item),
            stack.count,
            wearer.id(),
            neutral,
        );
        if let Some(reply) = js_mods::js_reply("makes_piglins_neutral", payload)
            && let Some(answer) = reply.get("neutral").and_then(|n| n.as_bool())
        {
            *neutral = answer;
        }
    }
}
