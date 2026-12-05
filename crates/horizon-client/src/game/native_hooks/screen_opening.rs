use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `Gui.setScreen` is about to replace the `current` screen with `new`
    /// (`ScreenEvent.Opening`; the screen `playing` is none: vanilla's null).
    /// Answer `ScreenOpening::Cancel` to keep the current one, or
    /// `ScreenOpening::ModScreen` to open the answering mod's own screen instead.
    /// A canceled prompt the server waits on (a server-pack prompt, the code
    /// of conduct) leaves it unanswered: a required pack then waits until the
    /// server gives up.
    pub(in crate::game) fn native_screen_opening(
        &self,
        current: &ScreenView<'_>,
        new: &ScreenView<'_>,
        outcome: &mut Option<Answered<ScreenOpening>>,
    ) {
        self.fire_screen_opening(current, new, outcome);
        // JS mods: `starlingOn("screen_opening", …)`. The handler's JSON
        // return may set `{"cancel":true}`: the screen that was about to open
        // does not, and the current one stays.
        if outcome.is_none() {
            let payload = format!(
                "{{\"current\":{},\"new\":{}}}",
                js_mods::js_json_str(current.id),
                js_mods::js_json_str(new.id),
            );
            if let Some(reply) = js_mods::js_reply("screen_opening", payload)
                && reply.get("cancel").and_then(|c| c.as_bool()) == Some(true)
            {
                *outcome = Some(Answered::new(ScreenOpening::Cancel, "js"));
            }
        }
    }
}
