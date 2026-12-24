// Mini-cracktro procédural pour l'écran CREDITS / ABOUT de DARK-TYPE.
// Effets début 2000s : starfield radial warp, plasma organique, tunnel, rotozoom,
// Floorcasting, Kefrens Bars, Twister, Dot-matrix / Shadebobs, Lentille / Magnifier,
// démo Flat / Gouraud / Phong Shading, copper bars, glitchs, CRT et flash rythmique.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct CracktroParams {
    params: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> material: CracktroParams;

const TAU: f32 = 6.28318530718;

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + vec3<f32>(33.33));
    return fract((p3.x + p3.y) * p3.z);
}

fn hash11(x: f32) -> f32 {
    return fract(sin(x * 127.1 + 3.7) * 43758.5453123);
}

fn palette(h: f32) -> vec3<f32> {
    return 0.52 + 0.48 * cos(TAU * (h + vec3<f32>(0.0, 0.33, 0.67)));
}

fn band(x: f32, w: f32) -> f32 {
    return 1.0 - smoothstep(0.0, w, abs(x));
}

// ---------------------------------------------------------------------------
// Effets classiques de démo
// ---------------------------------------------------------------------------

// Rotozoom : damier psychédélique tournant et zoomant en arrière-plan.
fn rotozoom_fx(p: vec2<f32>, t: f32) -> vec3<f32> {
    let a = t * 0.16 + 0.4;
    let ca = cos(a);
    let sa = sin(a);
    let q = vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca);
    let zoom = 1.10 + 0.45 * sin(t * 0.33);
    let r = q * (4.2 + zoom * 2.0);
    let iu = floor(r.x);
    let iv = floor(r.y);
    let chk = fract((iu + iv) * 0.5) * 2.0;
    let lu = abs(fract(r.x) - 0.5) * 2.0;
    let lv = abs(fract(r.y) - 0.5) * 2.0;
    let line = smoothstep(0.86, 0.98, max(lu, lv));
    let pulse = 0.5 + 0.5 * sin(t * 1.1 + r.x * 0.7 - r.y * 0.5);
    let hue = fract(0.54 + chk * 0.32 + pulse * 0.16 + t * 0.025);
    let base = palette(hue) * (0.04 + 0.14 * chk + 0.07 * pulse);
    return base + vec3<f32>(0.68, 0.88, 1.0) * line * 0.10;
}

// Tunnel : couloir en perspective torique autour de l'écran.
fn tunnel_fx(p: vec2<f32>, t: f32) -> vec3<f32> {
    let r = max(length(p), 0.055);
    let a = atan2(p.y, p.x);
    let depth = 0.58 / r + t * 0.55;
    let u = a * 0.95493 + depth * 0.18 + t * 0.10;
    let v = depth * 0.78;
    let iu = floor(u);
    let iv = floor(v);
    let chk = fract((iu + iv) * 0.5) * 2.0;
    let lu = abs(fract(u) - 0.5) * 2.0;
    let lv = abs(fract(v) - 0.5) * 2.0;
    let lines = smoothstep(0.78, 0.97, max(lu, lv));
    let pulse = pow(0.5 + 0.5 * sin(v * 2.6 - t * 1.4), 4.0);
    let hue = fract(0.56 + v * 0.045 + chk * 0.28 + 0.06 * sin(a * 3.0 + t));
    let col = palette(hue) * (0.045 + 0.14 * chk + 0.20 * lines + 0.12 * pulse);
    let fade = smoothstep(0.12, 0.36, r) * (0.50 + 0.50 * smoothstep(0.36, 0.96, r));
    return col * fade;
}

// Floorcasting : sol en perspective avec damier et lignes néon fuyant vers l'horizon.
fn floorcast_fx(p: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.105;
    if (p.y <= horizon) {
        return vec3<f32>(0.0);
    }
    let dy = p.y - horizon;
    let depth = 1.0 / (dy + 0.028);
    let u = p.x * depth * 0.90;
    let v = depth * 0.62 + t * 0.90;
    let iu = floor(u);
    let iv = floor(v);
    let chk = fract((iu + iv) * 0.5) * 2.0;
    let lu = abs(fract(u) - 0.5) * 2.0;
    let lv = abs(fract(v) - 0.5) * 2.0;
    let lines = smoothstep(0.82, 0.98, max(lu, lv));
    let far_fade = smoothstep(0.0, 0.14, dy);
    let horizon_glow = exp(-dy * 30.0);
    let hue = fract(0.57 + chk * 0.36 + depth * 0.03 + 0.06 * sin(v * 0.6 + t));
    let col = palette(hue) * (0.035 + 0.10 * chk + 0.24 * lines);
    let horizon_col = vec3<f32>(0.35, 0.75, 1.0) * horizon_glow * 0.30;
    return (col + horizon_col) * far_fade;
}

