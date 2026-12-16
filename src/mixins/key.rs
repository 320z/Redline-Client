// The menu key and the zoom key, both the player's own bindings.
fn redline_key(
    game: &mut crate::game::Game<'_>,
    key: &str,
    action: mod_api::KeyAction,
    modifiers: u32,
) {
    let (pressed, repeat) = match action {
        mod_api::KeyAction::Press => (true, false),
        mod_api::KeyAction::Release => (false, false),
        mod_api::KeyAction::Repeat => (true, true),
    };
    crate::game::redline::key(game, key, pressed, repeat, modifiers);
}
