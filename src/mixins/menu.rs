// The menu itself, drawn over the world on the screen it opened — and the
// custom title screen, drawn over vanilla's on the main title screen.
fn redline_menu(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    screen: &::mod_api::ScreenView<'_>,
) {
    if screen.id == "title" {
        crate::game::redline::draw_title(game, batch, screen.mouse);
        return;
    }
    if game.mod_screen() != Some(crate::game::redline::ID) {
        return;
    }
    crate::game::redline::draw_menu(game, batch, screen.mouse);
}
