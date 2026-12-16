// A clean box: when the style is on, the entity and size hitboxes that
// vanilla would draw through `Gizmos` are drawn in the module's colour and
// width instead, with the eye slab and view arrow only when asked for.
// When the style is off, the calls below are the vanilla `Gizmos` calls
// untouched. The body is `Game::debug_gizmos` from Nov 22 verbatim apart
// from that routing (and `game.` for the receiver the binding hands in).
fn debug_gizmos(
    game: &crate::game::Game<'_>,
    alpha: f32,
    camera: [f64; 3],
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
    if !game.debug_entry("entity_hitboxes") {
        return g;
    }
    let lerp = |a: f64, b: f64| a + f64::from(alpha) * (b - a);
    let lerpf = |a: f32, b: f32| a + alpha * (b - a);
    for m in game.mobs.iter() {
        if m.removed || m.is_invisible() {
            continue;
        }
        let pos = [
            lerp(m.previous.x, m.position.x),
            lerp(m.previous.y, m.position.y),
            lerp(m.previous.z, m.position.z),
        ];
        let view = (
            lerpf(m.previous_head_pitch, m.head_pitch),
            lerpf(m.previous_head_yaw, m.head_yaw),
        );
        // `EntityHitboxDebugRenderer.showHitboxes` draws the entity's AABB,
        // not its dimensions: an open shulker's box grows past the 1x1x1
        // that its width and height describe.
        let b = m.bounds_at(Vec3::new(pos[0], pos[1], pos[2]));
        let (min, max) = (b.min_position(), b.max_position());
        entity_box(&mut g, 
            [min.x, min.y, min.z],
            [max.x, max.y, max.z],
            pos,
            m.eye_height() as f32,
            true,
            view,
        );
    }
    for item in &game.dropped {
        let pos = [
            lerp(item.previous.x, item.position.x),
            lerp(item.previous.y, item.position.y),
            lerp(item.previous.z, item.position.z),
        ];
        // EntityType.ITEM: 0.25 by 0.25, eyes at 0.2125.
        hitbox(&mut g, pos, (0.25, 0.25), 0.2125, false, (0.0, 0.0));
    }
    // The other entities (EntityTypes sizes; eyes at 0.85 of the height
    // unless the type sets one). `at` is the interpolated position.
    let at = |previous: Vec3, now: Vec3| {
        [
            lerp(previous.x, now.x),
            lerp(previous.y, now.y),
            lerp(previous.z, now.z),
        ]
    };
    for p in &game.paintings {
        let (min, max) = p.bounds();
        let centre = std::array::from_fn(|i| (min[i] + max[i]) / 2.0);
        entity_box(&mut g, min, max, centre, 0.425, false, step_view(p.step()));
    }
    for f in game.item_frames.iter().filter(|f| !f.invisible) {
        let (min, max) = f.bounds();
        let centre = std::array::from_fn(|i| (min[i] + max[i]) / 2.0);
        entity_box(&mut g, min, max, centre, 0.0, false, step_view(f.step()));
    }
    for c in &game.cushions {
        let (min, max) = c.bounds();
        let p = c.position;
        entity_box(&mut g, min, max, [p.x, p.y, p.z], 0.2125, false, (0.0, c.yaw));
    }
    // Interaction: EntityDimensions.scalable(width, height), so its eyes
    // are at 0.85 of the height. Its rotation is not kept here.
    for i in game.interactions.values() {
        let b = i.bounds();
        let p = i.position;
        entity_box(&mut g, 
            [b.min(Axis::X), b.min(Axis::Y), b.min(Axis::Z)],
            [b.max(Axis::X), b.max(Axis::Y), b.max(Axis::Z)],
            [p.x, p.y, p.z],
            i.height.max(0.0) * 0.85,
            false,
            (0.0, 0.0),
        );
    }
    for a in game.armor_stands.iter().filter(|a| !a.invisible) {
        // ArmorStand.getDimensions: a marker has none, a small one is
        // half scale with its eyes at 0.9875.
        let (size, eye) = match (a.marker, a.small) {
            (true, _) => ((0.0, 0.0), 0.0),
            (_, true) => ((0.25, 0.9875), 0.9875),
            _ => ((0.5, 1.975), 1.7775),
        };
        hitbox(&mut g, 
            at(a.previous, a.position),
            size,
            eye,
            true,
            (0.0, a.render_yaw(alpha)),
        );
    }
    for b in &game.boats {
        let h = super::boats::HEIGHT as f32;
        hitbox(&mut g, 
            at(b.previous, b.position),
            (super::boats::WIDTH as f32, h),
            h,
            false,
            (0.0, b.yaw),
        );
    }
    for c in &game.carts {
        let (w, h) = (
            super::minecarts::WIDTH as f32,
            super::minecarts::HEIGHT as f32,
        );
        hitbox(&mut g, 
            at(c.previous, c.position),
            (w, h),
            h * 0.85,
            false,
            (0.0, c.yaw),
        );
    }
    for o in &game.orbs {
        hitbox(&mut g, 
            at(o.previous, o.position),
            (0.5, 0.5),
            0.425,
            false,
            (0.0, 0.0),
        );
    }
    for f in &game.falling {
        hitbox(&mut g, 
            at(f.previous, f.position),
            (0.98, 0.98),
            0.833,
            false,
            (0.0, 0.0),
        );
    }
    for t in &game.tnts {
        hitbox(&mut g, 
            at(t.previous, t.position),
            (0.98, 0.98),
            0.15,
            false,
            (0.0, 0.0),
        );
    }
    for c in &game.crystals {
        let p = c.position;
        hitbox(&mut g, [p.x, p.y, p.z], (2.0, 2.0), 1.7, false, (0.0, 0.0));
    }
    for p in &game.creatures.projectiles {
        use horizon_client::projectiles::ProjectileKind as K;
        let (size, eye) = match p.kind {
            K::Arrow { .. } | K::Trident => (0.5, 0.13),
            K::Snowball
            | K::Egg
            | K::EnderPearl
            | K::LlamaSpit
            | K::Potion { .. }
            | K::ExperienceBottle
            | K::Thrown(_) => (0.25, 0.2125),
            K::SmallFireball | K::ShulkerBullet { .. } | K::WitherSkull { .. } => {
                (0.3125, 0.265_625)
            }
            K::WindCharge | K::BreezeWindCharge => (0.3125, 0.0),
            K::LargeFireball { .. } | K::DragonFireball => (1.0, 0.85),
        };
        hitbox(&mut g, 
            at(p.previous, p.position),
            (size, size),
            eye,
            false,
            (p.pitch, p.yaw),
        );
    }
    for t in &game.tridents {
        hitbox(&mut g, 
            at(t.previous, t.position),
            (0.5, 0.5),
            0.13,
            false,
            (t.pitch, t.yaw),
        );
    }
    // EntityType.EYE_OF_ENDER: 0.25 by 0.25, never turned.
    for (previous, now) in game.end.eye_motions() {
        let v = |p: glam::DVec3| Vec3::new(p.x, p.y, p.z);
        hitbox(&mut g, 
            at(v(previous), v(now)),
            (0.25, 0.25),
            0.2125,
            false,
            (0.0, 0.0),
        );
    }
    for r in &game.rockets {
        // Projectile.updateRotation: the look follows the motion.
        let v = r.velocity;
        let yaw = v.x.atan2(v.z).to_degrees() as f32;
        let pitch = v.y.atan2(v.x.hypot(v.z)).to_degrees() as f32;
        hitbox(&mut g, 
            at(r.previous, r.position),
            (0.25, 0.25),
            0.2125,
            false,
            (pitch, yaw),
        );
    }
    for h in game
        .hook
        .iter()
        .map(|h| (h.previous, h.position))
        .chain(game.remote_hooks.iter().map(|h| (h.previous, h.position)))
    {
        hitbox(&mut g, at(h.0, h.1), (0.25, 0.25), 0.2125, false, (0.0, 0.0));
    }
    for b in &game.bolts {
        hitbox(&mut g, b.at, (0.0, 0.0), 0.0, false, (0.0, 0.0));
    }
    // AreaEffectCloud.getDimensions: diameter follows synced radius,
    // height is 0.5; EntityDimensions.scalable gives eyes at 85% height.
    for c in &game.potions.clouds {
        hitbox(&mut g, c.at, (c.radius * 2.0, 0.5), 0.425, false, (0.0, 0.0));
    }
    // The dragon: 16 by 8, a living entity; its parts follow.
    if let Some(d) = game.dragon.as_ref() {
        hitbox(&mut g, 
            at(d.previous, d.position),
            (16.0, 8.0),
            6.8,
            true,
            (0.0, d.yaw),
        );
    }
    // The dragon's parts.
    for (id, b) in game.special_targets() {
        if (super::dragon::SPECIAL..super::dragon::SPECIAL + 8).contains(&id) {
            g.cuboid(
                [b.min(Axis::X), b.min(Axis::Y), b.min(Axis::Z)],
                [b.max(Axis::X), b.max(Axis::Y), b.max(Axis::Z)],
                horizon_client::gizmos::DRAGON_PART,
                horizon_client::gizmos::STROKE_WIDTH,
            );
        }
    }
    // The player's own, unless the camera is in its head.
    if !game.camera_type.is_first_person()
        && let Some(p) = &game.player
    {
        let d = p.dimensions;
        let pos = [
            lerp(game.previous_position.x, p.position.x),
            lerp(game.previous_position.y, p.position.y),
            lerp(game.previous_position.z, p.position.z),
        ];
        hitbox(&mut g, 
            pos,
            (d.width, d.height),
            d.eye_height,
            true,
            (game.pitch, game.yaw),
        );
    }
    g
}