// Kefrens Bars : barres horizontales ondulantes et colorées derrière les crédits.
fn kefrens_fx(uv: vec2<f32>, t: f32) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    let y0 = 0.200;
    let step_y = 0.0365;
    if (uv.y < y0 - 0.02 || uv.y > y0 + 9.0 * step_y + 0.02) {
        return acc;
    }
    for (var i: i32 = 0; i < 10; i = i + 1) {
        let fi = f32(i);
        let cy = y0 + fi * step_y;
        let dy = uv.y - cy;
        if (abs(dy) < 0.0095) {
            let cx = 0.5 + 0.29 * sin(t * 0.82 + fi * 0.62);
            let halfw = 0.115 + 0.24 * (0.5 + 0.5 * sin(t * 1.08 + fi * 0.41 + 1.4));
            let dx = abs(uv.x - cx);
            let inside = smoothstep(halfw + 0.018, halfw - 0.008, dx);
            let stripe = 1.0 - smoothstep(0.0035, 0.0085, abs(dy));
            let hue = fract(0.58 + fi * 0.083 + uv.x * 0.09 + t * 0.05);
            let pulse = 0.62 + 0.38 * sin(fi * 1.37 + t * 1.8);
            let core = 1.0 - smoothstep(0.0, 0.0038, abs(dy));
            let col = palette(hue) * (0.55 + 0.45 * pulse);
            acc = acc + col * inside * stripe * 0.30
                + vec3<f32>(0.92, 0.96, 1.0) * inside * core * 0.10;
        }
    }
    return acc;
}

// Champ de métaballes pour les Shadebobs.
fn shade_field(p: vec2<f32>, t: f32) -> f32 {
    let c0 = vec2<f32>(-0.62 + 0.14 * sin(t * 0.65), -0.16 + 0.22 * cos(t * 0.50));
    let c1 = vec2<f32>(0.58 + 0.16 * cos(t * 0.57 + 1.2), 0.20 + 0.18 * sin(t * 0.49));
    let c2 = vec2<f32>(0.06 + 0.32 * sin(t * 0.43 + 2.0), -0.38 + 0.06 * cos(t * 0.80));
    let c3 = vec2<f32>(-0.16 + 0.28 * cos(t * 0.51 + 0.7), 0.38 + 0.05 * sin(t * 0.70));
    let d0 = dot(p - c0, p - c0) + 0.010;
    let d1 = dot(p - c1, p - c1) + 0.012;
    let d2 = dot(p - c2, p - c2) + 0.014;
    let d3 = dot(p - c3, p - c3) + 0.012;
    return 0.055 / d0 + 0.052 / d1 + 0.046 / d2 + 0.050 / d3;
}

// Dot-matrix / Shadebobs : métaballes mobiles quantifiées sur une grille de LED.
fn shadebobs_fx(p: vec2<f32>, t: f32) -> vec3<f32> {
    let scale = 68.0;
    let cell = floor(p * scale);
    let cp = (cell + vec2<f32>(0.5)) / scale;
    let local = fract(p * scale) - vec2<f32>(0.5);
    let dotm = 1.0 - smoothstep(0.16, 0.34, length(local));
    let fld = shade_field(cp, t);
    let glow = smoothstep(0.30, 1.25, fld);
    let trail = 0.55 + 0.45 * sin(cp.x * 9.0 + cp.y * 7.0 + t * 1.6);
    let hue = fract(0.56 + 0.22 * sin(cp.x * 3.0 + t * 0.6) + 0.16 * cp.y + 0.08 * sin(t * 0.9));
    let col = palette(hue) * (glow * 0.42 + glow * glow * 0.25 * trail);
    return col * dotm;
}

