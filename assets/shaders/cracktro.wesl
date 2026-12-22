// Mini-cracktro procédural pour l'écran CREDITS / ABOUT de DARK-TYPE.
// Effets début 2000s : starfield radial warp, plasma, copper bars, glitchs,
// scanlines CRT, vignette et flash rythmique. Rendu en shader UI plein écran.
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
        let c = palette(hue) * (0.45 + 0.75 * core);
        acc = acc + c * shape * 0.72;
    }
    return acc;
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

    // Fond : nuit + plasma organique animé
    var col = vec3<f32>(0.007, 0.004, 0.022);
    let plasma = plasma_field(p, t);
    col = col + plasma * 0.20;

    // Starfield radial 3 couches + étoiles fixes
    col = col + star_layer(p, t, 74.0, 5.5, 1.35, vec3<f32>(0.62, 0.84, 1.0)) * 0.95;
    col = col + star_layer(p, t, 112.0, 7.8, 1.95, vec3<f32>(0.74, 0.55, 1.0)) * 0.85;
    col = col + star_layer(p, t, 156.0, 10.5, 2.65, vec3<f32>(1.0, 0.78, 0.56)) * 0.72;
    col = col + static_stars(p, t) * 0.8;

    // Grille néon en perspective derrière le bas de l'écran (très discrète)
    let horizon = 0.10;
    if (p.y > horizon) {
        let depth = 1.0 / (p.y - horizon + 0.06);
        let gx = fract(p.x * depth * 1.8 + t * 0.35) - 0.5;
        let gy = fract(depth * 1.1 - t * 1.3);
        let line_x = 1.0 - smoothstep(0.0, 0.055, abs(gx));
        let line_y = 1.0 - smoothstep(0.0, 0.09, abs(gy - 0.5));
        let fade = smoothstep(horizon, 0.42, p.y) * (1.0 - smoothstep(0.42, 0.5, p.y));
        col = col + vec3<f32>(0.15, 0.45, 1.0) * max(line_x, line_y) * fade * 0.22;
    }

    // Assombrissement central pour la lisibilité des crédits
    let cd = length(p * vec2<f32>(0.62, 1.08));
    let dim = 1.0 - smoothstep(0.10, 0.78, cd);
    col = mix(col, col * 0.34 + vec3<f32>(0.008, 0.003, 0.022), dim * 0.72);

    // Plasma visible sur les bords, derrière les vectorballs et les VU-mètres
    let plasma_edge = smoothstep(0.22, 0.72, length(p * vec2<f32>(0.68, 1.0)));
    col = col + plasma * plasma_edge * (0.70 + 0.15 * sin(t * 0.85)) * 0.40;

    // Copper bars en bas (et rappel discret en haut)
    col = col + copper_bars(p, t);
    col = col + copper_bars(vec2<f32>(p.x, -p.y - 1.0), t + 2.0) * 0.32;

    // Flash rythmique très léger (2 temps par seconde)
    let beat = pow(max(0.0, sin(t * 3.2)), 24.0);
    col = col + vec3<f32>(0.16, 0.1, 0.26) * beat * 0.35;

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
