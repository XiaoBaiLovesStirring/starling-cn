use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A brewing stand at `pos` is about to brew (`PotionBrewEvent.Pre`,
    /// in `BrewingStandBlockEntity.doBrew`): `stacks` is a copy of its five
    /// slots (three bottles, the ingredient, the fuel). Set `cancel` to skip
    /// vanilla's brew: the stand then takes `stacks` as the mods left them,
    /// uses no ingredient and plays no brew sound, and `potion_brew_post`
    /// fires with those slots; `brewing_complete` doesn't, as nothing was
    /// brewed. Uncancelled, changes to `stacks` are dropped. Server-side.
    pub(in crate::game) fn native_potion_brew_pre(
        &mut self,
        pos: [i32; 3],
        stacks: &mut [Option<ItemStack>; 5],
        cancel: &mut bool,
    ) {
        self.fire_potion_brew_pre(pos, stacks, cancel);
        // JS mods: `starlingOn("potion_brew_pre", …)`. The handler's JSON
        // return may set `{"cancel":true}` to skip vanilla's brew (the slots
        // then stay as the native mods left them).
        let listed: Vec<String> = stacks
            .iter()
            .map(|slot| {
                slot.as_ref()
                    .map(|s| {
                        format!(
                            "{{\"item\":{},\"count\":{}}}",
                            js_mods::js_json_str(&s.item),
                            s.count,
                        )
                    })
                    .unwrap_or_else(|| "null".to_owned())
            })
            .collect();
        let payload = format!(
            "{{\"pos\":[{},{},{}],\"stacks\":[{}]}}",
            pos[0],
            pos[1],
            pos[2],
            listed.join(","),
        );
        if let Some(reply) = js_mods::js_reply("potion_brew_pre", payload)
            && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
        {
            *cancel = true;
        }
    }
}
