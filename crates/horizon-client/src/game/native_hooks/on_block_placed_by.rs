use super::*;
use super::js_mods;

impl Game<'_> {
    /// `BlockItemExtension.onBlockPlacedBy`: once the block's final state,
    /// stack data and `Block.setPlacedBy` companions exist, before consumption.
    pub(in crate::game) fn native_on_block_placed_by(
        &mut self,
        call: super::fire::OnBlockPlacedByCall<'_>,
    ) {
        let super::fire::OnBlockPlacedByCall {
            stack,
            placer,
            pos,
            state,
            face,
            click,
        } = call;
        self.fire_on_block_placed_by(super::fire::OnBlockPlacedByCall {
            stack,
            placer,
            pos,
            state,
            face,
            click,
        });
        // JS mods: `starlingOn("on_block_placed_by", …)` — listen only: the
        // block is already in the world.
        let payload = format!(
            "{{\"item\":{},\"count\":{},\"player\":{},\"pos\":[{},{},{}],\"state\":{},\"face\":{}}}",
            js_mods::js_json_str(&stack.item),
            stack.count,
            placer
                .map(|p| format!("\"{:032x}\"", p.uuid()))
                .unwrap_or_else(|| "null".to_owned()),
            pos[0],
            pos[1],
            pos[2],
            state.0,
            js_mods::js_json_str(match face {
                mod_api::BlockFace::Down => "down",
                mod_api::BlockFace::Up => "up",
                mod_api::BlockFace::North => "north",
                mod_api::BlockFace::South => "south",
                mod_api::BlockFace::West => "west",
                mod_api::BlockFace::East => "east",
                _ => "unknown",
            }),
        );
        horizon_mod_js::dispatch("on_block_placed_by", &payload);
    }

    /// Dispatch only for this stack's subscribers, without converting an
    /// unobserved stack or constructing a placement event.
    pub(in crate::game) fn block_item_placed(
        &mut self,
        stack: &ItemStack,
        placer: Option<mod_api::PlayerRef>,
        pos: BlockPos,
        ctx: &PlaceContext,
    ) {
        if !mod_api::__private::item_listens(mod_api::HookId::OnBlockPlacedBy, &stack.item) {
            return;
        }
        // setPlacedBy (for example a jukebox) can change the state again.
        let state = self.world.block(pos.x, pos.y, pos.z);
        let face = match ctx.face {
            Direction::Down => mod_api::BlockFace::Down,
            Direction::Up => mod_api::BlockFace::Up,
            Direction::North => mod_api::BlockFace::North,
            Direction::South => mod_api::BlockFace::South,
            Direction::West => mod_api::BlockFace::West,
            Direction::East => mod_api::BlockFace::East,
        };
        self.native_on_block_placed_by(super::fire::OnBlockPlacedByCall {
            stack,
            placer,
            pos: [pos.x, pos.y, pos.z],
            state,
            face,
            click: [ctx.hit.x, ctx.hit.y, ctx.hit.z],
        });
    }
}
