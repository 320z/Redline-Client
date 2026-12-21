// The snow wallpaper behind the level-loading screen (Reason::Other):
// HEAD hook on `draw_level_loading_background`. When a non-vanilla
// wallpaper preset is active, paint it and skip the vanilla dirt draw
// (the caller then draws the chunk-status view and progress text on
// top). Portal transitions and the vanilla preset run untouched.
// (RETURN/WRAP hooks on this call are refused by the c666 patcher:
// the target's new `&self.portal_particle_sprite()` call puts a call
// beneath a reference, and the caller holds an immutable borrow
// across the call site.)
fn loading_bg(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    reason: crate::game::redline::LoadingReason,
) -> std::ops::ControlFlow<()> {
    use std::ops::ControlFlow;
    // The type is reached only through the `LoadingReason` alias:
    // the target function's own local `use` makes the patcher refuse
    // injected code that names the type itself.
    if matches!(&reason, crate::game::redline::LoadingReason::Other)
        && crate::game::redline::title_takeover()
    {
        crate::game::redline::draw_wallpaper_bg(game, batch);
        return ControlFlow::Break(());
    }
    ControlFlow::Continue(())
}
