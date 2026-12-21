// Redline's cloth cape: the flat cape quad becomes a ribbon that bends and
// ripples with the player's movement. The vanilla pose still decides where
// the cloth hangs; this only deforms the sheet itself.
//
// The cape is drawn into a scratch buffer first so the pose, UVs, light and
// the back face's outward normal come from exactly the same code vanilla
// uses; the billboard is then rebuilt from those four corners and the vanilla
// copy is not drawn at all.

use crate::mesher::Vertex;
use glam::{Mat4, Vec3};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Rows down the cape and columns across it. Small enough to stay cheap, fine
/// enough that the ripple reads as cloth rather than a bent card.
const ROWS: usize = 24;
const COLS: usize = 6;

/// The back face of the cape cube in texture space (u 1..11/64, v 1..17/32):
/// the only face whose mean UV is near this point.
const BACK_UV: [f32; 2] = [6.0 / 64.0, 9.0 / 32.0];
/// Reject a model whose UVs are nowhere near the cape layout.
const BACK_UV_TOLERANCE: f32 = 0.15;

/// How far the free end trails behind at full sprint, in blocks.
const TRAIL_MAX: f32 = 0.30;
/// Extra ripple at full sprint, in blocks.
const WAVE_MAX: f32 = 0.055;
/// Cloth thickness, in blocks, split evenly around the sheet. About one
/// vanilla cape texel (0.028 blocks): the hem catches the light like fabric
/// instead of vanishing edge-on, without turning the cape into a board.
const SHEET_THICKNESS: f32 = 0.03;
/// The trailing speed that counts as a sprint, in blocks per tick.
const SPRINT_SPEED: f32 = 0.26;
/// Cap the frame delta so a stall cannot kick the springs.
const MAX_DT: f32 = 0.05;

/// A damped spring: the cape follows a target but overshoots a little when it
/// stops, the way cloth does.
#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    velocity: f32,
}

impl Spring {
    fn step(&mut self, target: f32, dt: f32) {
        const STIFFNESS: f32 = 130.0;
        const DAMPING: f32 = 15.0;
        let accel = (target - self.at) * STIFFNESS - self.velocity * DAMPING;
        self.velocity += accel * dt;
        self.at += self.velocity * dt;
    }
}

/// What persists between draws: the clock the wave runs on and the springs.
struct Cloth {
    last: Option<Instant>,
    time: f32,
    trail: Spring,
    sway: Spring,
}

impl Default for Cloth {
    fn default() -> Self {
        Self {
            last: None,
            time: 0.0,
            trail: Spring::default(),
            sway: Spring::default(),
        }
    }
}

thread_local! {
    static CLOTH: std::cell::RefCell<Cloth> = std::cell::RefCell::new(Cloth::default());
}

