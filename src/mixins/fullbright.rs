// Redline fullbright wins over the vanilla hold: run the original first,
// then restore the renderer flag the module setting wants.
fn fullbright(game: &mut Game<'_>, operation: impl FnOnce(&mut Game<'_>) -> ()) {
    operation(game);
    crate::game::redline_platform::restore_fullbright(game);
}
