// Once a frame: write what changed and keep the sheet in the HUD atlas.
fn redline_frame(game: &mut crate::game::Game<'_>) {
    crate::game::redline::frame(game);
}
