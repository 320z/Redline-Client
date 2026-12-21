// A click on Redline: either a menu control, or a handle in the full-screen
// HUD canvas. The press goes no further either way.
fn redline_click(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    // The resource pack page (Options > Resource Packs): our fake vanilla
    // "Show String: ON/OFF" footer button (drawn by the packs-screen
    // mixin; the rect comes from the same platform helper, which also
    // gates on the packs page itself). A click anywhere else on Options
    // falls through untouched — only a press inside this rect is ours,
    // and only the left button flips the setting.
    if screen.id == "options" {
        if button == 0
            && let Some(rect) =
                crate::game::redline_platform::show_string_button_rect(game, screen.rect)
        {
            let [mx, my] = screen.mouse;
            if mx >= rect[0] && my >= rect[1] && mx < rect[0] + rect[2] && my < rect[1] + rect[3] {
                crate::game::redline_platform::ensure(game);
                let mut s = crate::game::redline_platform::current();
                s.show_string = !s.show_string;
                crate::game::redline_platform::commit(game, s);
                crate::game::redline_platform::sync_string(&s);
                // Vanilla's button press sound, at the press, as
                // `AbstractButton.playDownSound` plays it.
                let _ = game.play_local_sound(
                    &::mod_api::SoundPlay::ui("minecraft:ui.button.click"),
                    0,
                );
                *canceled = true;
            }
        }
        return;
    }
    // The title screen: our buttons (or swallowed whole while a takeover
    // preset paints over vanilla); `click_title` says whether the press
    // was consumed, and only then is vanilla kept out of it.
    if screen.id == "title" {
        if crate::game::redline::click_title(game, screen.rect, screen.mouse, button) {
            *canceled = true;
        }
        return;
    }
    if game.mod_screen() != Some(crate::game::redline::ID) {
        return;
    }
    if button == 0 && crate::game::redline::editing() {
        crate::game::redline::edit_click(game, screen.rect, screen.mouse);
    } else {
        crate::game::redline::click(game, screen.rect, screen.mouse, button);
    }
    *canceled = true;
}
