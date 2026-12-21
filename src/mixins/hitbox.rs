// A clean box: when the style is on, the entity and size hitboxes that
// vanilla would draw through `Gizmos` are drawn in the module's colour and
// width instead, with the eye slab and view arrow only when asked for.
// When the style is off, the calls below are the vanilla `Gizmos` calls
// untouched. The body is `Game::debug_gizmos` from c666da0 verbatim apart from that
// routing (and `game.` for the receiver the binding hands in). Mob-motion
// views route through the clean box when the style is on (their vehicle
// slab / server-double-box extras are drawn only in vanilla mode).
fn debug_gizmos(
    game: &crate::game::Game<'_>,
    alpha: f32,
    camera: [f64; 3],
    show_entity_hitboxes: bool,
) -> Gizmos {
    // The routed draws: vanilla when the style is off, the clean box when on.
    fn entity_box(
        g: &mut crate::gizmos::Gizmos,
        min: [f64; 3],
        max: [f64; 3],
        position: [f64; 3],
        eye_height: f32,
        living: bool,
        view: (f32, f32),
    ) {
        let style = mod_redline_next::hitbox_state::style();
        if !style.on {
            g.entity_box(min, max, position, eye_height, living, view);
            return;
        }
        let width = 2.5 * f32::from(style.percent) / 100.0;
        g.cuboid(min, max, style.color, width);
        if living && style.eye {
            let eye = min[1] + f64::from(eye_height);
            // `EntityHitboxDebugRenderer` draws a one-centimetre slab at eye level.
            let d = 0.009999999776482582;
            g.cuboid(
                [min[0], eye - d, min[2]],
                [max[0], eye + d, max[2]],
                style.color,
                width,
            );
        }
        if style.arrow {
            let eye = [
                position[0],
                position[1] + f64::from(eye_height),
                position[2],
            ];
            let v = crate::gizmos::view_vector(view.0, view.1);
            let end = [
                eye[0] + v[0] * 2.0,
                eye[1] + v[1] * 2.0,
                eye[2] + v[2] * 2.0,
            ];
            g.arrow(eye, end, style.color, width);
        }
    }
    fn hitbox(
        g: &mut crate::gizmos::Gizmos,
        position: [f64; 3],
        size: (f32, f32),
        eye_height: f32,
        living: bool,
        view: (f32, f32),
    ) {
        let style = mod_redline_next::hitbox_state::style();
        if !style.on {
            g.hitbox(position, size, eye_height, living, view);
            return;
        }
        // The box `Gizmos::hitbox` would draw, recomputed so it can be
        // drawn in the clean style.
        let half = f64::from(size.0) / 2.0;
        let min = [position[0] - half, position[1], position[2] - half];
        let max = [
            position[0] + half,
            position[1] + f64::from(size.1),
            position[2] + half,
        ];
        let width = 2.5 * f32::from(style.percent) / 100.0;
        g.cuboid(min, max, style.color, width);
        if living && style.eye {
            let eye = min[1] + f64::from(eye_height);
            let d = 0.009999999776482582;
            g.cuboid(
                [min[0], eye - d, min[2]],
                [max[0], eye + d, max[2]],
                style.color,
                width,
            );
        }
        if style.arrow {
            let eye = [
                position[0],
                position[1] + f64::from(eye_height),
                position[2],
            ];
            let v = crate::gizmos::view_vector(view.0, view.1);
            let end = [
                eye[0] + v[0] * 2.0,
                eye[1] + v[1] * 2.0,
                eye[2] + v[2] * 2.0,
            ];
            g.arrow(eye, end, style.color, width);
        }
    }
    let mut g = Gizmos::default();
    game.bounding_box_gizmos(camera, &mut g);
    game.debug_renderer_gizmos(&mut g);
    if game.debug_entry("chunk_borders")
        && let Some(p) = &game.player
    {
        let block = [
            p.position.x.floor() as i32,
            p.position.y.floor() as i32,
            p.position.z.floor() as i32,
        ];
        let min_y = game.world.bottom_y();
        g.chunk_borders(block, min_y, min_y + game.world.layout().height() - 1);
    }
    if show_entity_hitboxes {
        let singleplayer_server = game.has_singleplayer_server();
        let show_local_server = show_local_server_entity_hitboxes();
        game.for_each_debug_hitbox(alpha, |_, _, part_of, shape| {
            let [min, max] = shape.bounds;
            if part_of.is_some() {
                draw_dragon_part(&mut g, shape.bounds);
            } else if let Some(delta) = shape.mob_motion {
                for view in mob_hitbox_views(
                    min,
                    max,
                    shape.position,
                    shape.eye,
                    shape.view,
                    delta,
                    shape.vehicle_slab,
                    singleplayer_server,
                    show_local_server,
                ) {
                    if mod_redline_next::hitbox_state::style().on {
                        entity_box(
                            &mut g,
                            view.min,
                            view.max,
                            view.position,
                            view.eye_height,
                            view.living,
                            view.view,
                        );
                    } else {
                        g.show_hitboxes(&view);
                    }
                }
            } else {
                entity_box(
                    &mut g,
                    min,
                    max,
                    shape.position,
                    shape.eye,
                    shape.living,
                    shape.view,
                );
            }
        });
    }
    g
}
