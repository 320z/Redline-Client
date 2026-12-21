// The FPS counter, over the world and its HUD.
fn redline_hud(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    gui_hidden: bool,
) {
    crate::game::redline::draw_hud(game, batch, gui_hidden);
}