// Twister : deux rubans vrillés en damier, de chaque côté de l'écran.
fn twister_fx(p: vec2<f32>, t: f32) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    let col_half = 0.068;
    for (var s: i32 = 0; s < 2; s = s + 1) {
        let side = select(-1.0, 1.0, s == 1);
        let cx = side * 0.785;
        let tx = p.x - cx;
        if (abs(tx) <= col_half) {
            let ang = p.y * 10.5 + t * 1.65 * side + side * 0.8;
            let c = cos(ang);
            if (abs(c) > 0.06) {
                let lx = tx / c;
                if (abs(lx) <= col_half) {
                    let si = sin(ang);
                    let rel = lx / col_half;
                    let u = rel * 1.25 + t * 0.28 * side;
                    let v = p.y * 23.0 + t * 0.65;
                    let chk = fract((floor(u * 2.2) + floor(v)) * 0.5) * 2.0;
                    let round = sqrt(max(1.0 - rel * rel, 0.0));
                    let face = 0.5 + 0.5 * sin(ang + 0.7);
                    let shade = (0.24 + 0.72 * round) * (0.45 + 0.55 * face);
                    let hue = fract(0.86 + 0.24 * chk + 0.07 * sin(p.y * 5.0 + t * 1.2));
                    let mat = mix(vec3<f32>(0.04, 0.08, 0.22), palette(hue), chk);
                    let edge = smoothstep(0.0, 0.004, col_half - abs(lx));
                    acc = acc + mat * shade * edge * (0.65 + 0.35 * abs(si));
                }
            }
        }
    }
    return acc * 0.64;
}

// ---------------------------------------------------------------------------
// Flat / Gouraud / Phong Shading : trois cubes 3D côte à côte
// ---------------------------------------------------------------------------

fn rot_x3(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(v.x, v.y * c - v.z * s, v.y * s + v.z * c);
}

