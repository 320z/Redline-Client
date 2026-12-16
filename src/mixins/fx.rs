fn fx(value: Vec<ScreenQuad>, input: &ScreenInputs) -> Vec<ScreenQuad> {
    let (on, fire, block, water, pumpkin, portal, vignette, powder) =
        mod_redline_next::fx_state::strengths();
    if !on {
        return value;
    }
    let mut quads = value;
    let rect = |name: &str| input.sprites.get(name).map(|r| [r.u0, r.v0, r.u1, r.v1]);
    let fire_rect = rect("block/fire_1");
    let pumpkin_rect = rect("misc/pumpkinblur");
    let powder_rect = rect("misc/powder_snow_outline");
    let portal_rect = rect("block/nether_portal");
    let vignette_rect = rect("misc/vignette");
    let water_rect = rect("misc/underwater");
    let dark = 0x19 as f32 / 255.0;
    let fade = |vertices: &mut [ScreenVertex], percent: u8| {
        let f = f32::from(percent) / 100.0;
        for v in vertices.iter_mut() {
            v.color[3] *= f;
        }
    };
    for q in &mut quads {
        let r = q.vertices[0].rect;
        let c = q.vertices[0].color;
        let is_block = q.blend == Blend::Alpha
            && (c[0] - dark).abs() < 0.001
            && (c[1] - c[0]).abs() < 0.001
            && (c[2] - c[0]).abs() < 0.001
            && (c[3] - 1.0).abs() < 0.001;
        if is_block {
            fade(&mut q.vertices, block);
        } else if Some(r) == fire_rect {
            let f = f32::from(fire) / 100.0;
            for v in &mut q.vertices {
                v.pos = [v.pos[0] * f, -1.0 + (v.pos[1] + 1.0) * f, v.pos[2], v.pos[3]];
            }
        } else if Some(r) == water_rect {
            fade(&mut q.vertices, water);
        } else if Some(r) == pumpkin_rect {
            fade(&mut q.vertices, pumpkin);
        } else if Some(r) == powder_rect {
            fade(&mut q.vertices, powder);
        } else if Some(r) == portal_rect {
            fade(&mut q.vertices, portal);
        } else if Some(r) == vignette_rect || q.blend == Blend::Vignette {
            let f = f32::from(vignette) / 100.0;
            for v in &mut q.vertices {
                v.color = [v.color[0] * f, v.color[1] * f, v.color[2] * f, v.color[3]];
            }
        }
    }
    quads
}
