// While the zoom key is held, wheel steps adjust the zoom factor
// instead of switching hotbar slots.
fn redline_wheel(
    game: &crate::game::Game<'_>,
    scroll: [f64; 2],
    accumulated: [i32; 2],
    canceled: &mut bool,
) {
    crate::game::redline::zoom_wheel(game, scroll, accumulated, canceled);
}
