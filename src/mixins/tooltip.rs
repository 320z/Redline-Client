// The durability line in a hovered item's tooltip, when the module's
// on-hover readout is on.
fn redline_tooltip(
    game: &crate::game::Game<'_>,
    stack: &crate::items::ItemStack,
    lines: &mut Vec<(crate::text::Text, u32)>,
) {
    crate::game::redline::durability_tooltip(game, stack, lines);
}
