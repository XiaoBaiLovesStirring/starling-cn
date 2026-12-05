use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A server game rule `rule` (`minecraft:keep_inventory`) was set to
    /// `value` (`GameRuleChangedEvent`, from `GameRules.set` with a server:
    /// `/gamerule`, the game rules screen, the management protocol, a test
    /// environment, `server.properties`). `actor` is present when a player
    /// caused the change. `level.game_rules(host)` of any of the server's
    /// levels reads every rule, the new value included. Server-side.
    pub(in crate::game) fn native_game_rule_changed(
        &mut self,
        rule: &str,
        value: GameRuleValue,
        actor: Option<&GameRuleActor<'_>>,
    ) {
        self.fire_game_rule_changed(rule, value, actor);
        // JS mods: `starlingOn("game_rule_changed", …)`. Listen only.
        let value_json = match value {
            GameRuleValue::Bool(value) => format!("{value}"),
            GameRuleValue::Int(value) => format!("{value}"),
        };
        let actor_json = actor
            .map(|actor| {
                format!(
                    "{{\"player\":\"{:032x}\",\"entity\":{},\"name\":{}}}",
                    actor.uuid,
                    actor.entity_id,
                    js_mods::js_json_str(actor.name),
                )
            })
            .unwrap_or_else(|| "null".into());
        let payload = format!(
            "{{\"rule\":{},\"value\":{},\"actor\":{}}}",
            js_mods::js_json_str(rule),
            value_json,
            actor_json,
        );
        js_mods::js_reply("game_rule_changed", payload);
    }
}
