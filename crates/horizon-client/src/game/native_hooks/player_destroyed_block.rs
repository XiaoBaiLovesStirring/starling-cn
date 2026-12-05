use super::*;
use super::js_mods;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A player's break removed the block `state` from `pos`:
    /// `ServerPlayerGameMode.destroyBlock`'s `Block.destroy` call, once
    /// `Level.removeBlock` succeeded. `state` and `block_entity` (the saved
    /// data of the block entity there) are read just before the removal.
    /// Server-side.
    pub(in crate::game) fn native_player_destroyed_block(
        &mut self,
        pos: [i32; 3],
        state: BlockStateId,
        block_entity: Option<Compound>,
    ) {
        self.fire_player_destroyed_block(pos, state, block_entity);
        // JS mods: `starlingOn("player_destroyed_block", …)` — listen only:
        // the block is already gone.
        let payload = format!("{{\"pos\":[{},{},{}],\"state\":{}}}", pos[0], pos[1], pos[2], state.0);
        horizon_mod_js::dispatch("player_destroyed_block", &payload);
    }
}
