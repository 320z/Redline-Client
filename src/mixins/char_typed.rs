// Real typed characters (including Cyrillic and IME commits) over
// Redline's own screen.
//
// The key hook no longer synthesizes characters from key names: it
// claims the press (and handles the controls), while the characters
// themselves arrive here, once per printable character, after the
// key acted. Cancelling drops exactly that character, so our fields
// are the only sink — vanilla screens never reach this (the
// mod-screen gate), and there is no focused engine box on our screen
// to double-type into. Controls (Backspace, Enter, …) never arrive
// here; they stay keys in `redline::key`.
fn redline_char_typed(
    game: &crate::game::Game<'_>,
    screen: &::mod_api::ScreenView<'_>,
    c: char,
    modifiers: u32,
    field: &mut Option<::mod_api::client::widgets::TextEdit>,
    canceled: &mut bool,
) {
    let _ = (screen, field);
    if game.mod_screen() != Some(crate::game::redline::ID) {
        return;
    }
    if crate::game::redline::char_typed(c, modifiers) {
        *canceled = true;
    }
}