fn rot_y3(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn obj_to_world3(v: vec3<f32>, rx: f32, ry: f32) -> vec3<f32> {
    return rot_y3(rot_x3(v, rx), ry);
}

fn world_to_obj3(v: vec3<f32>, rx: f32, ry: f32) -> vec3<f32> {
    return rot_x3(rot_y3(v, -ry), -rx);
}

fn shading_fx(uv: vec2<f32>, aspect: f32, t: f32) -> vec3<f32> {
    let p = (uv - 0.5) * vec2<f32>(aspect, 1.0);
    let cy = 0.115;
    let radius = 0.0118;
    let light = normalize(vec3<f32>(-0.52, 0.58, 0.62));
    let view = vec3<f32>(0.0, 0.0, 1.0);
    let half_v = normalize(light + view);
    var acc = vec3<f32>(0.0);
    for (var k: i32 = 0; k < 3; k = k + 1) {
        let fk = f32(k);
        let cx = (fk - 1.0) * 0.095;
        let q = vec2<f32>(p.x - cx, p.y - cy);
        if (abs(q.x) <= radius * 1.78 && abs(q.y) <= radius * 1.78) {
            let rx = 0.64 + 0.25 * sin(t * 0.78 + fk * 0.7);
            let ry = 0.72 + 0.34 * sin(t * 1.02 + fk * 0.9 + 0.4);
            let ow = vec3<f32>(q.x / radius, q.y / radius, 4.0);
            let dw = vec3<f32>(0.0, 0.0, -1.0);
            let o = world_to_obj3(ow, rx, ry);
            let d = world_to_obj3(dw, rx, ry);
            let ds = d + vec3<f32>(1e-6, 2e-6, 3e-6);
            let inv = vec3<f32>(1.0) / ds;
            let t0 = (-1.0 - o) * inv;
            let t1 = (1.0 - o) * inv;
            let tmn = min(t0, t1);
            let tmx = max(t0, t1);
            let tn = max(max(tmn.x, tmn.y), tmn.z);
            let tf = min(min(tmx.x, tmx.y), tmx.z);
            if (tn <= tf && tn > 0.0) {
                let hp = o + d * tn;
                var n_flat = vec3<f32>(0.0, 0.0, 1.0);
                if (tmn.x >= tmn.y && tmn.x >= tmn.z) {
                    let sgn = select(-1.0, 1.0, hp.x > 0.0);
                    n_flat = vec3<f32>(sgn, 0.0, 0.0);
                } else if (tmn.y >= tmn.z) {
                    let sgn = select(-1.0, 1.0, hp.y > 0.0);
                    n_flat = vec3<f32>(0.0, sgn, 0.0);
                } else {
                    let sgn = select(-1.0, 1.0, hp.z > 0.0);
                    n_flat = vec3<f32>(0.0, 0.0, sgn);
                }
                let nf = obj_to_world3(n_flat, rx, ry);
                let ns = obj_to_world3(normalize(hp), rx, ry);
                var n = ns;
                var spec = 0.0;
                var base = vec3<f32>(1.0, 0.72, 0.18);
                if (k == 0) {
                    n = nf;
                    base = vec3<f32>(0.18, 0.68, 1.0);
                } else if (k == 1) {
                    base = vec3<f32>(0.95, 0.28, 0.85);
                } else {
                    spec = pow(max(dot(ns, half_v), 0.0), 28.0);
                    base = vec3<f32>(1.0, 0.72, 0.18);
                }
                let diff = max(dot(n, light), 0.05);
                let amb = vec3<f32>(0.09, 0.09, 0.17);
                acc = acc + base * (amb + diff * 1.35)
                    + vec3<f32>(1.0, 0.94, 0.85) * spec * 1.55;
            }
        }
    }
    return acc;
}

// ---------------------------------------------------------------------------
// Décor persistant : étoiles, plasma, copper bars
// ---------------------------------------------------------------------------

// Étoiles filant vers l'extérieur autour du centre (warp starfield).
fn star_layer(p: vec2<f32>, t: f32, count: f32, radial: f32, speed: f32, tint: vec3<f32>) -> vec3<f32> {
    let r = max(length(p), 0.025);
    let ang = atan2(p.y, p.x) / TAU + 0.5;
    let ac = ang * count;
    let aid = floor(ac);
    let af = fract(ac) - 0.5;
    let u = r * radial - t * speed;
    let uid = floor(u);
    let uf = fract(u) - 0.5;
    let h = hash21(vec2<f32>(aid, uid));
    let present = step(0.78, h);
    let w = 0.05 + 0.06 * (h - 0.78);
    let core = band(af, w * 0.75);
    let trail = band(uf - 0.10, 0.30);
    let bright = present * core * trail * (0.35 + 0.9 * (h - 0.78) / 0.22);
    let twinkle = 0.72 + 0.28 * sin(t * 7.0 + h * 61.0);
    return tint * bright * twinkle;
}

// Étoiles fixes scintillantes (grille en espace écran).
fn static_stars(p: vec2<f32>, t: f32) -> vec3<f32> {
    let g = p * 34.0;
    let cell = floor(g);
    let f = fract(g) - 0.5;
    let h = hash21(cell);
    let h2 = hash21(cell + vec2<f32>(17.0, 31.0));
    let pos = (vec2<f32>(h, h2) - 0.5) * 0.62;
    let d = length(f - pos);
    let core = band(d, 0.055 + 0.035 * h2);
    let tw = pow(0.5 + 0.5 * sin(t * (1.2 + h * 3.0) + h2 * TAU), 3.0);
    let col = mix(vec3<f32>(0.55, 0.75, 1.0), vec3<f32>(1.0, 0.72, 0.55), step(0.82, h));
    return col * core * step(0.62, h) * (0.35 + 0.65 * tw);
}

// Champ de plasma organique animé (volutes colorées façon démo).
fn plasma_field(p: vec2<f32>, t: f32) -> vec3<f32> {
    let wx = p.x + 0.30 * sin(p.y * 4.7 + t * 0.55);
    let wy = p.y + 0.30 * cos(p.x * 5.1 - t * 0.48);
    let v = sin(wx * 6.3 + t * 0.95)
        + sin(wy * 7.2 - t * 1.12 + 1.4)
        + 0.85 * sin((wx + wy) * 5.2 + t * 0.78)
        + 0.80 * sin(sqrt(wx * wx + wy * wy * 1.5) * 10.5 - t * 1.8);
    let wave = 0.5 + 0.5 * sin(v * 1.6 + t * 0.4);
    let hue = fract(0.56 + 0.15 * v + t * 0.03);
    let base = palette(hue);
    let glow = smoothstep(-1.4, 1.8, v);
    let filament = pow(0.5 + 0.5 * sin(v * 2.2 + t * 0.9), 8.0);
    return base * (0.06 + 0.38 * glow) * (0.45 + 0.55 * wave)
        + vec3<f32>(0.78, 0.86, 1.0) * filament * 0.12;
}

// Barres de cuivre arc-en-ciel façon démo Amiga/PC (copper bars).
fn copper_bars(p: vec2<f32>, t: f32) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    for (var i: i32 = 0; i < 7; i = i + 1) {
        let fi = f32(i);
        let base = 0.395 + fi * 0.0175;
        let wave = 0.0075 * sin(p.x * (4.0 + fi * 0.7) + t * (1.55 + fi * 0.32) + fi * 1.3);
        let y = base + wave;
        let thick = 0.0105 + 0.0032 * sin(t * 2.1 + fi * 1.9);
        let d = p.y - y;
        let shape = 1.0 - smoothstep(0.0, thick, abs(d));
        let core = exp(-abs(d) * 260.0);
        let hue = fract(t * 0.075 + fi * 0.135 + (d / max(thick, 0.001)) * 0.16 + p.x * 0.03);
        let c = palette(hue) * (0.32 + 0.55 * core);
        acc = acc + c * shape * 0.55;
    }
    return acc;
}

