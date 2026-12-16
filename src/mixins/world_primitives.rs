// Waypoint shapes in the world, depth tested as the primitives say.
// Wraps the submit call inside `fill_world_geometry`, which runs after
// `draw.reset()`: a HEAD hook on `fill_world_geometry` pushed lines that
// the reset then wiped. Title views return before the submit site, and
// `draw_world` itself gates on a live player, so no title check is
// needed here (the wrapper also refuses extra context bindings).
fn redline_world(
    game: &mut Game<'_>,
    view: &mod_api::WorldRenderView,
    draw: &mut crate::world_geometry::WorldGeometry,
    operation: impl FnOnce(&mut Game<'_>, &mod_api::WorldRenderView, &mut crate::world_geometry::WorldGeometry) -> (),
) {
    // The box corners in binary order: x is the low bit, then y, then z.
    fn corners(min: [f64; 3], max: [f64; 3]) -> [[f64; 3]; 8] {
        [
            [min[0], min[1], min[2]],
            [max[0], min[1], min[2]],
            [max[0], max[1], min[2]],
            [min[0], max[1], min[2]],
            [min[0], min[1], max[2]],
            [max[0], min[1], max[2]],
            [max[0], max[1], max[2]],
            [min[0], max[1], max[2]],
        ]
    }
    // The twelve box edges, as pairs of corner indices differing in one axis.
    const EDGES: [(usize, usize); 12] = [
        (0, 1),
        (1, 5),
        (5, 4),
        (4, 0),
        (3, 2),
        (2, 6),
        (6, 7),
        (7, 3),
        (0, 3),
        (1, 2),
        (5, 6),
        (4, 7),
    ];
    // The six box faces, as cycles of corner indices.
    const FACES: [(usize, usize, usize, usize); 6] = [
        (0, 1, 2, 3),
        (4, 5, 6, 7),
        (0, 4, 7, 3),
        (1, 2, 6, 5),
        (0, 1, 5, 4),
        (3, 2, 6, 7),
    ];
    let mut prims = crate::world_primitives::WorldPrimitives::default();
    crate::game::redline::draw_world(game, &mut prims);
    let mut lines = Vec::new();
    let mut quads = Vec::new();
    for prim in prims.iter() {
        let depth = if prim.through_walls {
            ::mod_api::WorldDepth::ThroughWalls
        } else {
            ::mod_api::WorldDepth::Tested
        };
        match &prim.shape {
            crate::world_primitives::PrimitiveShape::Line {
                from,
                to,
                color,
                width,
            } => {
                lines.push(::mod_api::WorldLine::new(
                    *from, *to, *color, *width, depth,
                ));
            }
            crate::world_primitives::PrimitiveShape::BoxOutline {
                min,
                max,
                color,
                width,
            } => {
                let c = corners(*min, *max);
                for &(a, b) in &EDGES {
                    lines.push(::mod_api::WorldLine::new(
                        c[a], c[b], *color, *width, depth,
                    ));
                }
            }
            crate::world_primitives::PrimitiveShape::FilledBox { min, max, color } => {
                let c = corners(*min, *max);
                for &(a, b, d, e) in &FACES {
                    quads.push(::mod_api::WorldQuad::new(
                        [c[a], c[b], c[d], c[e]],
                        *color,
                        depth,
                    ));
                }
            }
            _ => {}
        }
    }
    operation(game, view, &mut *draw);
    if !lines.is_empty() {
        if let Err(e) = draw.lines(&lines) {
            eprintln!("redline world: lines refused {e:?}");
        }
    }
    if !quads.is_empty() {
        if let Err(e) = draw.quads(&quads) {
            eprintln!("redline world: quads refused {e:?}");
        }
    }
}
