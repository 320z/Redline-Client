// The fake vanilla "Show String: ON/OFF" button over the resource pack
// page (Options > Resource Packs), drawn after the page itself (the
// screen render post hook): a third footer button left of "Open Pack
// Folder", on the same row. The rect — packs-page detection and footer
// geometry — comes from `redline_platform::show_string_button_rect`,
// shared with the click handling in clicks.rs.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that
// opens with a file attribute, and a `//!` doc comment is one.
fn redline_packs_screen(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    screen: &::mod_api::ScreenView<'_>,
) {
    // The vanilla button sprite's GUI size and nine-slice border (its
    // `button.png.mcmeta`: nine_slice, width 200, height 20, border 3).
    // In the GUI atlas it is keyed with its full resource path,
    // `gui/sprites/widget/button` — the short `widget/button` name is
    // only the screen painter's sprite id, which that painter resolves
    // to the atlas key; `native_sprite` looks the key up exactly.
    const SPRITE_GUI_W: f32 = 200.0;
    const SPRITE_GUI_H: f32 = 20.0;
    const SPRITE_BORDER: f32 = 3.0;
    if screen.id != "options" {
        return;
    }
    let Some(rect) = crate::game::redline_platform::show_string_button_rect(game, screen.rect)
    else {
        return;
    };
    crate::game::redline_platform::ensure(game);
    let settings = crate::game::redline_platform::current();
    crate::game::redline_platform::sync_string(&settings);
    let label = if settings.language == 1 {
        if settings.show_string {
            "Show String: ВКЛ"
        } else {
            "Show String: ВЫКЛ"
        }
    } else if settings.show_string {
        "Show String: ON"
    } else {
        "Show String: OFF"
    };
    let [x, y, width, height] = rect;
    let [mx, my] = screen.mouse;
    let hovered = mx >= x && my >= y && mx < x + width && my < y + height;
    let sprite = if hovered {
        "gui/sprites/widget/button_highlighted"
    } else {
        "gui/sprites/widget/button"
    };
    // Nine-slice the button texture: fixed 3px borders, the middle
    // drawn at its natural size from its first tile, exactly as the
    // game's own button painter slices it. A plain stretch would
    // squash the corners against the neighbouring footer buttons.
    if let Some([tex_w, tex_h]) = game.gui_sprite_pixels(sprite) {
        let scale_x = tex_w / SPRITE_GUI_W;
        let scale_y = tex_h / SPRITE_GUI_H;
        let border_x = SPRITE_BORDER * scale_x;
        let border_y = SPRITE_BORDER * scale_y;
        // (destination origin, source origin, destination size) per
        // column/row segment: left/border, middle, right/border.
        let cols = [
            (x, 0.0, SPRITE_BORDER),
            (x + SPRITE_BORDER, border_x, width - 2.0 * SPRITE_BORDER),
            (x + width - SPRITE_BORDER, tex_w - border_x, SPRITE_BORDER),
        ];
        let rows = [
            (y, 0.0, SPRITE_BORDER),
            (y + SPRITE_BORDER, border_y, height - 2.0 * SPRITE_BORDER),
            (y + height - SPRITE_BORDER, tex_h - border_y, SPRITE_BORDER),
        ];
        for (dst_x, src_x, dst_w) in cols {
            for (dst_y, src_y, dst_h) in rows {
                let _ = game.native_sprite(
                    batch,
                    sprite,
                    [src_x, src_y, dst_w * scale_x, dst_h * scale_y],
                    [dst_x, dst_y, dst_w, dst_h],
                    None,
                );
            }
        }
    }
    // Centred like vanilla's own button label: horizontally by the font's
    // width, vertically with the 9px line centred in the 20px button.
    let label_w = game.gui.atlas.font.width(label);
    game.native_text(
        batch,
        label,
        [
            x + (width - label_w) * 0.5,
            y + (height - 9.0) * 0.5 + 1.0,
        ],
        0xFFFF_FFFF,
        true,
    );
}
