// Prefix a coral `[R]` tag onto the nametag text of players known to
// run Redline (Step 1: the local player plus the presence set Step 2
// populates). Resolution is by listed player name; see
// `redline_nametag_prefix` in platform.rs.
fn nametag(
    game: &crate::game::Game<'_>,
    entity_id: u32,
    kind: &str,
    vanilla_visible: bool,
    visible: &mut bool,
    text: &mut Option<String>,
) {
    let _ = (entity_id, vanilla_visible, visible);
    if kind == "player" {
        crate::game::redline::redline_nametag_prefix(game, text);
    }
}
