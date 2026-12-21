// The wheel zooms the full-screen map about the pointer. Any other scroll
// over a Redline screen is swallowed so it cannot move the game's hotbar.
fn redline_scroll(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    scroll: [f64; 2],
    canceled: &mut bool,
) {
    // While a takeover preset paints over the title, the wheel must not
    // wander vanilla's hidden focus.
    if screen.id == "title" {
        if crate::game::redline::title_takeover() {
            *canceled = true;
        }
        return;
    }
    if game.mod_screen() != Some(crate::game::redline::ID) {
        return;
    }
    if scroll[1] != 0.0 {
        crate::game::redline::map_zoom_at(scroll[1] as f32, screen.mouse, screen.rect);
    }
    *canceled = true;
}
