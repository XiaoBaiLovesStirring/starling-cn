use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `CanContinueSleepingEvent`: a sleeping living entity's check that it may go on
    /// sleeping, run each tick for a server player the dead and health checks would not
    /// already wake, and for a sleeping villager or wandering trader. `entity` is its UUID,
    /// `name` a player's name (empty for a mob) and `kind` its type (`minecraft:player`).
    /// `problem` is what vanilla found (`getProblem`): `NotPossibleHere` when the bed at `pos`
    /// is gone, `NotPossibleNow` when a player's bed rule no longer lets them sleep (daytime),
    /// none when nothing is wrong. `may_continue` starts empty, meaning `problem.is_none()` (`mayContinueSleeping`);
    /// set it `Some(true)` to keep them asleep, `Some(false)` to wake them. The player's state is not swapped in
    /// on a guest tick.
    pub(in crate::game) fn native_can_continue_sleeping(
        &mut self,
        entity: u128,
        name: &str,
        kind: &str,
        pos: [i32; 3],
        problem: Option<SleepProblem>,
        may_continue: &mut Option<bool>,
    ) {
        self.fire_can_continue_sleeping(entity, name, kind, pos, problem, may_continue);
        // JS mods: `starlingOn("can_continue_sleeping", …)`. The handler's
        // JSON return may set `{"continue":true}` (keep them asleep) or
        // `{"continue":false}` (wake them); anything else is vanilla's.
        let problem = problem.map(|p| match p {
            SleepProblem::NotPossibleHere => "not_possible_here",
            SleepProblem::NotPossibleNow => "not_possible_now",
            _ => "other",
        });
        let payload = format!(
            "{{\"entity\":\"{entity:032x}\",\"name\":{},\"kind\":{},\"pos\":[{},{},{}],\"problem\":{}}}",
            js_mods::js_json_str(name),
            js_mods::js_json_str(kind),
            pos[0], pos[1], pos[2],
            problem.map(js_mods::js_json_str).unwrap_or_else(|| "null".into()),
        );
        if let Some(reply) = js_mods::js_reply("can_continue_sleeping", payload)
            && let Some(may) = reply.get("continue").and_then(|c| c.as_bool())
        {
            *may_continue = Some(may);
        }
    }
}