// Scène complète de fond (sans lentille ni CRT), pour permettre la magnification.
fn scene_color(uv: vec2<f32>, aspect: f32, t: f32) -> vec3<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    var col = vec3<f32>(0.007, 0.004, 0.022);

    // Fond plasma + rotozoom + tunnel + étoiles
    let plasma = plasma_field(p, t);
    col = col + plasma * 0.14;
    col = col + rotozoom_fx(p, t) * 0.12;
    col = col + tunnel_fx(p, t) * 0.32;
    col = col + star_layer(p, t, 74.0, 5.5, 1.35, vec3<f32>(0.62, 0.84, 1.0)) * 0.95;
    col = col + star_layer(p, t, 112.0, 7.8, 1.95, vec3<f32>(0.74, 0.55, 1.0)) * 0.85;
    col = col + star_layer(p, t, 156.0, 10.5, 2.65, vec3<f32>(1.0, 0.78, 0.56)) * 0.72;
    col = col + static_stars(p, t) * 0.8;

    // Kefrens Bars derrière les crédits (assombries avec le centre)
    col = col + kefrens_fx(uv, t);

    // Assombrissement central pour la lisibilité des crédits
    let cd = length(p * vec2<f32>(0.62, 1.08));
    let dim = 1.0 - smoothstep(0.18, 1.05, cd);
    col = mix(col, col * 0.18 + vec3<f32>(0.004, 0.002, 0.012), dim * 0.88);

    // Sol floorcasté en bas, rubans twister sur les côtés
    col = col + floorcast_fx(p, t) * 0.42;
    col = col + twister_fx(p, t) * 0.52;

    // Plasma renforcé sur les bords
    let plasma_edge = smoothstep(0.22, 0.72, length(p * vec2<f32>(0.68, 1.0)));
    col = col + plasma * plasma_edge * (0.70 + 0.15 * sin(t * 0.85)) * 0.10;

    // Dot-matrix / Shadebobs sur les bords (grille de LED + métaballes)
    let bob_edge = smoothstep(0.42, 0.88, length(p * vec2<f32>(0.78, 1.0)));
    col = col + shadebobs_fx(p, t) * bob_edge * 0.30;

    // Copper bars en bas (et rappel discret en haut)
    col = col + copper_bars(p, t);
    col = col + copper_bars(vec2<f32>(p.x, -p.y - 1.0), t + 2.0) * 0.26;

    // Démo Flat / Gouraud / Phong Shading dans l'espace libre sous PRESENTS
    col = col + shading_fx(uv, aspect, t);

    return col;
}

