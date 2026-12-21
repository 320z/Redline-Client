// Redline's own cape bends like cloth. Other capes, and the toggle when it
// is off, fall through to the vanilla draw untouched.
fn cape_flow(
    m: &crate::mobs::Mob,
    alpha: f32,
    base: glam::Mat4,
    uv: [f32; 4],
    light: u32,
    data: &crate::mobs::MobData,
    out: &mut Vec<crate::mesher::Vertex>,
    operation: impl FnOnce(&crate::mobs::Mob, f32, glam::Mat4, [f32; 4], u32, &crate::mobs::MobData, &mut Vec<crate::mesher::Vertex>) -> (),
) {
    if !mod_redline_next::cape_flow_state::enabled() {
        operation(m, alpha, base, uv, light, data, out);
        return;
    }
    if !m
        .cape
        .as_deref()
        .is_some_and(|cape| cape.starts_with("redline/cape"))
    {
        operation(m, alpha, base, uv, light, data, out);
        return;
    }
    if !crate::game::perspective::redline_flow::submit(m, alpha, base, uv, light, data, out) {
        operation(m, alpha, base, uv, light, data, out);
    }
}
