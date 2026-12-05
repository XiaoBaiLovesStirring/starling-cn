use super::*;
use super::js_mods;

impl GameLevel<'_> {
    pub(in crate::game) fn native_exp_drop(&self, call: super::fire::ExpDropCall<'_>) {
        let super::fire::ExpDropCall {
            dimension,
            pos,
            state,
            block_entity,
            breaker,
            tool,
            experience,
        } = call;
        self.fire_exp_drop(super::fire::ExpDropCall {
            dimension,
            pos,
            state,
            block_entity,
            breaker,
            tool,
            experience,
        });
        // JS mods: `starlingOn("exp_drop", …)`. The handler's JSON return may
        // set `{"experience":n}` for that much instead (0 drops none).
        let payload = format!(
            "{{\"dimension\":{},\"pos\":[{},{},{}],\"state\":{},\"experience\":{}}}",
            js_mods::js_json_str(dimension.key().id()),
            pos.x,
            pos.y,
            pos.z,
            state.0,
            experience.map(|e| e.to_string()).unwrap_or_else(|| "null".to_owned()),
        );
        if let Some(reply) = js_mods::js_reply("exp_drop", payload)
            && let Some(amount) = reply.get("experience").and_then(|e| e.as_i64())
        {
            *experience = Some(amount.clamp(0, i32::MAX as i64) as i32);
        }
    }
}

impl GameLevel<'_> {
    pub(in crate::game) fn part_break_experience(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        breaker: Option<u128>,
        tool: Option<&ItemStack>,
    ) -> Option<u32> {
        if !self.native_authoritative
            || !crate::game::api_values::block_state::block_listens(mod_api::HookId::ExpDrop, state)
        {
            return None;
        }
        let at = [pos.x, pos.y, pos.z];
        let block_entity = self.api_level.and_then(|level| {
            self.world.block_entities.get(&(pos.x, pos.y, pos.z))?;
            let generation = self
                .world
                .block_entities
                .generation(&(pos.x, pos.y, pos.z))?;
            Some(mod_api::__private::game::block_entity_ref(
                level, at, generation,
            ))
        });
        let breaker = if breaker.is_some() {
            self.api_level
                .zip(self.native_player_entity)
                .map(|(level, id)| mod_api::EntityRef::new(level.epoch(), id as u32))
        } else {
            self.drop_entity
                .filter(|_| self.drop_breaker_at == Some(pos))
        };
        let mut experience = None;
        self.native_exp_drop(super::fire::ExpDropCall {
            dimension: self.dimension,
            pos,
            state,
            block_entity,
            breaker,
            tool,
            experience: &mut experience,
        });
        experience.map(|value| value.clamp(0, 32767) as u32)
    }
}

impl Game<'_> {
    pub(in crate::game) fn prepare_part_break_experience(
        &mut self,
        pos: [i32; 3],
        state: BlockStateId,
        experience: &mut Option<u32>,
    ) {
        if !self.native_authoritative()
            || !crate::game::api_values::block_state::block_listens(mod_api::HookId::ExpDrop, state)
        {
            return;
        }
        let tool = self.held().cloned();
        let breaker = Some(self.native_acting_id());
        *experience = self.with_level(|_, level, _| {
            let pos = BlockPos::new(pos[0], pos[1], pos[2]);
            let amount = level
                .part_break_experience(pos, state, breaker, tool.as_ref())
                .unwrap_or_else(|| {
                    horizon_world::level::removal::break_experience(
                        &mut level.world.random,
                        &level.facts.get(state).name,
                    )
                    .unwrap_or(0)
                });
            Some(
                if tool
                    .as_ref()
                    .is_some_and(|tool| tool.enchantment_level("minecraft:silk_touch") > 0)
                    && &*level.facts.get(state).name != "minecraft:spawner"
                {
                    0
                } else {
                    amount
                },
            )
        });
    }
}

impl Game<'_> {
    pub(in crate::game) fn entity_block_dropped(
        &mut self,
        pos: [i32; 3],
        state: BlockStateId,
        breaker: Option<u32>,
        drops: Vec<ItemStack>,
    ) -> crate::game::spill::BlockDrops {
        let breaker =
            if crate::game::api_values::block_state::block_listens(mod_api::HookId::ExpDrop, state)
            {
                breaker.and_then(|id| self.entity(id))
            } else {
                None
            };
        self.with_level(|_, level, _| {
            let pos = BlockPos::new(pos[0], pos[1], pos[2]);
            // with_level rebuilds GameLevel with both fields None on every call.
            level.drop_entity = breaker;
            level.drop_breaker_at = Some(pos);
            level.block_dropped(pos, state, None, None, drops, None)
        })
    }
}
