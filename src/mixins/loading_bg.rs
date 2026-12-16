// The snow wallpaper behind the level-loading screen (Reason::Other):
// runs RETURN-style after Horizon's own loading background drew its
// dirt tiles, painting the preset photo over them — the caller draws
// the chunk-status view and progress text afterwards, on top of the
// photo. Portal transitions keep their overlays untouched, and the
// vanilla preset draws nothing (`draw_wallpaper_bg` gates it).
fn loading_bg(
    value: (),
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    reason: crate::game::redline::LoadingReason,
) -> () {
    // The type is reached only through the `LoadingReason` alias:
    // the target function's own local `use` makes the patcher refuse
    // injected code that names the type itself.
    if matches!(reason, crate::game::redline::LoadingReason::Other) {
        crate::game::redline::draw_wallpaper_bg(game, batch);
    }
    value
}
