// The zoom in effect, unless another mod's came first.
fn redline_zoom(
    game: &crate::game::Game<'_>,
    zoom: &mut Option<mod_api::Zoom>,
) {
    if zoom.is_some() {
        return;
    }
    if let Some((factor, smooth, turn)) = crate::game::redline::zoom_view(game) {
        *zoom = Some(mod_api::Zoom {
            factor,
            smooth,
            turn,
        });
    }
}
