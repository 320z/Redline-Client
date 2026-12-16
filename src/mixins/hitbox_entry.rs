// The module owns the entity-hitbox entry while it is loaded: the entry
// reports the module's own on/off, never the vanilla F3+B state, so no
// stale debug value can keep boxes drawing behind the module's back.
// Turning the module off makes the entry false and the gizmo hook returns
// before it draws anything; every other debug entry passes through as-is.
fn force(value: bool, path: &str) -> bool {
    if path == "entity_hitboxes" {
        crate::game::redline::hitbox_on()
    } else {
        value
    }
}
