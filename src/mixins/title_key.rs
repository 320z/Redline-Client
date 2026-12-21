// Keys over the custom title screen: while a takeover preset paints over
// vanilla, the navigation keys that drive its (invisible) button focus and
// confirm go no further — the cancelled press returns before the game's
// keyboard-focus handling ever sees it. Repeats are cancelled along with
// the press that raised them, so holding Tab cannot cycle hidden focus.
// In the vanilla preset nothing is cancelled: vanilla's own focus ring is
// right there on screen, doing its job.
fn redline_title_key(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    key: &str,
    repeat: bool,
    modifiers: u32,
    canceled: &mut bool,
) {
    let _ = (game, repeat, modifiers);
    if screen.id != "title" {
        return;
    }
    if !crate::game::redline::title_takeover() {
        return;
    }
    if matches!(
        key,
        "key.keyboard.tab"
            | "key.keyboard.enter"
            | "key.keyboard.keypad.enter"
            | "key.keyboard.space"
            | "key.keyboard.up"
            | "key.keyboard.down"
            | "key.keyboard.left"
            | "key.keyboard.right"
    ) {
        *canceled = true;
    }
}