/// Set by the client each frame. The hook lives in the reusable client library
/// too, where the menu's settings are not compiled, so it reads this flag
/// instead of the settings.
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Draws the cape for `m` as a cloth sheet. Returns false (and leaves `out`
/// alone) when the model is not the cape layout, so vanilla can draw it.
pub fn submit(
    m: &crate::mobs::Mob,
    alpha: f32,
    base: Mat4,
    uv: [f32; 4],
    light: u32,
    data: &crate::mobs::MobData,
    out: &mut Vec<Vertex>,
) -> bool {
    let Some(model) = m.kind.layer("player#cape") else {
        return false;
    };
    let state = crate::mobs::anim::state(m, alpha);
    let mut poses = crate::mobs::anim::Poses::new(model);
    crate::mobs::anim::setup(m, &state, &mut poses, &data.animations);

    let a = f64::from(alpha);
    let at = [
        m.previous.x + (m.position.x - m.previous.x) * a,
        m.previous.y + (m.position.y - m.previous.y) * a,
        m.previous.z + (m.position.z - m.previous.z) * a,
    ];
    let body = m.previous_body_yaw
        + crate::mobs::living::wrap(m.body_yaw - m.previous_body_yaw) * alpha;
    // LivingEntityRenderState.fallFlyingScale.
    let ticks = m.extra.fall_fly_ticks as f32 + alpha;
    let gliding = (ticks * ticks / 100.0).clamp(0.0, 1.0);
    let [flap, lean, lean2] = m.extra.avatar.cape(alpha, at, body, gliding);

    // The same rotation `CapeLayer.submit` gives the cape part.
    let pose = poses.get("cape");
    let by = glam::Quat::from_rotation_y(-std::f32::consts::PI)
        * glam::Quat::from_rotation_x((6.0 + lean / 2.0 + flap).to_radians())
        * glam::Quat::from_rotation_z((lean2 / 2.0).to_radians())
        * glam::Quat::from_rotation_y((180.0 - lean2 / 2.0).to_radians());
    let now = glam::Quat::from_euler(glam::EulerRot::ZYX, pose[5], pose[4], pose[3]);
    let (z, y, x) = (now * by).to_euler(glam::EulerRot::ZYX);
    (pose[3], pose[4], pose[5]) = (x, y, z);

    // One draw gives the posed corners, their atlas UVs and the back face's
    // outward normal. The whole cube is discarded: the sheet below replaces it.
    let mut scratch = Vec::with_capacity(24);
    crate::mobs::render::draw(model, base, &poses, uv, 0xFFFF_FFFF, light, 0, &mut scratch);
    let Some(quad) = back_quad(&scratch, uv) else {
        return false;
    };

    // Corners in perimeter order. `top` is the edge the cape hangs from: the
    // top of the cape texture, whatever the pose is doing.
    let top = if quad.fraction[0][1] + quad.fraction[1][1]
        <= quad.fraction[2][1] + quad.fraction[3][1]
    {
        (0, 1, 3, 2)
    } else {
        (3, 2, 0, 1)
    };

    let now = Instant::now();
    let (time, drive, trail, sway) = CLOTH.with_borrow_mut(|cloth| {
        let dt = cloth
            .last
            .map(|then| (now - then).as_secs_f32().min(MAX_DT))
            .unwrap_or(0.016);
        cloth.last = Some(now);
        cloth.time += dt;

        let speed = (m.velocity.x * m.velocity.x + m.velocity.z * m.velocity.z).sqrt() as f32;
        let drive = (speed / SPRINT_SPEED)
            .max(if m.extra.sprinting { 0.9 } else { 0.0 })
            .clamp(0.0, 1.5);
        let turn =
            ((m.yaw - m.previous_yaw) * std::f32::consts::PI / 180.0).clamp(-0.4, 0.4);
        let free = 1.0 - gliding * 0.7;
        cloth.trail.step(TRAIL_MAX * drive * free, dt);
        cloth
            .sway
            .step((turn * 0.5).clamp(-0.18, 0.18) * (1.0 - gliding), dt);
        (cloth.time, drive, cloth.trail.at, cloth.sway.at)
    });

    let across = (quad.position[top.1] - quad.position[top.0]).normalize_or_zero();
    let outward = quad.normal.normalize_or_zero();
    let free = 1.0 - gliding * 0.7;
    let wave_amp = WAVE_MAX * (0.2 + 0.8 * drive.clamp(0.0, 1.0)) * free;
    let gait_phase = (m.extra.avatar.walk_dist * 2.2).rem_euclid(std::f32::consts::TAU);

    let stride = COLS + 1;
    let mut points = vec![Vec3::ZERO; (ROWS + 1) * stride];
    let mut texcoords = vec![[0.0f32; 2]; (ROWS + 1) * stride];
    for row in 0..=ROWS {
        let down = row as f32 / ROWS as f32;
        for col in 0..=COLS {
            let side = col as f32 / COLS as f32;
            let base_point = bilerp(
                quad.position[top.0],
                quad.position[top.1],
                quad.position[top.3],
                quad.position[top.2],
                side,
                down,
            );
            let tex = bilerp2(
                quad.atlas[top.0],
                quad.atlas[top.1],
                quad.atlas[top.3],
                quad.atlas[top.2],
                side,
                down,
            );
            // The wave travels down the cape, so the bottom moves after the top.
            let phase = time * 5.0 + gait_phase - down * 5.0 + side * 2.2;
            let ripple = (time * 9.3 + down * 7.0 - side * 3.4).sin() * 0.010 * down * down;
            let bend = trail * down.powf(1.25);
            let wave = wave_amp * phase.sin() * down.powf(1.4);
            let swing = sway * down.powf(1.4) * (1.0 - 0.25 * down);
            let index = row * stride + col;
            points[index] = base_point + outward * (bend + wave + ripple) + across * swing;
            texcoords[index] = tex;
        }
    }

    // Smooth normals: each vertex averages the cells that touch it, then is
    // turned to agree with the cape's outward side.
    let mut cells = vec![Vec3::ZERO; ROWS * COLS];
    for row in 0..ROWS {
        for col in 0..COLS {
            let q0 = points[row * stride + col];
            let q1 = points[row * stride + col + 1];
            let q2 = points[(row + 1) * stride + col + 1];
            let q3 = points[(row + 1) * stride + col];
            // Average the quad's two triangles so a bent cell shades evenly
            // instead of picking up the diagonal.
            let n1 = (q1 - q0).cross(q2 - q0);
            let n2 = (q2 - q0).cross(q3 - q0);
            let mut normal = (n1 + n2).normalize_or_zero();
            if normal.dot(outward) < 0.0 {
                normal = -normal;
            }
            cells[row * COLS + col] = normal;
        }
    }
    let mut normals = vec![Vec3::ZERO; (ROWS + 1) * stride];
    for row in 0..ROWS {
        for col in 0..COLS {
            let normal = cells[row * COLS + col];
            for (dr, dc) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                normals[(row + dr) * stride + col + dc] += normal;
            }
        }
    }
    for normal in &mut normals {
        *normal = normal.normalize_or_zero();
        if *normal == Vec3::ZERO {
            *normal = outward;
        }
    }

    let half = SHEET_THICKNESS * 0.5;
    // Two layers, one offset each way along the sheet normal, joined by a rim
    // around the border: the cape gets a real edge instead of a zero-width
    // plane. Both keep `w = -127`, so the light works from either side.
    for side in [1.0f32, -1.0] {
        for row in 0..ROWS {
            for col in 0..COLS {
                let corners = [
                    row * stride + col,
                    row * stride + col + 1,
                    (row + 1) * stride + col + 1,
                    (row + 1) * stride + col,
                ];
                // The inner layer winds the other way: its outside is the side
                // the camera sees through the open shell.
                let order = if side > 0.0 {
                    [0usize, 1, 2, 3]
                } else {
                    [0, 3, 2, 1]
                };
                for corner in order {
                    let index = corners[corner];
                    push_vertex(
                        out,
                        points[index] + normals[index] * (half * side),
                        texcoords[index],
                        normals[index] * side,
                        light,
                    );
                }
            }
        }
    }

    // Rim quads close the shell along the four borders, textured with the
    // edge texel so the seam reads as the cloth folding over.
    let mut rim = |a: usize, b: usize| {
        let tangent = points[b] - points[a];
        let normal = (normals[a] + normals[b]).normalize_or_zero();
        let side = normal.cross(tangent).normalize_or_zero();
        push_vertex(out, points[a] + normals[a] * half, texcoords[a], side, light);
        push_vertex(out, points[b] + normals[b] * half, texcoords[b], side, light);
        push_vertex(out, points[b] - normals[b] * half, texcoords[b], side, light);
        push_vertex(out, points[a] - normals[a] * half, texcoords[a], side, light);
    };
    for col in 0..COLS {
        rim(col, col + 1);
        rim(ROWS * stride + col, ROWS * stride + col + 1);
    }
    for row in 0..ROWS {
        rim(row * stride, (row + 1) * stride);
        rim(row * stride + COLS, (row + 1) * stride + COLS);
    }
    true
}

