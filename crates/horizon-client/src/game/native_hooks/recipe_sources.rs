//! Additional ingredient containers named by subscribed mods.
use super::*;
use super::js_mods;

impl Game<'_> {
    pub(in crate::game) fn native_recipe_sources(
        &mut self,
        player: u128,
        menu: &str,
        pos: [i32; 3],
        sources: &mut Vec<[i32; 3]>,
    ) {
        self.fire_recipe_sources(player, menu, pos, sources);
        // JS mods: `starlingOn("recipe_sources", …)`. The handler's JSON
        // return may set `{"sources":[[x,y,z],…]}` to replace the list.
        let listed: Vec<String> = sources
            .iter()
            .map(|[x, y, z]| format!("[{x},{y},{z}]"))
            .collect();
        let payload = format!(
            "{{\"player\":\"{player:032x}\",\"menu\":{},\"pos\":[{},{},{}],\"sources\":[{}]}}",
            js_mods::js_json_str(menu),
            pos[0],
            pos[1],
            pos[2],
            listed.join(","),
        );
        if let Some(reply) = js_mods::js_reply("recipe_sources", payload)
            && let Some(list) = reply.get("sources").and_then(|s| s.as_array())
        {
            let parsed: Vec<[i32; 3]> = list
                .iter()
                .filter_map(|cell| {
                    let at = cell.as_array()?;
                    Some([
                        at.first()?.as_i64()? as i32,
                        at.get(1)?.as_i64()? as i32,
                        at.get(2)?.as_i64()? as i32,
                    ])
                })
                .collect();
            *sources = parsed;
        }
    }
}
