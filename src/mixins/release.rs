// Let go of a HUD handle. The press itself is always swallowed by clicks.rs.
fn redline_release(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    // While a takeover preset paints over the title, the release is
    // swallowed with its press (see drag.rs).
    if screen.id == "title" {
        if crate::game::redline::title_takeover() {
            *canceled = true;
        }
        return;
    }
    if game.mod_screen() != Some(crate::game::redline::ID) {
        return;
    }
    if button == 0 {
        crate::game::redline::release(game, screen.mouse);
    }
    *canceled = true;
}