/// One cape vertex: position, atlas UV, light, and the packed two-sided
/// normal (`w = -127`).
fn push_vertex(out: &mut Vec<Vertex>, pos: Vec3, uv: [f32; 2], normal: Vec3, light: u32) {
    out.push(Vertex {
        pos: pos.to_array(),
        uv,
        layer: 0,
        color: 0xFFFF_FFFF,
        light,
        normal: [
            (normal.x * 127.0) as i8,
            (normal.y * 127.0) as i8,
            (normal.z * 127.0) as i8,
            -127,
        ],
        glint_uv: [0.0, 0.0],
    });
}

/// The cape's back face from a scratch draw: its four corners in perimeter
/// order, their atlas UVs, the texture-space fractions and the outward normal.
struct BackQuad {
    position: [Vec3; 4],
    atlas: [[f32; 2]; 4],
    fraction: [[f32; 2]; 4],
    normal: Vec3,
}

fn back_quad(vertices: &[Vertex], rect: [f32; 4]) -> Option<BackQuad> {
    let width = rect[2] - rect[0];
    let height = rect[3] - rect[1];
    if vertices.len() < 4 || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let mut best = None;
    let mut best_distance = f32::MAX;
    for (group, quad) in vertices.chunks_exact(4).enumerate() {
        let mut sum = [0.0f32; 2];
        for vertex in quad {
            sum[0] += (vertex.uv[0] - rect[0]) / width;
            sum[1] += (vertex.uv[1] - rect[1]) / height;
        }
        let mean = [sum[0] / 4.0, sum[1] / 4.0];
        let distance = (mean[0] - BACK_UV[0]).abs() + (mean[1] - BACK_UV[1]).abs();
        if distance < best_distance {
            best_distance = distance;
            best = Some(group);
        }
    }
    let group = best?;
    if best_distance > BACK_UV_TOLERANCE {
        return None;
    }
    let quad = &vertices[group * 4..group * 4 + 4];

    let mut position = [Vec3::ZERO; 4];
    let mut atlas = [[0.0f32; 2]; 4];
    let mut fraction = [[0.0f32; 2]; 4];
    for (i, vertex) in quad.iter().enumerate() {
        position[i] = Vec3::from_array(vertex.pos);
        atlas[i] = vertex.uv;
        fraction[i] = [
            (vertex.uv[0] - rect[0]) / width,
            (vertex.uv[1] - rect[1]) / height,
        ];
    }
    let normal = Vec3::new(
        f32::from(quad[0].normal[0]) / 127.0,
        f32::from(quad[0].normal[1]) / 127.0,
        f32::from(quad[0].normal[2]) / 127.0,
    )
    .normalize_or_zero();

    Some(BackQuad {
        position,
        atlas,
        fraction,
        normal,
    })
}

/// Bilinear point on the quad: `across` runs along one edge, `down` toward
/// the opposite one.
fn bilerp(a: Vec3, b: Vec3, c: Vec3, d: Vec3, across: f32, down: f32) -> Vec3 {
    let top = a.lerp(b, across);
    let bottom = d.lerp(c, across);
    top.lerp(bottom, down)
}

/// The same bilinear blend for a texture coordinate pair.
fn bilerp2(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], across: f32, down: f32) -> [f32; 2] {
    [
        a[0] + (b[0] - a[0]) * across + (d[0] - a[0]) * down
            + (a[0] - b[0] + c[0] - d[0]) * across * down,
        a[1] + (b[1] - a[1]) * across + (d[1] - a[1]) * down
            + (a[1] - b[1] + c[1] - d[1]) * across * down,
    ]
}
