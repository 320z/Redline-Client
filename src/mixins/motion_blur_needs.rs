// Ask the renderer to keep the world depth only while the pass will run.
//
// Depth retention (a `StoreOp::Store` on the depth attachment every
// frame) is paid even when the camera stands still, so it is gated on
// the pass's own motion cooldown: the pass arms ten frames whenever
// its CPU probe sees motion, this hook requests depth only while that
// arm is live, and records the decision so the pass never samples a
// frame whose depth was discarded. The wake-up frame after idle is
// skipped by the pass itself (see `motion_blur.rs`).
fn redline_motion_blur_needs(needs: &mut RenderNeeds) {
    let snap = mod_redline_next::motionblur_state::snapshot();
    let want = snap.enabled
        && !(snap.no_gui && snap.gui_open)
        && mod_redline_next::motionblur_state::cooldown() > 0;
    mod_redline_next::motionblur_state::request_depth(want);
    if want {
        needs.world_depth = true;
    }
}
