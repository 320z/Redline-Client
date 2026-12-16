// Frosted-glass radius floor for the engine menu blur.
//
// While Redline's screen is open, raise the menu blur radius to at
// least FLOOR whatever the user setting is (None when the user set
// menuBackgroundBlurriness to 0, or a smaller Some). A higher user
// setting still wins. Outside Redline's screen the radius is left
// exactly as the game computed it.
fn redline_blur(
    game: &crate::game::Game<'_>,
    radius: &mut Option<f32>,
) {
    const FLOOR: f32 = 5.0;
    if game.mod_screen() == Some(crate::game::redline::ID) {
        *radius = Some(radius.map_or(FLOOR, |r| r.max(FLOOR)));
    }
}