@fragment
fn fragment(input: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = material.params.x;
    let size = input.size;
    let aspect = size.x / max(size.y, 1.0);
    let uv = input.uv;

    // Glitchs horizontaux aléatoires (tranches décalées, comme un vieux raster)
    let row = floor(uv.y * 96.0);
    let tick = floor(t * 13.0);
    let gl = step(0.965, hash21(vec2<f32>(row, tick)));
    let gl_amt = gl * (0.008 + 0.022 * hash11(tick + row * 0.17));
    let uvg = vec2<f32>(uv.x + gl_amt * sin(t * 71.0 + row * 2.3), uv.y);
    let p = (uvg - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);

    // Lentille / Magnifier : deux loupes circulaires de part et d'autre des crédits
    let lens_r = 0.078;
    let lens_y = -0.085 + 0.042 * sin(t * 0.55);
    let c_left = vec2<f32>(-0.742, lens_y);
    let c_right = vec2<f32>(0.742, -0.085 + 0.042 * sin(t * 0.55 + 1.9));
    let d_left = length(p - c_left);
    let d_right = length(p - c_right);
    var d_lens = d_left;
    var c_lens = c_left;
    if (d_right < d_left) {
        d_lens = d_right;
        c_lens = c_right;
    }
    var col = vec3<f32>(0.0);
    if (d_lens < lens_r) {
        let local = (p - c_lens) / lens_r;
        let r2 = dot(local, local);
        let sample_p = c_lens + (p - c_lens) * (0.46 + 0.18 * r2);
        let sample_uv = sample_p / vec2<f32>(aspect, 1.0) + vec2<f32>(0.5);
        col = scene_color(sample_uv, aspect, t) * 1.22;
        col = col * vec3<f32>(0.92, 0.98, 1.06);
        let ring = smoothstep(0.84, 0.95, r2) * (1.0 - smoothstep(0.95, 1.0, r2));
        let ring_hue = fract(0.58 + t * 0.06 + local.x * 0.18);
        col = col + palette(ring_hue) * ring * 1.55;
        col = col + vec3<f32>(1.0, 0.96, 1.0) * ring * 0.45;
        let glint = length(local - vec2<f32>(-0.38, -0.42));
        col = col + vec3<f32>(0.78, 0.92, 1.0) * (1.0 - smoothstep(0.0, 0.24, glint)) * 0.55;
        col = col * (1.0 - 0.42 * smoothstep(0.70, 1.0, r2));
    } else {
        col = scene_color(uvg, aspect, t);
        if (d_lens < lens_r + 0.006) {
            let rim = smoothstep(lens_r + 0.006, lens_r, d_lens);
            col = col + vec3<f32>(0.35, 0.85, 1.0) * rim * 0.35;
        }
    }

    // Flash rythmique très léger (2 temps par seconde)
    let beat = pow(max(0.0, sin(t * 3.2)), 24.0);
    col = col + vec3<f32>(0.16, 0.1, 0.26) * beat * 0.30;

    // Entrée en scène : petite salve de glitch/scan pendant la première demi-seconde
    let intro = material.params.y;
    if (intro < 0.55) {
        let shake = (1.0 - intro / 0.55) * 0.018;
        let bars = step(0.72, hash21(vec2<f32>(floor(uv.y * 40.0), floor(t * 42.0))));
        col = col + vec3<f32>(0.45, 0.85, 1.0) * bars * shake * 30.0;
    }

    // CRT : scanlines, roll bar, flicker, vignette
    let scan = 0.86 + 0.14 * sin(uv.y * size.y * 1.05);
    col = col * scan;
    col = col * (0.96 + 0.04 * sin(uv.y * 7.0 - t * 2.3));
    col = col * (0.975 + 0.025 * sin(t * 47.0));
    let vig = 1.0 - smoothstep(0.35, 1.15, length(p * vec2<f32>(0.82, 0.92)));
    col = col * (0.52 + 0.48 * vig);

    // Grain + légère aberration de couleur sur les bords
    let grain = (hash21(floor(uv * size) + floor(t * 30.0)) - 0.5) * 0.035;
    col = col + vec3<f32>(grain);
    let edge = smoothstep(0.35, 1.05, length(p));
    col.r = col.r * (1.0 + 0.10 * edge);
    col.b = col.b * (1.0 - 0.08 * edge);

    col = max(col, vec3<f32>(0.0));
    col = col / (vec3<f32>(1.0) + col * 0.32);
    return vec4<f32>(pow(col, vec3<f32>(0.89)), 1.0);
}
