use rayon::prelude::*;
use std::io::Write;

#[derive(Clone, Copy)]
struct V3 {
    x: f64,
    y: f64,
    z: f64,
}

fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}
fn add(a: V3, b: V3) -> V3 {
    v3(a.x + b.x, a.y + b.y, a.z + b.z)
}
fn sub(a: V3, b: V3) -> V3 {
    v3(a.x - b.x, a.y - b.y, a.z - b.z)
}
fn scale(a: V3, s: f64) -> V3 {
    v3(a.x * s, a.y * s, a.z * s)
}
fn dot(a: V3, b: V3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
fn cross(a: V3, b: V3) -> V3 {
    v3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
fn norm(a: V3) -> V3 {
    scale(a, 1.0 / dot(a, a).sqrt())
}
fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.clamp(lo, hi)
}
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn mix3(a: V3, b: V3, t: f64) -> V3 {
    v3(mix(a.x, b.x, t), mix(a.y, b.y, t), mix(a.z, b.z, t))
}
fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn fract(x: f64) -> f64 {
    x - x.floor()
}
fn hash(ix: f64, iz: f64) -> f64 {
    fract((ix * 127.1 + iz * 311.7).sin() * 43758.5453)
}
fn noise(x: f64, z: f64) -> f64 {
    let ix = x.floor();
    let iz = z.floor();
    let fx = x - ix;
    let fz = z - iz;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash(ix, iz);
    let b = hash(ix + 1.0, iz);
    let c = hash(ix, iz + 1.0);
    let d = hash(ix + 1.0, iz + 1.0);
    mix(mix(a, b, ux), mix(c, d, ux), uz)
}
fn fbm(x: f64, z: f64) -> f64 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let (mut px, mut pz) = (x, z);
    for _ in 0..3 {
        sum += amp * noise(px, pz);
        px = px * 2.03 + 11.3;
        pz = pz * 2.03 + 7.1;
        amp *= 0.5;
    }
    sum
}
fn ridge(x: f64, z: f64) -> f64 {
    let r = 1.0 - (2.0 * fbm(x, z) - 1.0).abs();
    r * r
}
fn height(x: f64, z: f64) -> f64 {
    let bend = (z * 0.045).sin() * 4.0;
    let ax = (x - bend).abs();
    let valley = smoothstep(3.5, 15.0, ax);
    let m = mix(
        fbm(x * 0.055 + 7.0, z * 0.055),
        ridge(x * 0.055 + 7.0, z * 0.055),
        0.62,
    );
    let detail = noise(x * 0.35, z * 0.35);
    let far = noise(x * 0.02 + 3.0, z * 0.02);
    let displacement = noise(x * 1.35, z * 1.35) * 0.22;
    -1.4 + valley * (2.0 + m * m * 14.5 + detail * 1.0 + far * 4.0 + displacement)
}
fn terrain_normal(x: f64, z: f64) -> V3 {
    let e = 0.6;
    let hx = height(x + e, z) - height(x - e, z);
    let hz = height(x, z + e) - height(x, z - e);
    norm(v3(-hx, 2.0 * e, -hz))
}
fn sun_dir() -> V3 {
    norm(v3(-0.18, 0.24, 0.95))
}
fn sky(dir: V3, time: f64) -> V3 {
    let horizon = v3(1.0, 0.60, 0.36);
    let mid = v3(0.46, 0.62, 0.86);
    let zenith = v3(0.11, 0.27, 0.58);
    let t = clamp(dir.y, 0.0, 1.0);
    let col = mix3(
        mix3(horizon, mid, smoothstep(0.0, 0.28, t)),
        zenith,
        smoothstep(0.22, 0.85, t),
    );
    let s = clamp(dot(dir, sun_dir()), 0.0, 1.0);
    let glow = s.powf(10.0) * 0.55 + s.powf(90.0) * 0.9;
    let disc = smoothstep(0.9993, 0.9997, s) * 2.4;
    let lit = add(col, scale(v3(1.0, 0.72, 0.42), glow + disc));
    if dir.y > 0.015 {
        let cu = dir.x / (dir.y + 0.14) * 0.65 + time * 0.008;
        let cv = dir.z / (dir.y + 0.14) * 0.65;
        let c = fbm(cu + 4.0, cv);
        let alpha = smoothstep(0.52, 0.78, c) * smoothstep(0.015, 0.20, dir.y) * 0.75;
        let cloud = mix3(v3(0.98, 0.62, 0.52), v3(1.05, 0.92, 0.84), c);
        mix3(lit, cloud, alpha)
    } else {
        lit
    }
}
fn detail_normal(p: V3, n: V3) -> V3 {
    let e = 0.09;
    let hx = noise((p.x + e) * 3.1, p.z * 3.1) - noise((p.x - e) * 3.1, p.z * 3.1);
    let hz = noise(p.x * 3.1, (p.z + e) * 3.1) - noise(p.x * 3.1, (p.z - e) * 3.1);
    let strength = 0.34 * clamp(n.y, 0.15, 1.0);
    norm(add(n, v3(-hx * strength, 0.0, -hz * strength)))
}
fn soft_shadow(p: V3) -> f64 {
    let sun = sun_dir();
    let mut res = 1.0;
    let mut t = 0.5;
    for _ in 0..16 {
        let q = add(v3(p.x, p.y + 0.06, p.z), scale(sun, t));
        let d = q.y - height(q.x, q.z);
        if d < 0.0 {
            return 0.18;
        }
        let penumbra = clamp(6.0 * d / t, 0.0, 1.0);
        if penumbra < res {
            res = penumbra;
        }
        t += clamp(d, 0.35, 2.2);
    }
    clamp(res, 0.18, 1.0)
}
fn shade_terrain(p: V3, n0: V3, shadow_amount: f64) -> V3 {
    let n = detail_normal(p, n0);
    let pine = v3(0.02, 0.11, 0.05);
    let grass = v3(0.13, 0.32, 0.10);
    let rock = v3(0.30, 0.27, 0.26);
    let snow = v3(0.92, 0.94, 0.98);
    let sand = v3(0.62, 0.52, 0.36);
    let base = mix3(pine, grass, smoothstep(-0.5, 3.5, p.y));
    let rocky = mix3(base, rock, smoothstep(0.72, 0.45, n.y));
    let snowy = mix3(
        rocky,
        snow,
        smoothstep(5.5, 9.0, p.y) * smoothstep(0.52, 0.80, n.y),
    );
    let shore = mix3(sand, snowy, smoothstep(0.05, 0.55, p.y));
    let speckle = noise(p.x * 2.6, p.z * 2.6);
    let micro = noise(p.x * 9.0, p.z * 9.0);
    let macro_var = fbm(p.x * 0.22 + 9.0, p.z * 0.22);
    let strata = 0.92 + 0.08 * (p.y * 3.1 + speckle * 2.0).sin();
    let textured = scale(
        shore,
        (0.74 + 0.30 * speckle + 0.18 * micro) * strata * (0.85 + 0.3 * macro_var),
    );
    let diffuse = clamp(dot(n, sun_dir()), 0.0, 1.0) * mix(1.0, soft_shadow(p), shadow_amount);
    let light = add(
        scale(v3(0.34, 0.42, 0.58), 0.38),
        scale(v3(1.25, 0.82, 0.55), diffuse * 1.25),
    );
    v3(textured.x * light.x, textured.y * light.y, textured.z * light.z)
}
fn reflect(d: V3, n: V3) -> V3 {
    sub(d, scale(n, 2.0 * dot(d, n)))
}
fn shade_water(p: V3, rd: V3, time: f64, reflected: V3) -> V3 {
    let ripple = v3(
        (p.x * 1.4 + p.z * 0.7 + time * 1.7).sin() * 0.035,
        1.0,
        (p.z * 1.1 - p.x * 0.5 - time * 1.3).cos() * 0.035,
    );
    let n = norm(ripple);
    let refl = reflect(rd, n);
    let deep = v3(0.03, 0.14, 0.20);
    let fresnel = 0.35 + 0.65 * (1.0 - clamp(dot(scale(rd, -1.0), n), 0.0, 1.0)).powf(3.0);
    let col = mix3(deep, reflected, clamp(fresnel, 0.0, 1.0));
    let spec = clamp(dot(refl, sun_dir()), 0.0, 1.0).powf(180.0);
    add(col, scale(v3(1.0, 0.70, 0.40), spec * 1.4))
}
fn tree_dist(p: V3) -> (f64, f64, f64) {
    let cell = 2.4;
    let cx = (p.x / cell).floor();
    let cz = (p.z / cell).floor();
    let h1 = hash(cx, cz);
    if h1 > 0.62 {
        return (10.0, 0.0, 0.0);
    }
    let tx = (cx + 0.2 + 0.6 * hash(cx + 13.0, cz)) * cell;
    let tz = (cz + 0.2 + 0.6 * hash(cx, cz + 17.0)) * cell;
    let bend = (tz * 0.045).sin() * 4.0;
    if (tx - bend).abs() < 4.2 {
        return (10.0, 0.0, 0.0);
    }
    let base = height(tx, tz);
    if !(0.25..=6.5).contains(&base) {
        return (10.0, 0.0, 0.0);
    }
    let s = 0.85 + hash(cx + 29.0, cz + 7.0) * 0.85;
    let y = p.y - base;
    let dx = p.x - tx;
    let dz = p.z - tz;
    let q = (dx * dx + dz * dz).sqrt()
        + (noise(p.y * 3.5 + h1 * 20.0, h1 * 31.0) - 0.5) * 0.14;
    let trunk = (q - 0.09 * s).max((-y).max(y - 0.7 * s));
    let mut foliage = 10.0;
    for tier in 0..3 {
        let ty0 = (0.45 + tier as f64 * 0.55) * s;
        let th = 1.15 * s;
        let tr = (0.62 - tier as f64 * 0.14) * s;
        let frac = clamp((y - ty0) / th, 0.0, 1.0);
        let cone_r = tr * (1.0 - frac);
        let d_tier = (q - cone_r).max((ty0 - y).max(y - (ty0 + th)));
        if d_tier < foliage {
            foliage = d_tier;
        }
    }
    if trunk < foliage {
        (trunk, 2.0, h1)
    } else {
        (foliage, 1.0, h1)
    }
}
fn shade_tree(p: V3, kind: f64, variation: f64) -> V3 {
    let base = if kind > 1.5 {
        v3(0.16, 0.10, 0.06)
    } else {
        mix3(v3(0.02, 0.12, 0.05), v3(0.08, 0.26, 0.10), variation)
    };
    let speckle = noise(p.x * 7.0, p.z * 7.0 + p.y * 3.0);
    let textured = scale(base, 0.75 + 0.5 * speckle);
    let diffuse = 0.55 * soft_shadow(p);
    let light = add(
        scale(v3(0.34, 0.42, 0.58), 0.38),
        scale(v3(1.25, 0.82, 0.55), diffuse),
    );
    v3(textured.x * light.x, textured.y * light.y, textured.z * light.z)
}
fn apply_fog(c: V3, dist: f64, rd: V3, py: f64) -> V3 {
    let density = 0.0025 + 0.009 * (-py.max(0.0) * 0.42).exp();
    let f = clamp(1.0 - (-dist * density).exp(), 0.0, 0.92);
    let sun_amount = clamp(dot(rd, sun_dir()), 0.0, 1.0).powf(6.0);
    let fog_col = mix3(v3(0.62, 0.66, 0.78), v3(1.0, 0.66, 0.42), sun_amount);
    mix3(c, fog_col, f)
}
fn aces(x: f64) -> f64 {
    clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0)
}
fn sd_box(p: V3, half: V3) -> f64 {
    let q = v3(p.x.abs() - half.x, p.y.abs() - half.y, p.z.abs() - half.z);
    let outside = (q.x.max(0.0).powi(2) + q.y.max(0.0).powi(2) + q.z.max(0.0).powi(2)).sqrt();
    outside + q.x.max(q.y.max(q.z)).min(0.0)
}
fn yacht_dist(p: V3, time: f64) -> (f64, f64, f64) {
    let cz = 13.0 + time * 0.55;
    let cx = (cz * 0.045).sin() * 4.0 + 0.9;
    let bob = (time * 1.4).sin() * 0.045;
    let bound = ((p.x - cx).powi(2) + (p.y - 1.2).powi(2) + (p.z - cz).powi(2)).sqrt() - 5.2;
    if bound > 0.6 {
        return (bound, 3.0, 0.0);
    }
    let yaw = 0.55 + (time * 0.22).sin() * 0.05;
    let rel = scale(v3(p.x - cx, p.y - bob, p.z - cz), 0.74);
    let (cs, sn) = (yaw.cos(), yaw.sin());
    let local = v3(rel.x * cs - rel.z * sn, rel.y, rel.x * sn + rel.z * cs);
    let bow = smoothstep(1.2, 3.1, local.z);
    let hull_w = mix(0.92, 0.14, bow);
    let hull = sd_box(v3(local.x, local.y - 0.42, local.z), v3(hull_w, 0.42, 3.1));
    let deck = sd_box(
        v3(local.x, local.y - 0.92, local.z + 0.25),
        v3(0.78, 0.10, 2.55),
    );
    let cabin = sd_box(
        v3(local.x, local.y - 1.28, local.z + 0.55),
        v3(0.62, 0.34, 1.35),
    );
    let glass = sd_box(
        v3(local.x, local.y - 1.36, local.z + 0.45),
        v3(0.64, 0.20, 1.05),
    );
    let flybridge = sd_box(
        v3(local.x, local.y - 1.78, local.z + 0.95),
        v3(0.48, 0.16, 0.75),
    );
    let mast_q = (local.x.powi(2) + (local.z + 1.15).powi(2)).sqrt();
    let mast = (mast_q - 0.035).max((1.55 - local.y).max(local.y - 2.85));
    let mut best = hull;
    let mut kind = 3.0;
    if deck < best {
        best = deck;
    }
    if cabin < best {
        best = cabin;
    }
    if glass < best {
        best = glass;
        kind = 4.0;
    }
    if flybridge < best {
        best = flybridge;
        kind = 3.0;
    }
    if mast < best {
        best = mast;
        kind = 5.0;
    }
    (best * 1.35, kind, 0.0)
}
fn shade_yacht(p: V3, kind: f64) -> V3 {
    let base = if kind > 4.5 {
        v3(0.10, 0.11, 0.13)
    } else if kind > 3.5 {
        v3(0.03, 0.10, 0.16)
    } else {
        v3(0.88, 0.90, 0.92)
    };
    let stripe = if p.y > 0.62 && p.y < 0.80 && kind < 3.5 {
        v3(0.75, 0.16, 0.22)
    } else {
        base
    };
    let diffuse = 0.72 * soft_shadow(p);
    let light = add(
        scale(v3(0.34, 0.42, 0.58), 0.42),
        scale(v3(1.25, 0.82, 0.55), diffuse),
    );
    v3(stripe.x * light.x, stripe.y * light.y, stripe.z * light.z)
}
fn particle_dist(p: V3, time: f64) -> (f64, f64, f64) {
    let cell = 2.3;
    let cx = (p.x / cell).floor();
    let cy = (p.y / cell).floor();
    let cz = (p.z / cell).floor();
    let h1 = hash(cx + cy * 17.0, cz);
    if h1 > 0.16 {
        return (10.0, 0.0, 0.0);
    }
    let drift = time * 0.35;
    let center = v3(
        (cx + 0.2 + 0.6 * hash(cx, cz + 3.0)) * cell + (drift + h1 * 20.0).sin() * 0.22,
        (cy + 0.25 + 0.5 * hash(cx + 5.0, cz)) * cell + (drift * 1.3 + h1 * 31.0).sin() * 0.14,
        (cz + 0.2 + 0.6 * hash(cx + 9.0, cz)) * cell,
    );
    let d = dot(sub(p, center), sub(p, center)).sqrt() - 0.018;
    (d, 6.0, h1)
}
fn scene_dist(p: V3, t: f64, time: f64, full: f64) -> (f64, f64, f64) {
    let mut best = (p.y - height(p.x, p.z), 0.0, 0.0);
    if p.y < 10.0 && t < 42.0 {
        let tree = tree_dist(p);
        if tree.0 < best.0 {
            best = tree;
        }
    }
    if t < 70.0 {
        let yacht = yacht_dist(p, time);
        if yacht.0 < best.0 {
            best = yacht;
        }
    }
    if full > 0.5 && p.y > 0.25 && p.y < 6.5 && t < 34.0 {
        let particle = particle_dist(p, time);
        if particle.0 < best.0 {
            best = particle;
        }
    }
    best
}
fn shade_hit(p: V3, kind: f64, variation: f64, shadow_amount: f64) -> V3 {
    if kind > 5.5 {
        v3(0.85, 0.62, 0.36)
    } else if kind > 2.5 {
        shade_yacht(p, kind)
    } else if kind > 0.5 {
        shade_tree(p, kind, variation)
    } else {
        shade_terrain(p, terrain_normal(p.x, p.z), shadow_amount)
    }
}
fn trace_reflection(ro: V3, rd: V3, time: f64) -> V3 {
    let mut t = 0.15;
    for _ in 0..55 {
        if t > 90.0 {
            break;
        }
        let p = add(ro, scale(rd, t));
        let hit = scene_dist(p, t, time, 0.0);
        if hit.0 < 0.02 + 0.003 * t {
            return apply_fog(shade_hit(p, hit.1, hit.2, 0.0), t, rd, p.y);
        }
        t += clamp(hit.0 * 0.75, 0.06, 3.5);
    }
    sky(rd, time)
}
fn render_sample(px: u64, py: u64, w: u64, h: u64, time: f64, ox: f64, oy: f64) -> V3 {
    let aspect = w as f64 / h as f64;
    let u = ((px as f64 + ox) / w as f64 * 2.0 - 1.0) * aspect;
    let v = 1.0 - (py as f64 + oy) / h as f64 * 2.0;
    let cam = v3(
        (time * 0.35).sin() * 1.6,
        3.2 + (time * 0.5).sin() * 0.25,
        -6.0 + time * 2.2,
    );
    let target = v3((time * 0.35).sin() * 0.8, 2.1, cam.z + 12.0);
    let forward = norm(sub(target, cam));
    let right = norm(cross(forward, v3(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let rd = norm(add(
        add(forward, scale(right, u * 0.72)),
        scale(up, v * 0.72),
    ));
    let mut t = 0.1;
    let mut hit = false;
    let mut hit_t = 0.0;
    let mut hit_kind = 0.0;
    let mut hit_var = 0.0;
    for _ in 0..140 {
        if hit || t > 150.0 {
            break;
        }
        let p = add(cam, scale(rd, t));
        let scene = scene_dist(p, t, time, 1.0);
        if scene.0 < 0.008 + 0.0025 * t {
            hit = true;
            hit_t = t;
            hit_kind = scene.1;
            hit_var = scene.2;
        }
        t += clamp(scene.0 * 0.68, 0.025, 3.0);
    }
    let water_t = if rd.y < -0.001 { (0.0 - cam.y) / rd.y } else { -1.0 };
    let col = if water_t > 0.0 && (!hit || water_t < hit_t) {
        let p = add(cam, scale(rd, water_t));
        let ripple = v3(
            (p.x * 1.4 + p.z * 0.7 + time * 1.7).sin() * 0.035,
            1.0,
            (p.z * 1.1 - p.x * 0.5 - time * 1.3).cos() * 0.035,
        );
        let refl_dir = norm(reflect(rd, norm(ripple)));
        let reflected = trace_reflection(v3(p.x, p.y + 0.06, p.z), refl_dir, time);
        apply_fog(shade_water(p, rd, time, reflected), water_t, rd, p.y)
    } else if hit {
        let p = add(cam, scale(rd, hit_t));
        apply_fog(shade_hit(p, hit_kind, hit_var, 1.0), hit_t, rd, p.y)
    } else {
        sky(rd, time)
    };
    let vignette = 1.0 - 0.28 * clamp(u * u + v * v - 0.55, 0.0, 1.0);
    let exposure = 0.95 * vignette;
    v3(
        aces(col.x * exposure).powf(0.72),
        aces(col.y * exposure).powf(0.72),
        aces(col.z * exposure).powf(0.72),
    )
}
fn render_pixel(px: u64, py: u64, w: u64, h: u64, time: f64) -> V3 {
    let shutter = 0.0104;
    let a = render_sample(px, py, w, h, time - shutter, 0.25, 0.25);
    let b = render_sample(px, py, w, h, time + shutter, 0.75, 0.75);
    scale(add(a, b), 0.5)
}
fn to_byte(x: f64) -> u8 {
    (clamp(x, 0.0, 1.0) * 255.0) as u8
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let w: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(480);
    let h: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(270);
    let frames: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let fps: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(24.0);
    let prefix = args.get(4).map(|s| s.as_str()).unwrap_or("frame_");
    let start: u64 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(0);
    for i in 0..frames {
        let frame = start + i;
        let time = frame as f64 / fps;
        let rows: Vec<Vec<u8>> = (0..h)
            .into_par_iter()
            .map(|y| {
                let mut row = Vec::with_capacity((w * 3) as usize);
                for px in 0..w {
                    let c = render_pixel(px, y, w, h, time);
                    row.push(to_byte(c.x));
                    row.push(to_byte(c.y));
                    row.push(to_byte(c.z));
                }
                row
            })
            .collect();
        let mut out = Vec::new();
        out.extend_from_slice(format!("P6\n{} {}\n255\n", w, h).as_bytes());
        for row in rows {
            out.extend_from_slice(&row);
        }
        let name = format!("{}{:04}.ppm", prefix, frame);
        let mut file = std::fs::File::create(&name).expect("buat file frame");
        file.write_all(&out).expect("tulis frame");
        println!("frame {} selesai", frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lembah_lebih_rendah_dari_gunung() {
        assert!(height(0.0, 20.0) < height(28.0, 20.0));
    }

    #[test]
    fn noise_dan_fbm_dalam_rentang() {
        assert!((0.0..=1.0).contains(&noise(1.5, 2.5)));
        assert!((0.0..=1.0).contains(&fbm(3.0, 4.0)));
    }

    #[test]
    fn piksel_render_dalam_rentang_warna() {
        let c = render_pixel(24, 18, 48, 27, 0.0);
        assert!((0.0..=1.0).contains(&c.x));
        assert!((0.0..=1.0).contains(&c.y));
        assert!((0.0..=1.0).contains(&c.z));
    }
}
