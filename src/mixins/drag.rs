// A drag of a HUD handle: the pointer places the label directly, so it moves
// with the cursor instead of accumulating deltas.
fn redline_drag(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    button: i32,
    delta: [f32; 2],
    canceled: &mut bool,
) {
    // While a takeover preset paints over the title, a drag belongs to
    // nobody: swallowing it keeps vanilla's invisible buttons out of it.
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
        crate::game::redline::drag(game, screen.rect, screen.mouse, delta);
    }
    *canceled = true;
}
