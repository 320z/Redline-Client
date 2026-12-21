// The HUD pass (tab list) refreshes player skins and resets the cape before
// the entity pass; put Redline's cape back on the local model there.
fn cape_entities(game: &mut crate::game::Game<'_>) {
    crate::game::redline::cape_entities(game);
}
