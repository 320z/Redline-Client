// The title wallpaper behind the title family's screens (world
// select, multiplayer, world create, options, realms, backups… —
// every `TitleMode::id()` plus `options`): drawn at the background
// stage, under the screen's panel and widgets, where the dirt
// background would otherwise be. The list is explicit on purpose:
// `"paused"` and every in-world screen stay strictly excluded, and
// Options opened from pause (a player exists) keeps the blurred
// world behind it instead of the photo.
fn redline_menu_bg(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    screen: &::mod_api::ScreenView<'_>,
) {
    if game.native_player().is_none()
        && matches!(
            screen.id,
            "options"
                | "realms"
                | "world_select"
                | "multiplayer"
                | "world_create"
                | "world_create_flat"
                | "world_create_buffet"
                | "world_preset_editor"
                | "world_edit"
                | "world_backup"
                | "world_backup_confirm"
                | "world_optimize_confirm"
                | "world_optimize"
                | "world_delete"
                | "world_recover"
                | "world_recovered"
                | "world_request"
                | "low_disk_space"
                | "missing_biome_regions"
                | "missing_mods"
                | "adopt_biome_regions"
                | "error"
                | "multiplayer_warning"
                | "onboarding"
                | "ban_notice"
                | "add_server"
                | "edit_server"
                | "direct_connect"
                | "server_delete"
                | "friends_join"
                | "disconnected"
        )
    {
        crate::game::redline::draw_wallpaper_bg(game, batch);
    }
}
