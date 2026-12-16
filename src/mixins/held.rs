// The held item's size, scaled about the item itself.
fn redline_held(game: &crate::game::Game<'_>, render: &mut ::mod_api::HandRender<'_>) {
    let [tx, ty, tz] = &mut render.translation;
    crate::game::redline::held_scale(
        game,
        render.hand,
        render.equip,
        render.stack,
        [tx, ty, tz],
        &mut render.scale,
    );
}
