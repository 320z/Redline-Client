// Redline's boot cover: while the startup menu's interactive title is
// up before the handoff to Game (the ~2 s vanilla flash), paint a plain
// graphite screen instead — graphite fill plus the accent rule — and
// skip the vanilla title draw. Every other branch (boot screen, help
// overlay, credits, options) draws untouched, and input handling is
// unaffected: only this draw is replaced, for the moments until the
// handoff swaps in Redline's own title screen.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that
// opens with a file attribute, and a `//!` doc comment is one.
fn boot_cover(
    loading: &mut crate::game::Loading,
    batch: &mut crate::hud::HudBatch,
) -> std::ops::ControlFlow<()> {
    use std::ops::ControlFlow;
    if loading.gui.is_none()
        || loading.menu.title.is_none()
        || loading.menu.options_open
        || loading.menu.pending.is_some()
        || loading.menu.win.is_some()
    {
        return ControlFlow::Continue(());
    }
    let Some(gui) = &loading.gui else {
        return ControlFlow::Continue(());
    };
    let Some(white) = gui.atlas.sprites.get("horizon/white").copied() else {
        return ControlFlow::Continue(());
    };
    batch.rect_uv(0.0, 0.0, batch.width, batch.height, white, 0xFF0B0C0F);
    batch.rect_uv(
        (batch.width - 70.0) * 0.5,
        batch.height - 40.0,
        70.0,
        2.0,
        white,
        0xFFA85A5A,
    );
    ControlFlow::Break(())
}
