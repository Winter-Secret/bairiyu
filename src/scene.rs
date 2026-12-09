//! 水墨黄河：一整屏的着色器场景。雨、河、堤、城都由噪声现画，不需要贴图。

use web_sys::HtmlCanvasElement;

const SHADER: &str = r#"
struct U {
    r: vec4<f32>, // 宽, 高, 时间, 水位(对堤高之比)
    a: vec4<f32>, // 雨势, 电光, 决口, 疫气
    b: vec4<f32>, // 民心, 河徙, 决口段(1..4, 0无), 震动
    c: vec4<f32>, // 昼光, 船程, 船灯, 余位
    d: vec4<f32>, // 场景甲, 场景乙, 过渡(0..1), 夜色(0昼..1夜)
};
@group(0) @binding(0) var<uniform> u: U;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    var p = array<vec2<f32>, 6>(
        vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
        vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    var o: Out;
    o.pos = vec4<f32>(p[i], 0.0, 1.0);
    o.uv = vec2<f32>(p[i].x * 0.5 + 0.5, 0.5 - p[i].y * 0.5);
    return o;
}

fn h21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn vn(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = h21(i);
    let b = h21(i + vec2<f32>(1.0, 0.0));
    let c = h21(i + vec2<f32>(0.0, 1.0));
    let d = h21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var p = p0;
    var s = 0.0;
    var amp = 0.5;
    for (var i = 0; i < 5; i = i + 1) {
        s = s + amp * vn(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        amp = amp * 0.5;
    }
    return s;
}

fn boxm(p: vec2<f32>, c: vec2<f32>, h: vec2<f32>) -> f32 {
    let d = abs(p - c) - h;
    return 1.0 - smoothstep(0.0, 0.0018, max(d.x, d.y));
}

fn srgb_enc(c: vec3<f32>) -> vec3<f32> {
    let v = max(c, vec3<f32>(0.0));
    let lo = v * 12.92;
    let hi = 1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, v <= vec3<f32>(0.0031308));
}

fn srgb_dec(c: vec3<f32>) -> vec3<f32> {
    let v = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = v / 12.92;
    let hi = pow((v + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, v <= vec3<f32>(0.04045));
}

fn rain_layer(uv: vec2<f32>, t: f32, cols: f32, speed: f32, seed: f32) -> f32 {
    let cx = uv.x * cols + uv.y * cols * 0.30;
    let cid = floor(cx);
    let fx = fract(cx);
    let rnd = h21(vec2<f32>(cid, seed));
    let on = step(0.62, rnd);
    let thin = smoothstep(0.13, 0.0, abs(fx - 0.5));
    let phase = fract(uv.y * 1.5 + t * speed * (0.8 + rnd * 0.6) + rnd * 11.0);
    let streak = smoothstep(0.0, 0.04, phase) * smoothstep(0.30, 0.06, phase);
    return on * thin * streak;
}

fn scene_river(uv: vec2<f32>, p: vec2<f32>, t: f32) -> vec3<f32> {
    let water = clamp(u.r.w, 0.0, 1.6);
    let rain = clamp(u.a.x, 0.0, 1.0);
    let HOR = 0.455;

    // ---- 天：阴云压城 ----
    var col = mix(vec3<f32>(0.034, 0.044, 0.058), vec3<f32>(0.155, 0.170, 0.184), pow(smoothstep(0.0, HOR, uv.y), 0.9));
    let cl = fbm(vec2<f32>(p.x * 3.6 + t * 0.010, uv.y * 2.8 - t * 0.003));
    let cl2 = fbm(vec2<f32>(p.x * 9.0 - t * 0.016, uv.y * 6.5 + 3.0));
    col = col + vec3<f32>(0.105, 0.108, 0.115) * (cl - 0.48) * smoothstep(HOR + 0.10, 0.0, uv.y);
    col = col + vec3<f32>(0.045, 0.047, 0.050) * (cl2 - 0.5) * smoothstep(HOR, 0.05, uv.y);
    // 云隙残光
    col = col + vec3<f32>(0.12, 0.100, 0.070) * pow(smoothstep(0.05, HOR, uv.y), 2.6) * 0.34;
    // 电光
    col = col + vec3<f32>(0.40, 0.44, 0.50) * u.a.y * (0.30 + cl * 0.85);

    // ---- 远山 ----
    let r1 = 0.352 - 0.086 * fbm(vec2<f32>(p.x * 4.5 + 13.0, 1.7)) - 0.022 * fbm(vec2<f32>(p.x * 14.0, 5.0));
    let mt1 = smoothstep(r1, r1 + 0.004, uv.y) * smoothstep(HOR + 0.03, HOR - 0.01, uv.y);
    col = mix(col, vec3<f32>(0.098, 0.110, 0.119), mt1 * 0.95);
    col = col + (fbm(p * vec2<f32>(30.0, 22.0)) - 0.5) * 0.045 * mt1;
    let r2 = 0.410 - 0.062 * fbm(vec2<f32>(p.x * 8.0 + 41.0, 6.0)) - 0.016 * fbm(vec2<f32>(p.x * 24.0, 2.0));
    let mt2 = smoothstep(r2, r2 + 0.004, uv.y);
    col = mix(col, vec3<f32>(0.058, 0.068, 0.072), mt2 * 0.96);
    col = col + (fbm(p * vec2<f32>(60.0, 34.0)) - 0.5) * 0.04 * mt2;
    // 山脚水雾
    let fogb = smoothstep(HOR - 0.075, HOR - 0.008, uv.y);
    col = mix(col, vec3<f32>(0.235, 0.245, 0.250), fogb * 0.28);

    // ---- 对岸：芦荡、城垣 ----
    let far_water = HOR;
    let bank = far_water - 0.006 * fbm(vec2<f32>(p.x * 22.0, 1.0));
    let bankm = smoothstep(bank - 0.0015, bank + 0.0015, uv.y) * smoothstep(far_water + 0.003, far_water - 0.001, uv.y);
    col = mix(col, vec3<f32>(0.055, 0.062, 0.062), bankm);
    let reed_x = p.x * 260.0;
    let reed_h = 0.004 + 0.013 * abs(sin(reed_x * 0.41)) * h21(vec2<f32>(floor(reed_x), 3.0));
    let reedm = step(bank - reed_h, uv.y) * step(uv.y, bank) * step(0.5, h21(vec2<f32>(floor(reed_x), 9.0)));
    col = mix(col, vec3<f32>(0.038, 0.045, 0.043), reedm * 0.85);

    // 城：墙身、垛口、二敌楼、城门
    let cx0 = -0.175;
    let cx1 = 0.175;
    let wall_top = 0.372;
    let inx = step(cx0, p.x) * step(p.x, cx1);
    let wallv = inx * step(wall_top, uv.y) * step(uv.y, far_water + 0.001);
    col = mix(col, vec3<f32>(0.045, 0.051, 0.054), wallv);
    col = col + vec3<f32>(0.030, 0.032, 0.033) * (vn(vec2<f32>(p.x * 90.0, uv.y * 420.0)) - 0.5) * wallv;
    let merlon = inx * step(0.55, fract((p.x - cx0) * 130.0)) * step(wall_top - 0.011, uv.y) * step(uv.y, wall_top);
    col = mix(col, vec3<f32>(0.040, 0.046, 0.049), merlon);
    let tower = max(boxm(p, vec2<f32>(-0.136, 0.352), vec2<f32>(0.015, 0.026)), boxm(p, vec2<f32>(0.136, 0.352), vec2<f32>(0.015, 0.026)));
    col = mix(col, vec3<f32>(0.052, 0.058, 0.060), tower);
    let roof = max(step(abs(p.x + 0.136) * 2.2 + abs(uv.y - 0.320), 0.015), step(abs(p.x - 0.136) * 2.2 + abs(uv.y - 0.320), 0.015)) * step(uv.y, 0.322);
    col = mix(col, vec3<f32>(0.030, 0.034, 0.036), roof);
    let gate = boxm(p, vec2<f32>(0.0, 0.430), vec2<f32>(0.016, 0.017));
    col = mix(col, vec3<f32>(0.026, 0.030, 0.032), gate);
    var glow = 0.0;
    for (var i = 0; i < 7; i = i + 1) {
        let fx = -0.144 + f32(i) * 0.048;
        let fy = 0.381 + 0.003 * sin(f32(i) * 2.3);
        let d = length(vec2<f32>(p.x - fx, (uv.y - fy) * 1.35));
        let fl = 0.65 + 0.35 * sin(t * (1.8 + f32(i) * 0.63) + f32(i) * 3.0);
        glow = glow + fl * smoothstep(0.013, 0.0, d) * (0.45 + 0.55 * u.b.x);
    }
    glow = glow + 1.1 * smoothstep(0.020, 0.0, length(vec2<f32>(p.x, (uv.y - 0.430) * 1.2)));
    col = col + vec3<f32>(1.0, 0.58, 0.22) * glow * 0.11;
    col = col + vec3<f32>(1.0, 0.74, 0.42) * pow(glow, 2.4) * 0.20;

    // ---- 河 ----
    let near_low = mix(0.95, 0.715, smoothstep(0.0, 1.0, water));
    let near_water = mix(near_low, 0.672, smoothstep(1.0, 1.3, water)) - 0.040 * clamp(u.b.y, 0.0, 1.0);
    let inwater = step(far_water + 0.002, uv.y) * step(uv.y, near_water);
    let wdepth = clamp((uv.y - far_water) / max(near_water - far_water, 0.001), 0.0, 1.0);
    var wc = mix(vec3<f32>(0.205, 0.172, 0.122), vec3<f32>(0.070, 0.059, 0.044), pow(wdepth, 0.7));
    let shear = u.b.y * (uv.y - far_water) * 46.0;
    let fl1 = vn(vec2<f32>(p.x * 18.0 + shear - t * 0.55, uv.y * 80.0 + fbm(p * 4.0) * 2.0));
    let fl2 = vn(vec2<f32>(p.x * 44.0 + shear * 1.6 - t * 1.05, uv.y * 200.0));
    let fl3 = vn(vec2<f32>(p.x * 95.0 + shear * 2.4 - t * 1.7, uv.y * 420.0));
    wc = wc + vec3<f32>(0.085, 0.072, 0.048) * (fl1 - 0.5) * 1.5;
    wc = wc + vec3<f32>(0.050, 0.046, 0.032) * (fl2 - 0.5) * 1.0;
    wc = wc + vec3<f32>(0.030) * (fl3 - 0.5);
    let foam = smoothstep(0.86, 1.0, fl1 * 0.55 + fl2 * 0.5) * (0.35 + 0.65 * rain);
    wc = wc + vec3<f32>(0.40, 0.38, 0.33) * foam * 0.44;
    let shore = smoothstep(0.030 + 0.03 * u.b.y, 0.0, near_water - uv.y) * (0.4 + 0.6 * vn(vec2<f32>(p.x * 40.0, uv.y * 300.0 - t * 2.0)));
    wc = wc + vec3<f32>(0.35, 0.33, 0.29) * shore * (0.45 + 0.25 * u.b.y);
    let reflx = smoothstep(0.20, 0.0, abs(p.x)) * smoothstep(0.62, 0.0, wdepth);
    wc = wc + vec3<f32>(1.0, 0.55, 0.22) * reflx * 0.085 * (0.35 + 0.65 * vn(vec2<f32>(p.x * 60.0, uv.y * 120.0 - t * 1.1)));
    let rip = vn(vec2<f32>(p.x * 60.0, uv.y * 220.0 - t * 0.5));
    wc = wc + vec3<f32>(0.05) * smoothstep(0.88, 0.99, rip) * rain;
    wc = wc * (0.86 + 0.24 * smoothstep(0.2, 0.85, uv.y));
    col = mix(col, wc, inwater);

    let edges = smoothstep(0.004, 0.0, abs(uv.y - far_water)) * (0.3 + 0.7 * rain);
    col = col + vec3<f32>(0.22, 0.21, 0.19) * edges * 0.28;

    // ---- 近岸堤坡 ----
    let dbank = step(near_water, uv.y);
    var dc = vec3<f32>(0.062, 0.057, 0.049);
    dc = dc + vec3<f32>(0.045, 0.040, 0.030) * (fbm(p * vec2<f32>(18.0, 12.0)) - 0.5);
    let crestw = smoothstep(0.016, 0.0, uv.y - near_water);
    dc = dc + vec3<f32>(0.035, 0.030, 0.024) * crestw;
    let cell = vec2<f32>(floor(p.x * 30.0), floor((uv.y - near_water) * 52.0));
    let jit = h21(cell);
    let sx = fract(p.x * 30.0 + jit * 0.85);
    let sy = fract((uv.y - near_water) * 52.0 + fract(p.x * 15.0) * 0.5 + jit * 0.6);
    let bundle = smoothstep(0.22, 0.0, abs(sx - 0.5)) * smoothstep(0.24, 0.05, abs(sy - 0.5)) * step(0.02, uv.y - near_water);
    dc = dc + vec3<f32>(0.086, 0.068, 0.040) * bundle * (0.20 + 0.80 * vn(p * 40.0)) * (0.45 + 0.55 * jit);
    let fx24 = fract(p.x * 24.0);
    let stake = smoothstep(0.035, 0.0, fx24) * smoothstep(0.16, 0.0, uv.y - near_water);
    dc = dc + vec3<f32>(0.052, 0.038, 0.020) * stake;
    col = mix(col, dc, dbank);

    // ---- 堤上守夜灯 ----
    var dl = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let lx = -0.24 + f32(i) * 0.16;
        let ly = near_water + 0.016;
        let dd = length(vec2<f32>((p.x - lx) * 1.8, uv.y - ly));
        let fl = 0.68 + 0.32 * sin(t * (1.4 + f32(i) * 0.47) + f32(i) * 2.7);
        dl = dl + fl * smoothstep(0.014, 0.0, dd);
    }
    col = col + vec3<f32>(1.0, 0.60, 0.26) * dl * 0.20;
    col = col + vec3<f32>(1.0, 0.76, 0.44) * pow(dl, 2.0) * 0.22;

    // ---- 决口：堤身缺口 ----
    let gsec = clamp(round(u.b.z * 4.0) - 1.0, 0.0, 3.0);
    let gapx = mix(-0.46, 0.46, gsec / 3.0) + 0.12 * clamp(u.b.y, 0.0, 1.0);
    let has_gap = step(0.01, u.b.z);
    let gapc = smoothstep(0.105, 0.0, abs(p.x - gapx)) * has_gap * step(near_water - 0.002, uv.y);
    if (gapc > 0.001) {
        var gw = mix(vec3<f32>(0.135, 0.118, 0.086), vec3<f32>(0.235, 0.222, 0.192), vn(vec2<f32>(p.x * 30.0, uv.y * 110.0 - t * 2.6)));
        let gwf = smoothstep(0.58, 0.95, vn(vec2<f32>(p.x * 46.0 - t * 2.2, uv.y * 150.0 - t * 3.6)));
        gw = gw + vec3<f32>(0.34, 0.33, 0.29) * gwf * 0.55;
        col = mix(col, gw, gapc);
    }

    // ---- 改道：新河横过堤外滩地 ----
    if (u.b.y > 0.02) {
        let nline = near_water + 0.050 + (p.x + 0.90) * 0.135;
        let chw = 0.048 + 0.016 * fbm(vec2<f32>(p.x * 6.0, t * 0.15));
        let dch = abs(uv.y - nline);
        let chm = (1.0 - smoothstep(chw * 0.4, chw, dch)) * step(near_water - 0.035, uv.y) * clamp(u.b.y, 0.0, 1.0);
        if (chm > 0.003) {
            var nc = mix(vec3<f32>(0.150, 0.130, 0.098), vec3<f32>(0.082, 0.072, 0.056), vn(vec2<f32>(p.x * 26.0 - t * 0.8, uv.y * 92.0)));
            let nf = smoothstep(0.60, 0.96, vn(vec2<f32>(p.x * 38.0 + (uv.y - near_water) * 110.0 - t * 2.1, uv.y * 130.0)));
            nc = nc + vec3<f32>(0.30, 0.29, 0.26) * nf * 0.5;
            col = mix(col, nc, chm);
        }
    }
    let over = smoothstep(1.0, 1.15, water);
    let spill = over * smoothstep(0.90, 0.60, uv.y) * smoothstep(0.45, 0.9, vn(vec2<f32>(p.x * 26.0, uv.y * 70.0 - t * 2.4)));
    col = mix(col, vec3<f32>(0.34, 0.33, 0.29), spill * 0.7);

    // ---- 决口：白浪涌来 ----
    let burst = u.a.z;
    if (burst > 0.001) {
        let wave = smoothstep(0.75, 0.0, abs(uv.y - (0.40 + 0.55 * (1.0 - burst)))) * burst;
        let froth = 0.5 + 0.5 * vn(vec2<f32>(p.x * 40.0, uv.y * 90.0 - t * 6.0));
        col = mix(col, vec3<f32>(0.52, 0.50, 0.45), wave * froth * 0.85);
    }

    // ---- 天色与渡船：与县署时牌、船班共用同一时钟 ----
    let sun = clamp(u.c.x, 0.0, 1.0);
    col = col * mix(vec3<f32>(0.54, 0.68, 0.82), vec3<f32>(1.16, 1.12, 1.02), sun);
    col += vec3<f32>(0.12, 0.076, 0.034) * smoothstep(0.22, HOR, uv.y)
           * smoothstep(HOR + 0.15, HOR, uv.y) * sin(sun * 3.14159) * 0.27;
    let bx = mix(-0.19, 0.24, clamp(u.c.y, 0.0, 1.0));
    let by = mix(HOR + 0.025, near_water - 0.018, 0.48) + sin(t * 2.8) * 0.0018;
    let q = p - vec2<f32>(bx, by);
    let hull = step(abs(q.x) + abs(q.y * 3.0 + 0.004), 0.029) * step(-0.002, q.y);
    let cover = boxm(q, vec2<f32>(-0.002, -0.003), vec2<f32>(0.010, 0.006));
    let lamp = length(q * vec2<f32>(1.0, 1.65) - vec2<f32>(0.010,-0.012));
    let ferry_glow = exp(-lamp * 130.0) * (1.0 - sun * 0.55);
    let ripple = exp(-abs(q.y - 0.008 + sin(q.x * 76.0 - t * 4.0) * 0.004)*155.0)
                 * smoothstep(0.092, 0.025, abs(q.x));
    col = mix(col, vec3<f32>(0.065, 0.041, 0.023), max(hull, cover) * u.c.z);
    col += (ferry_glow*vec3<f32>(1.0, 0.62, 0.22)*0.53 + ripple*vec3<f32>(0.11, 0.10, 0.075)) * u.c.z;

    return col;
}

fn ubox(uv: vec2<f32>, c: vec2<f32>, h: vec2<f32>, soft: f32) -> f32 {
    let d = abs(uv - c) - h;
    return 1.0 - smoothstep(0.0, soft, max(d.x, d.y));
}

fn lamp_uv(uv: vec2<f32>, c: vec2<f32>, t: f32, seed: f32) -> f32 {
    let d = length((uv - c) * vec2<f32>(1.0, 1.5));
    let fl = 0.70 + 0.30 * sin(t * (1.9 + seed * 0.8) + seed * 4.0);
    return fl * (smoothstep(0.0105, 0.0, d) + 0.42 * exp(-d * 24.0));
}

// ================= 衙内：县署公堂 =================
fn scene_office(uv: vec2<f32>, p: vec2<f32>, t: f32) -> vec3<f32> {
    let night = clamp(u.d.w, 0.0, 1.0);
    // 板壁
    var col = mix(vec3<f32>(0.104, 0.082, 0.058), vec3<f32>(0.028, 0.024, 0.020), smoothstep(-0.22, 0.26, p.y));
    col = col + vec3<f32>(0.026, 0.020, 0.014) * vn(vec2<f32>(uv.x * 46.0, uv.y * 2.6));
    // 板壁竖缝
    let seam = smoothstep(0.0016, 0.0, abs(fract((uv.x - 0.5) * 26.0) - 0.5) - 0.44);
    col = col * (1.0 - 0.22 * seam * smoothstep(0.62, 0.10, uv.y));
    // 两侧格窗：窗纸外是夜雨
    let wl = ubox(uv, vec2<f32>(0.150, 0.300), vec2<f32>(0.086, 0.076), 0.0024);
    let wr = ubox(uv, vec2<f32>(0.850, 0.300), vec2<f32>(0.086, 0.076), 0.0024);
    let winm = max(wl, wr);
    var wc = mix(vec3<f32>(0.070, 0.086, 0.100), vec3<f32>(0.150, 0.166, 0.170), smoothstep(0.40, 0.20, uv.y));
    let wrain = rain_layer(vec2<f32>((uv.x - 0.5) * 3.4 + 0.5, (uv.y - 0.300) * 2.0 + 0.5), t, 34.0, 0.9, 9.1);
    wc = wc + vec3<f32>(0.20, 0.24, 0.27) * wrain * 0.55;
    let wbx = smoothstep(0.0026, 0.0, abs(fract((uv.x - 0.064) * 15.0) - 0.5) - 0.44);
    let wby = smoothstep(0.0026, 0.0, abs(fract((uv.y - 0.224) * 13.0) - 0.5) - 0.44);
    wc = mix(wc, vec3<f32>(0.026, 0.021, 0.016), clamp(max(wbx, wby), 0.0, 1.0) * 0.92);
    col = mix(col, wc, winm);
    let wfram = max(ubox(uv, vec2<f32>(0.150, 0.300), vec2<f32>(0.092, 0.082), 0.0024), ubox(uv, vec2<f32>(0.850, 0.300), vec2<f32>(0.092, 0.082), 0.0024));
    col = mix(col, vec3<f32>(0.055, 0.040, 0.026), wfram * (1.0 - winm) * 0.8);
    // 左窗下的卷架
    let rack = ubox(uv, vec2<f32>(0.150, 0.548), vec2<f32>(0.074, 0.070), 0.0022);
    col = mix(col, vec3<f32>(0.046, 0.032, 0.019), rack);
    for (var k = 0; k < 3; k = k + 1) {
        let sy = 0.500 + f32(k) * 0.052;
        col = col + vec3<f32>(0.070, 0.050, 0.028) * ubox(uv, vec2<f32>(0.150, sy), vec2<f32>(0.070, 0.0022), 0.0012);
        let sx = 0.098 + f32(k) * 0.030;
        col = mix(col, vec3<f32>(0.200, 0.175, 0.126), ubox(uv, vec2<f32>(sx, sy + 0.021), vec2<f32>(0.0085, 0.019), 0.0012));
    }
    // 右墙舆图
    let mp = ubox(uv, vec2<f32>(0.850, 0.516), vec2<f32>(0.078, 0.094), 0.0022);
    let mpi = ubox(uv, vec2<f32>(0.850, 0.516), vec2<f32>(0.070, 0.085), 0.0022);
    col = mix(col, vec3<f32>(0.072, 0.056, 0.036), mp);
    col = mix(col, vec3<f32>(0.205, 0.180, 0.130), mpi * 0.92);
    let mry = 0.516 + sin((uv.x - 0.850) * 26.0) * 0.017;
    col = mix(col, vec3<f32>(0.090, 0.160, 0.175), smoothstep(0.0024, 0.0, abs(uv.y - mry)) * mpi * 0.9);
    col = col + vec3<f32>(0.060, 0.050, 0.030) * smoothstep(0.0016, 0.0, abs(uv.x - 0.850)) * mpi * 0.5;
    // 墙裙
    col = mix(col, vec3<f32>(0.028, 0.021, 0.016), ubox(uv, vec2<f32>(0.5, 0.630), vec2<f32>(0.5, 0.044), 0.004));
    col = col + vec3<f32>(0.038, 0.028, 0.019) * ubox(uv, vec2<f32>(0.5, 0.586), vec2<f32>(0.5, 0.0030), 0.002) * 0.7;
    // 地面
    var fc = mix(vec3<f32>(0.040, 0.033, 0.026), vec3<f32>(0.014, 0.012, 0.011), smoothstep(0.740, 1.0, uv.y));
    let stone = min(smoothstep(0.032, 0.0, abs(fract((uv.x - 0.5) * 8.0) - 0.5)),
                    smoothstep(0.032, 0.0, abs(fract((uv.y - 0.735) * 9.0) - 0.5)));
    fc = fc * (1.0 - 0.48 * stone);
    col = mix(col, fc, smoothstep(0.733, 0.738, uv.y));
    // 案前一张旧毡
    let rug = ubox(uv, vec2<f32>(0.5, 0.868), vec2<f32>(0.120, 0.072), 0.004);
    let rugi = ubox(uv, vec2<f32>(0.5, 0.868), vec2<f32>(0.108, 0.060), 0.004);
    col = mix(col, vec3<f32>(0.105, 0.030, 0.020), rug * 0.9);
    col = mix(col, vec3<f32>(0.052, 0.017, 0.012), rugi);
    col = col + vec3<f32>(0.055, 0.018, 0.010) * smoothstep(0.0022, 0.0, abs(uv.x - 0.5)) * rugi;
    // 大梁
    col = mix(col, vec3<f32>(0.019, 0.015, 0.012), ubox(uv, vec2<f32>(0.5, 0.046), vec2<f32>(0.5, 0.032), 0.003));
    col = col + vec3<f32>(0.030, 0.023, 0.016) * ubox(uv, vec2<f32>(0.5, 0.081), vec2<f32>(0.5, 0.0022), 0.0018);
    // 梁下两盏挂灯
    let lampbody = max(ubox(uv, vec2<f32>(0.378, 0.130), vec2<f32>(0.013, 0.017), 0.002),
                       ubox(uv, vec2<f32>(0.622, 0.130), vec2<f32>(0.013, 0.017), 0.002));
    col = col + vec3<f32>(0.030, 0.024, 0.018) * max(smoothstep(0.0022, 0.0, abs(uv.x - 0.378)), smoothstep(0.0022, 0.0, abs(uv.x - 0.622))) * step(0.082, uv.y) * step(uv.y, 0.113) * 0.8;
    col = mix(col, vec3<f32>(0.46, 0.22, 0.09), lampbody);
    var hl = lamp_uv(uv, vec2<f32>(0.378, 0.130), t, 2.0) + lamp_uv(uv, vec2<f32>(0.622, 0.130), t, 5.0);
    col = col + vec3<f32>(1.0, 0.60, 0.24) * hl * 0.62;
    col = col + vec3<f32>(1.0, 0.78, 0.46) * pow(hl, 2.2) * 0.44;
    // 朱柱
    let colm = max(ubox(uv, vec2<f32>(0.316, 0.40), vec2<f32>(0.021, 0.40), 0.0025),
                   ubox(uv, vec2<f32>(0.684, 0.40), vec2<f32>(0.021, 0.40), 0.0025));
    var cc = mix(vec3<f32>(0.085, 0.030, 0.022), vec3<f32>(0.130, 0.046, 0.030), smoothstep(0.82, 0.02, uv.y));
    cc = cc + vec3<f32>(0.055, 0.024, 0.013) * smoothstep(0.0030, 0.0, abs(uv.x - 0.335));
    cc = cc + vec3<f32>(0.055, 0.024, 0.013) * smoothstep(0.0030, 0.0, abs(uv.x - 0.665));
    col = mix(col, cc, colm);
    // 格扇门：门外的冷雨
    let door = ubox(uv, vec2<f32>(0.5, 0.352), vec2<f32>(0.106, 0.152), 0.0025);
    let dgl = ubox(uv, vec2<f32>(0.5, 0.352), vec2<f32>(0.096, 0.142), 0.0025);
    var dc = mix(vec3<f32>(0.115, 0.132, 0.155), vec3<f32>(0.225, 0.240, 0.246), smoothstep(0.50, 0.21, uv.y));
    let rs = rain_layer(vec2<f32>((uv.x - 0.5) * 4.2 + 0.5, (uv.y - 0.352) * 2.4 + 0.5), t, 26.0, 0.9, 7.3);
    dc = dc + vec3<f32>(0.30, 0.34, 0.38) * rs * 0.70;
    let barx = smoothstep(0.030, 0.0, abs(fract((uv.x - 0.394) * 9.0) - 0.5) - 0.45);
    let bary = smoothstep(0.030, 0.0, abs(fract((uv.y - 0.210) * 10.0) - 0.5) - 0.45);
    dc = mix(dc, vec3<f32>(0.022, 0.019, 0.016), clamp(barx + bary, 0.0, 1.0) * 0.92);
    col = mix(col, dc, dgl);
    col = mix(col, vec3<f32>(0.048, 0.037, 0.027), max(door - dgl, 0.0));
    // 匾额
    let plq = ubox(uv, vec2<f32>(0.5, 0.140), vec2<f32>(0.108, 0.029), 0.0025);
    let plqi = ubox(uv, vec2<f32>(0.5, 0.140), vec2<f32>(0.100, 0.022), 0.0025);
    col = mix(col, vec3<f32>(0.094, 0.062, 0.032), plq);
    col = col + vec3<f32>(0.34, 0.24, 0.11) * max(plq - plqi, 0.0) * 1.0;
    let g1 = max(max(smoothstep(0.0028, 0.0, abs(uv.x - 0.452)), smoothstep(0.0028, 0.0, abs(uv.x - 0.478))),
                 max(smoothstep(0.0028, 0.0, abs(uv.x - 0.522)), smoothstep(0.0028, 0.0, abs(uv.x - 0.548))));
    col = col + vec3<f32>(0.26, 0.19, 0.09) * g1 * smoothstep(0.020, 0.010, abs(uv.y - 0.140)) * 0.12;
    // 案
    col = mix(col, vec3<f32>(0.046, 0.030, 0.019), ubox(uv, vec2<f32>(0.5, 0.796), vec2<f32>(0.196, 0.056), 0.003));
    col = mix(col, vec3<f32>(0.112, 0.078, 0.044), ubox(uv, vec2<f32>(0.5, 0.728), vec2<f32>(0.200, 0.020), 0.003));
    col = col + vec3<f32>(0.050, 0.034, 0.019) * ubox(uv, vec2<f32>(0.5, 0.709), vec2<f32>(0.200, 0.0022), 0.0015);
    // 卷宗、朱印、筆架
    let pp1 = ubox(uv, vec2<f32>(0.448, 0.722), vec2<f32>(0.046, 0.010), 0.002);
    let pp2 = ubox(uv, vec2<f32>(0.506, 0.732), vec2<f32>(0.038, 0.008), 0.002);
    col = mix(col, vec3<f32>(0.310, 0.276, 0.212), max(pp1, pp2));
    col = col * (1.0 - 0.34 * smoothstep(0.006, 0.0, abs(fract((uv.y - 0.716) * 60.0) - 0.5)) * pp1);
    col = mix(col, vec3<f32>(0.270, 0.052, 0.032), ubox(uv, vec2<f32>(0.478, 0.7295), vec2<f32>(0.0052, 0.0048), 0.0010));
    col = mix(col, vec3<f32>(0.070, 0.046, 0.024), ubox(uv, vec2<f32>(0.556, 0.722), vec2<f32>(0.014, 0.004), 0.0015));
    // 烛与焰
    col = mix(col, vec3<f32>(0.110, 0.082, 0.046), ubox(uv, vec2<f32>(0.586, 0.722), vec2<f32>(0.016, 0.0032), 0.0015));
    col = mix(col, vec3<f32>(0.260, 0.220, 0.156), ubox(uv, vec2<f32>(0.586, 0.702), vec2<f32>(0.0062, 0.019), 0.0015));
    let fy = 0.676 + 0.0030 * sin(t * 11.0) + 0.0015 * sin(t * 27.0);
    let fl = smoothstep(0.0100, 0.0, length(vec2<f32>((uv.x - 0.586) * 1.9, uv.y - fy)));
    col = mix(col, vec3<f32>(1.0, 0.80, 0.42), fl);
    let gw = length(vec2<f32>(uv.x - 0.586, (uv.y - 0.700) * 1.35));
    let glow = exp(-gw * 7.2) * (0.50 + 0.50 * night);
    col = col + vec3<f32>(1.0, 0.48, 0.17) * glow * 0.24;
    col = col + vec3<f32>(1.0, 0.64, 0.30) * exp(-gw * 20.0) * 0.40;
    // 两盏挂灯落在地砖上的暖光
    let pool = exp(-length(vec2<f32>((uv.x - 0.378) * 1.15, (uv.y - 0.792) * 2.7)) * 10.0)
             + exp(-length(vec2<f32>((uv.x - 0.622) * 1.15, (uv.y - 0.792) * 2.7)) * 10.0);
    col = col + vec3<f32>(1.0, 0.50, 0.20) * pool * 0.055;
    // 案后两名书吏
    let clerk = max(figure(uv, vec2<f32>(0.430, 0.748), 0.96, 0.0), figure(uv, vec2<f32>(0.574, 0.754), 0.88, 0.0));
    col = mix(col, vec3<f32>(0.014, 0.012, 0.010), clerk * 0.82);
    col = col + vec3<f32>(0.32, 0.14, 0.05) * exp(-length(vec2<f32>((uv.x - 0.430) * 1.6, (uv.y - 0.700) * 3.2)) * 9.0) * 0.05;
    return col;
}

fn gridline(v: f32, w: f32) -> f32 {
    return smoothstep(w, 0.0, abs(fract(v + 0.5) - 0.5));
}

// 一个人影：脚踩在 base，s 是身高倍率，umb>0 时撑一把伞。
fn figure(uv: vec2<f32>, base: vec2<f32>, s: f32, umb: f32) -> f32 {
    let q = (base - uv) / (0.062 * s);
    let head = smoothstep(0.150, 0.122, length(q - vec2<f32>(0.0, 0.845)));
    let shoulders = smoothstep(0.230, 0.175, length((q - vec2<f32>(0.0, 0.650)) * vec2<f32>(1.0, 1.9)));
    let tt = clamp(q.y / 0.70, 0.0, 1.0);
    let hw = mix(0.100, 0.150, tt) + 0.022 * sin(tt * 3.14159);
    let robe = step(abs(q.x), hw) * step(-0.005, q.y) * step(q.y, 0.70);
    var f = max(head, max(shoulders * step(0.50, q.y), robe));
    if (umb > 0.001) {
        let canopy = smoothstep(0.62, 0.50, length((q - vec2<f32>(0.0, 1.17)) * vec2<f32>(1.0, 3.3))) * step(1.06, q.y);
        let stem = step(abs(q.x), 0.030) * step(0.70, q.y) * step(q.y, 1.20);
        f = max(f, umb * max(canopy, stem));
    }
    return f;
}

// ================= 市井：夜雨长街 =================
fn scene_city_old(uv: vec2<f32>, p: vec2<f32>, t: f32) -> vec3<f32> {
    let hor = 0.478;
    let gxl = max(0.470 - uv.x, 0.0);
    let gxr = max(uv.x - 0.470, 0.0);
    let ygl = hor + gxl / 0.62;
    let ytl = hor + gxl / 2.4;
    let ygr = hor + gxr / 0.62;
    let ytr = hor + gxr / 2.4;
    let sideL = step(0.0, 0.470 - uv.x) * step(uv.y, ygl);
    let sideR = step(0.0, uv.x - 0.470) * step(uv.y, ygr);

    // ---- 天：墨色，城门口泛一点暖 ----
    var col = mix(vec3<f32>(0.0035, 0.0048, 0.0085), vec3<f32>(0.019, 0.020, 0.023), smoothstep(0.06, hor, uv.y));
    col = col + vec3<f32>(0.011, 0.012, 0.015) * (fbm(vec2<f32>(p.x * 3.1 + t * 0.008, uv.y * 3.4)) - 0.46);
    let vpg = exp(-length(vec2<f32>((uv.x - 0.470) * 2.3, (uv.y - hor) * 1.15)) * 5.0);
    col = col + vec3<f32>(0.085, 0.046, 0.016) * vpg * 0.60;

    // ---- 街面：透视铺石，雨水反光 ----
    let street = smoothstep(hor + 0.002, hor + 0.016, uv.y);
    let dep = max(uv.y - hor, 0.005);
    let px = (uv.x - 0.470) / dep;
    let seam = max(gridline(px * 0.55, 0.010), gridline(1.0 / dep * 0.135, 0.022));
    var sc = mix(vec3<f32>(0.023, 0.021, 0.018), vec3<f32>(0.010, 0.010, 0.010), smoothstep(hor, 1.0, uv.y));
    sc = sc + vec3<f32>(0.010, 0.009, 0.008) * (vn(vec2<f32>(uv.x * 70.0, uv.y * 90.0)) - 0.5);
    sc = sc * (1.0 - 0.55 * seam);
    let wet = smoothstep(0.42, 0.80, vn(vec2<f32>(uv.x * 12.0, uv.y * 16.0)));
    sc = sc + vec3<f32>(0.012, 0.015, 0.020) * wet;
    col = mix(col, sc, street);

    // ---- 城门、城楼 ----
    let wall = ubox(uv, vec2<f32>(0.470, hor + 0.014), vec2<f32>(0.070, 0.058), 0.0015);
    col = mix(col, vec3<f32>(0.009, 0.009, 0.011), wall);
    let mer = wall * step(0.52, fract((uv.x - 0.400) * 168.0)) * step(uv.y, hor - 0.041);
    col = mix(col, vec3<f32>(0.005, 0.005, 0.006), mer);
    let tw = ubox(uv, vec2<f32>(0.470, hor - 0.054), vec2<f32>(0.031, 0.015), 0.0012);
    col = mix(col, vec3<f32>(0.009, 0.009, 0.010), tw);
    let rx = abs(uv.x - 0.470);
    let ry = hor - 0.080 + rx * 1.10;
    let roof = step(ry, uv.y) * step(uv.y, ry + 0.010) * step(rx, 0.054);
    col = mix(col, vec3<f32>(0.005, 0.005, 0.006), roof);
    col = col + vec3<f32>(0.040, 0.032, 0.024) * smoothstep(0.0016, 0.0, abs(uv.y - ry - 0.010)) * step(rx, 0.054);
    let gbox = ubox(uv, vec2<f32>(0.470, hor + 0.032), vec2<f32>(0.0125, 0.018), 0.0012);
    let gtop = smoothstep(0.0125, 0.0105, length((uv - vec2<f32>(0.470, hor + 0.014)) * vec2<f32>(1.0, 1.15)));
    col = mix(col, vec3<f32>(0.34, 0.170, 0.055), max(gbox, gtop));
    col = col + vec3<f32>(1.0, 0.58, 0.22) * exp(-length(vec2<f32>(uv.x - 0.470, (uv.y - hor - 0.024) * 0.80)) * 13.0) * 0.36;

    // ---- 两侧店面：墙身 ----
    var wcol = vec3<f32>(0.013, 0.012, 0.012);
    wcol = wcol + vec3<f32>(0.008, 0.007, 0.006) * (vn(vec2<f32>(uv.x * 52.0, uv.y * 22.0)) - 0.5);
    wcol = wcol * (0.66 + 0.34 * smoothstep(hor, hor + 0.22, uv.y));
    let face = sideL * step(ytl, uv.y) + sideR * step(ytr, uv.y);
    col = mix(col, wcol, clamp(face, 0.0, 1.0));
    // 瓦檐
    let etl = 0.008 + (ygl - ytl) * 0.10;
    let etr = 0.008 + (ygr - ytr) * 0.10;
    let roofL = sideL * step(ytl - etl, uv.y) * step(uv.y, ytl);
    let roofR = sideR * step(ytr - etr, uv.y) * step(uv.y, ytr);
    col = mix(col, vec3<f32>(0.006, 0.006, 0.007), max(roofL, roofR) * 0.9);
    col = col + vec3<f32>(0.030, 0.024, 0.018) * smoothstep(0.0014, 0.0, abs(uv.y - ytl)) * sideL;
    col = col + vec3<f32>(0.030, 0.024, 0.018) * smoothstep(0.0014, 0.0, abs(uv.y - ytr)) * sideR;
    col = col + vec3<f32>(0.020, 0.017, 0.014) * smoothstep(0.0014, 0.0, abs(uv.y - (ytl - etl))) * sideL * 0.8;
    col = col + vec3<f32>(0.020, 0.017, 0.014) * smoothstep(0.0014, 0.0, abs(uv.y - (ytr - etr))) * sideR * 0.8;
    // 窗火
    var win = 0.0;
    for (var i = 0; i < 3; i = i + 1) {
        let k = f32(i);
        let lx = 0.414 - k * 0.047;
        let g = max(0.470 - lx, 0.0);
        let g0 = hor + g / 0.62;
        let t0 = hor + g / 2.4;
        let hh = g0 - t0;
        let fk = 0.55 + 0.45 * sin(t * (1.1 + k * 0.7) + k * 2.9);
        win = max(win, ubox(uv, vec2<f32>(lx, t0 + hh * 0.40), vec2<f32>(0.007 + hh * 0.050, 0.010 + hh * 0.075), 0.0016) * fk);
        win = max(win, ubox(uv, vec2<f32>(0.940 - lx, t0 + hh * 0.55), vec2<f32>(0.007 + hh * 0.050, 0.010 + hh * 0.075), 0.0016) * (0.65 + 0.35 * sin(t * 1.7 + k * 4.0)));
    }
    col = col + vec3<f32>(0.52, 0.26, 0.075) * win;
    col = col + vec3<f32>(0.10, 0.05, 0.016) * pow(win, 0.7);
    // 一间开着门的店
    let dlx = 0.335;
    let dg = max(0.470 - dlx, 0.0);
    let dg0 = hor + dg / 0.62;
    let dt0 = hor + dg / 2.4;
    let dh = dg0 - dt0;
    let doorway = ubox(uv, vec2<f32>(dlx, dt0 + dh * 0.55), vec2<f32>(0.005 + dh * 0.030, 0.008 + dh * 0.070), 0.0016);
    col = mix(col, vec3<f32>(0.30, 0.145, 0.045), doorway);
    col = col + vec3<f32>(0.16, 0.075, 0.020) * smoothstep(0.014, 0.0, abs(uv.x - dlx)) * exp(-abs(uv.y - dt0 - dh * 0.55) * 8.0);

    // ---- 沿街灯笼与湿地倒影 ----
    var glow = 0.0;
    var refl = 0.0;
    var lantern = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let k = f32(i);
        let lx = 0.442 - k * 0.043;
        let g = max(0.470 - lx, 0.0);
        let ly = hor + g / 2.4 + 0.028 + k * 0.010;
        let fl2 = 0.72 + 0.28 * sin(t * (1.7 + k * 0.6) + k * 2.3);
        let d = length((uv - vec2<f32>(lx, ly)) * vec2<f32>(1.0, 1.40));
        lantern = max(lantern, smoothstep(0.0110, 0.0088, d));
        glow = glow + fl2 * exp(-d * 20.0);
        let rxw = 0.940 - lx;
        let d2 = length((uv - vec2<f32>(rxw, ly + 0.004)) * vec2<f32>(1.0, 1.40));
        lantern = max(lantern, smoothstep(0.0105, 0.0084, d2));
        glow = glow + 0.9 * fl2 * exp(-d2 * 20.0);
        let gl = hor + g / 0.62;
        let wob = sin(uv.y * 46.0 + t * 1.6 + k * 2.1) * 0.0035;
        refl = refl + exp(-abs(uv.x - lx + wob) * 52.0) * exp(-max(uv.y - gl, 0.0) * 2.1) * step(gl, uv.y) * fl2;
        refl = refl + exp(-abs(uv.x - rxw - wob) * 52.0) * exp(-max(uv.y - gl, 0.0) * 2.1) * step(gl, uv.y) * fl2 * 0.9;
    }
    col = mix(col, vec3<f32>(0.42, 0.13, 0.045), lantern);
    col = col + vec3<f32>(1.0, 0.46, 0.16) * glow * 0.14;
    col = col + vec3<f32>(1.0, 0.66, 0.32) * pow(glow, 2.5) * 0.20;
    col = col + vec3<f32>(0.60, 0.30, 0.10) * refl * 0.26 * street;

    // ---- 粥棚 ----
    let ina = step(0.336, uv.x) * step(uv.x, 0.474);
    let ay = 0.742 + (uv.x - 0.336) * 0.050;
    let awn = ina * step(ay, uv.y) * step(uv.y, ay + 0.017);
    col = mix(col, vec3<f32>(0.070, 0.030, 0.021), awn);
    col = col + vec3<f32>(0.045, 0.018, 0.010) * (vn(vec2<f32>(uv.x * 90.0, uv.y * 34.0)) - 0.5) * awn;
    col = col + vec3<f32>(0.22, 0.105, 0.035) * smoothstep(0.0020, 0.0, abs(uv.y - ay - 0.017)) * ina * 0.75;
    col = col * (1.0 - 0.30 * smoothstep(0.4, 0.0, abs(fract((uv.x - 0.336) * 26.0) - 0.5)) * awn);
    let postL = ubox(uv, vec2<f32>(0.344, 0.802), vec2<f32>(0.0032, 0.046), 0.0012);
    let postR = ubox(uv, vec2<f32>(0.466, 0.802), vec2<f32>(0.0032, 0.046), 0.0012);
    col = mix(col, vec3<f32>(0.030, 0.019, 0.012), max(postL, postR));
    let cnt = ubox(uv, vec2<f32>(0.405, 0.822), vec2<f32>(0.057, 0.0105), 0.0012);
    col = mix(col, vec3<f32>(0.048, 0.030, 0.018), cnt);
    col = col + vec3<f32>(0.055, 0.030, 0.012) * smoothstep(0.0016, 0.0, abs(uv.y - 0.8115)) * step(0.348, uv.x) * step(uv.x, 0.462);
    let dA = length((uv - vec2<f32>(0.382, 0.806)) * vec2<f32>(1.0, 0.58));
    let dB = length((uv - vec2<f32>(0.430, 0.806)) * vec2<f32>(1.0, 0.58));
    let pot = max(smoothstep(0.021, 0.017, dA), smoothstep(0.019, 0.015, dB));
    let rim = max(smoothstep(0.021, 0.018, dA) - smoothstep(0.017, 0.014, dA),
                  smoothstep(0.019, 0.016, dB) - smoothstep(0.015, 0.012, dB));
    col = mix(col, vec3<f32>(0.016, 0.014, 0.012), pot);
    col = col + vec3<f32>(0.30, 0.15, 0.045) * rim;
    col = col + vec3<f32>(0.55, 0.30, 0.09) * (smoothstep(0.016, 0.010, dA) + smoothstep(0.014, 0.009, dB)) * 0.22;
    let steam = fbm(vec2<f32>(uv.x * 34.0 + sin(uv.y * 9.0 + t * 0.6) * 0.8, uv.y * 11.0 - t * 0.30));
    let stm = smoothstep(0.52, 0.86, steam) * step(0.700, uv.y) * step(uv.y, 0.800)
        * smoothstep(0.700, 0.745, uv.y) * smoothstep(0.352, 0.372, uv.x) * smoothstep(0.468, 0.446, uv.x);
    col = col + vec3<f32>(0.26, 0.235, 0.20) * stm * 0.22;
    let shedglow = exp(-length(vec2<f32>(uv.x - 0.406, (uv.y - 0.792) * 1.55)) * 6.0);
    col = col + vec3<f32>(1.0, 0.52, 0.18) * shedglow * 0.13;
    let ban = ubox(uv, vec2<f32>(0.3365, 0.720), vec2<f32>(0.0050, 0.026), 0.0010);
    col = mix(col, vec3<f32>(0.22, 0.055, 0.038), ban);
    col = col + vec3<f32>(0.35, 0.10, 0.05) * smoothstep(0.0012, 0.0, abs(uv.x - 0.3365)) * step(0.700, uv.y) * step(uv.y, 0.744) * 0.5;

    // ---- 人 ----
    let q0 = vec2<f32>(0.500, 0.848);
    let q1 = vec2<f32>(0.527, 0.845);
    let q2 = vec2<f32>(0.552, 0.842);
    let q3 = vec2<f32>(0.576, 0.839);
    let shad = max(
        max(smoothstep(0.030, 0.0, length((uv - q0 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0))),
            smoothstep(0.030, 0.0, length((uv - q1 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0)))),
        max(smoothstep(0.028, 0.0, length((uv - q2 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0))),
            smoothstep(0.026, 0.0, length((uv - q3 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0)))));
    col = col * (1.0 - 0.40 * shad);
    var fig = 0.0;
    fig = max(fig, figure(uv, q0, 1.00, 1.0));
    fig = max(fig, figure(uv, q1, 0.94, 1.0));
    fig = max(fig, figure(uv, q2, 0.88, 0.0));
    fig = max(fig, figure(uv, q3, 0.82, 1.0));
    fig = max(fig, figure(uv, vec2<f32>(0.458, 0.844), 1.02, 0.0));
    fig = max(fig, figure(uv, vec2<f32>(0.372, 0.840), 0.86, 0.0));
    fig = max(fig, figure(uv, vec2<f32>(0.432, 0.600), 0.42, 1.0));
    fig = max(fig, figure(uv, vec2<f32>(0.505, 0.596), 0.38, 0.0));
    fig = max(fig, figure(uv, vec2<f32>(0.450, 0.542), 0.22, 0.0));
    let heat = exp(-length(vec2<f32>(uv.x - 0.410, (uv.y - 0.800) * 1.3)) * 7.0);
    let figc = mix(vec3<f32>(0.005, 0.006, 0.008), vec3<f32>(0.030, 0.016, 0.007), heat * 0.6);
    col = mix(col, figc, fig);
    col = col + vec3<f32>(0.35, 0.16, 0.05) * exp(-length(vec2<f32>(uv.x - 0.410, (uv.y - 0.880) * 1.1)) * 4.2) * 0.10 * street;
    return col;
}

// ================= 市井：夜雨长街（纵深版） =================
fn scene_city(uv: vec2<f32>, p: vec2<f32>, t: f32) -> vec3<f32> {
    let vx = 0.500;
    let vy = 0.512;
    let dx = uv.x - vx;
    let d = uv.y - vy;
    let halfw = max(d, 0.0) * 0.80;
    let in_street = step(0.0, d) * step(abs(dx), halfw);

    // 天：窄窄一线，压在城门后面
    var col = mix(vec3<f32>(0.0018, 0.0028, 0.0050), vec3<f32>(0.009, 0.011, 0.014), smoothstep(0.0, vy, uv.y));
    let cl = fbm(vec2<f32>(p.x * 3.4 + t * 0.008, uv.y * 3.6));
    col = col + vec3<f32>(0.014, 0.015, 0.018) * (cl - 0.46);
    col = col + vec3<f32>(0.070, 0.038, 0.014) * exp(-length(vec2<f32>(dx * 3.0, (uv.y - 0.455) * 1.3)) * 5.0) * 0.34;

    // 街面：湿石、透视缝、灯影
    var sc = mix(vec3<f32>(0.0105, 0.0095, 0.0080), vec3<f32>(0.0038, 0.0038, 0.0040), smoothstep(vy, 1.0, uv.y));
    let dep = max(d, 0.012);
    let sx = dx / dep;
    let seam = max(gridline(sx * 0.9, 0.030), gridline(0.55 / dep, 0.055));
    sc = sc * (1.0 - 0.40 * seam);
    sc = sc + vec3<f32>(0.012, 0.011, 0.009) * (vn(vec2<f32>(uv.x * 90.0, uv.y * 120.0)) - 0.5);
    let wet = smoothstep(0.35, 0.78, vn(vec2<f32>(uv.x * 9.0, uv.y * 12.0)));
    sc = sc + vec3<f32>(0.008, 0.010, 0.012) * wet;
    col = mix(col, sc, in_street);

    // 两侧屋宇：只留中间一条街
    let bhalf = select(0.128 + (vy - uv.y) * 0.34, halfw, d > 0.0);
    let bmask = smoothstep(bhalf - 0.0025, bhalf + 0.0025, abs(dx));
    var bcol = vec3<f32>(0.014, 0.012, 0.010);
    bcol = bcol + vec3<f32>(0.010, 0.008, 0.006) * (vn(vec2<f32>(uv.x * 60.0, uv.y * 26.0)) - 0.5);
    col = mix(col, bcol, bmask);
    // 檐口线
    let eave = smoothstep(0.0060, 0.0, abs(abs(dx) - bhalf));
    col = col + vec3<f32>(0.105, 0.062, 0.028) * eave * 0.55;
    // 门板竖缝
    let post = bmask * smoothstep(0.0016, 0.0, abs(fract((uv.x - 0.5) * 12.0) - 0.5) - 0.46);
    col = col + vec3<f32>(0.012, 0.009, 0.006) * post;

    // 窗火：两侧各三扇
    var win = 0.0;
    for (var i = 0; i < 3; i = i + 1) {
        let k = f32(i);
        let wy = 0.408 + k * 0.098;
        let wx = 0.318 - k * 0.052;
        let flick = 0.62 + 0.38 * sin(t * (1.1 + k * 0.6) + k * 3.1);
        win = max(win, ubox(uv, vec2<f32>(wx, wy), vec2<f32>(0.014, 0.020), 0.0018) * flick);
        win = max(win, ubox(uv, vec2<f32>(1.0 - wx, wy + 0.018), vec2<f32>(0.013, 0.018), 0.0018) * (0.58 + 0.42 * sin(t * 1.5 + k * 2.2)));
    }
    col = col + vec3<f32>(0.46, 0.22, 0.070) * win * 0.85;
    col = col + vec3<f32>(0.13, 0.055, 0.014) * pow(win, 0.7);

    // 城门与城楼：远处一小座
    let wall = ubox(uv, vec2<f32>(vx, 0.470), vec2<f32>(0.105, 0.038), 0.0015);
    var wc = vec3<f32>(0.022, 0.020, 0.018);
    wc = wc + vec3<f32>(0.010) * (vn(vec2<f32>(uv.x * 150.0, uv.y * 260.0)) - 0.5);
    col = mix(col, wc, wall);
    let mer = wall * step(0.55, fract((uv.x - vx + 0.105) * 150.0)) * step(uv.y, 0.446);
    col = mix(col, vec3<f32>(0.013, 0.012, 0.012), mer);
    let rx = abs(dx);
    let roofy = 0.406 + rx * 1.05;
    let roof = step(roofy, uv.y) * step(uv.y, roofy + 0.011) * step(rx, 0.058);
    col = mix(col, vec3<f32>(0.012, 0.011, 0.011), roof);
    col = col + vec3<f32>(0.11, 0.065, 0.030) * smoothstep(0.0015, 0.0, abs(uv.y - roofy - 0.011)) * step(rx, 0.058) * 0.8;
    let gbody = ubox(uv, vec2<f32>(vx, 0.478), vec2<f32>(0.0155, 0.0155), 0.0012) * step(0.474, uv.y) * step(uv.y, 0.502);
    let garch = smoothstep(0.0155, 0.0125, length(vec2<f32>(dx, uv.y - 0.474))) * step(uv.y, 0.476);
    let gate = max(gbody, garch);
    col = mix(col, vec3<f32>(0.62, 0.30, 0.080), gate);
    col = col + vec3<f32>(1.0, 0.62, 0.24) * exp(-length(vec2<f32>(dx, (uv.y - 0.478) * 1.1)) * 26.0) * 0.34;
    col = col + vec3<f32>(1.0, 0.55, 0.20) * exp(-length(vec2<f32>(dx, (uv.y - 0.478) * 0.9)) * 9.0) * 0.075;

    // 沿街灯笼、暖光与湿地倒影
    var lamp = 0.0;
    var glow = 0.0;
    var refl = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let k = f32(i);
        let ly = 0.392 + k * 0.104;
        let lx = 0.302 - k * 0.034;
        let rw = 1.0 - lx;
        let fl = 0.78 + 0.22 * sin(t * (1.6 + k * 0.7) + k * 2.1);
        let dl = length((uv - vec2<f32>(lx, ly)) * vec2<f32>(1.0, 1.45));
        let dr = length((uv - vec2<f32>(rw, ly)) * vec2<f32>(1.0, 1.45));
        lamp = max(lamp, max(smoothstep(0.0105, 0.0084, dl), smoothstep(0.0105, 0.0084, dr)));
        glow = glow + fl * (exp(-dl * 22.0) + 0.9 * exp(-dr * 22.0));
        let wob = sin(uv.y * 42.0 + t * 1.7 + k * 2.0) * 0.004;
        refl = refl + exp(-abs(uv.x - lx - wob) * 64.0) * exp(-max(uv.y - 0.60, 0.0) * 2.2) * step(0.60, uv.y) * fl;
        refl = refl + exp(-abs(uv.x - rw - wob) * 64.0) * exp(-max(uv.y - 0.60, 0.0) * 2.2) * step(0.60, uv.y) * fl * 0.9;
    }
    col = mix(col, vec3<f32>(0.55, 0.16, 0.050), lamp);
    col = col + vec3<f32>(1.0, 0.52, 0.18) * glow * 0.16;
    col = col + vec3<f32>(1.0, 0.70, 0.34) * pow(max(glow, 0.0), 2.4) * 0.22;
    col = col + vec3<f32>(0.55, 0.26, 0.090) * refl * 0.30 * in_street;

    // 粥棚：支在街左
    let ina = step(0.286, uv.x) * step(uv.x, 0.458);
    let ay = 0.700 + (uv.x - 0.286) * 0.055;
    let awn = ina * step(ay, uv.y) * step(uv.y, ay + 0.016);
    col = mix(col, vec3<f32>(0.075, 0.032, 0.022), awn);
    col = col + vec3<f32>(0.045, 0.018, 0.010) * (vn(vec2<f32>(uv.x * 90.0, uv.y * 34.0)) - 0.5) * awn;
    col = col + vec3<f32>(0.22, 0.105, 0.035) * smoothstep(0.0020, 0.0, abs(uv.y - ay - 0.016)) * ina * 0.75;
    col = col * (1.0 - 0.30 * smoothstep(0.4, 0.0, abs(fract((uv.x - 0.286) * 26.0) - 0.5)) * awn);
    let postL = ubox(uv, vec2<f32>(0.296, 0.770), vec2<f32>(0.0030, 0.046), 0.0012);
    let postR = ubox(uv, vec2<f32>(0.450, 0.770), vec2<f32>(0.0030, 0.046), 0.0012);
    col = mix(col, vec3<f32>(0.030, 0.019, 0.012), max(postL, postR));
    let cnt = ubox(uv, vec2<f32>(0.373, 0.792), vec2<f32>(0.055, 0.0105), 0.0012);
    col = mix(col, vec3<f32>(0.048, 0.030, 0.018), cnt);
    col = col + vec3<f32>(0.055, 0.030, 0.012) * smoothstep(0.0016, 0.0, abs(uv.y - 0.7815)) * step(0.318, uv.x) * step(uv.x, 0.428);
    let dA = length((uv - vec2<f32>(0.346, 0.778)) * vec2<f32>(1.0, 0.58));
    let dB = length((uv - vec2<f32>(0.404, 0.778)) * vec2<f32>(1.0, 0.58));
    let pot = max(smoothstep(0.0125, 0.0095, dA), smoothstep(0.0115, 0.0088, dB));
    let rim = max(smoothstep(0.0125, 0.0110, dA) - smoothstep(0.0105, 0.0090, dA),
                  smoothstep(0.0115, 0.0102, dB) - smoothstep(0.0097, 0.0084, dB));
    col = mix(col, vec3<f32>(0.016, 0.014, 0.012), pot);
    col = col + vec3<f32>(0.16, 0.080, 0.024) * rim;
    col = col + vec3<f32>(0.30, 0.150, 0.045) * (smoothstep(0.010, 0.005, dA) + smoothstep(0.009, 0.004, dB)) * 0.30;
    let steam = fbm(vec2<f32>(uv.x * 34.0 + sin(uv.y * 9.0 + t * 0.6) * 0.8, uv.y * 11.0 - t * 0.30));
    let stm = smoothstep(0.52, 0.86, steam) * step(0.690, uv.y) * step(uv.y, 0.790)
        * smoothstep(0.690, 0.735, uv.y) * smoothstep(0.300, 0.322, uv.x) * smoothstep(0.444, 0.420, uv.x);
    col = col + vec3<f32>(0.26, 0.235, 0.20) * stm * 0.20;
    let shedglow = exp(-length(vec2<f32>(uv.x - 0.375, (uv.y - 0.766) * 1.55)) * 6.0);
    col = col + vec3<f32>(1.0, 0.52, 0.18) * shedglow * 0.12;
    let ban = ubox(uv, vec2<f32>(0.292, 0.682), vec2<f32>(0.0050, 0.024), 0.0010);
    col = mix(col, vec3<f32>(0.22, 0.055, 0.038), ban);
    col = col + vec3<f32>(0.35, 0.10, 0.05) * smoothstep(0.0012, 0.0, abs(uv.x - 0.292)) * step(0.660, uv.y) * step(uv.y, 0.704) * 0.5;

    // 人：粥棚前一条队
    let q0 = vec2<f32>(0.487, 0.862);
    let q1 = vec2<f32>(0.516, 0.858);
    let q2 = vec2<f32>(0.544, 0.854);
    let q3 = vec2<f32>(0.572, 0.850);
    let shad = max(
        max(smoothstep(0.030, 0.0, length((uv - q0 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0))),
            smoothstep(0.030, 0.0, length((uv - q1 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0)))),
        max(smoothstep(0.028, 0.0, length((uv - q2 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0))),
            smoothstep(0.026, 0.0, length((uv - q3 - vec2<f32>(0.0, 0.004)) * vec2<f32>(1.0, 5.0)))));
    col = col * (1.0 - 0.40 * shad);
    var fig = 0.0;
    fig = max(fig, figure(uv, q0, 1.00, 1.0));
    fig = max(fig, figure(uv, q1, 0.94, 1.0));
    fig = max(fig, figure(uv, q2, 0.88, 0.0));
    fig = max(fig, figure(uv, q3, 0.82, 1.0));
    fig = max(fig, figure(uv, vec2<f32>(0.444, 0.850), 1.02, 0.0));
    fig = max(fig, figure(uv, vec2<f32>(0.326, 0.846), 0.86, 0.0));
    fig = max(fig, figure(uv, vec2<f32>(0.410, 0.700), 0.40, 1.0));
    fig = max(fig, figure(uv, vec2<f32>(0.478, 0.694), 0.36, 0.0));
    let heat = exp(-length(vec2<f32>(uv.x - 0.375, (uv.y - 0.772) * 1.3)) * 7.0);
    let figc = mix(vec3<f32>(0.005, 0.006, 0.008), vec3<f32>(0.030, 0.016, 0.007), heat * 0.6);
    col = mix(col, figc, fig);
    col = col + vec3<f32>(0.35, 0.16, 0.05) * exp(-length(vec2<f32>(uv.x - 0.375, (uv.y - 0.86) * 1.1)) * 5.0) * 0.045 * in_street;
    return col;
}

fn scene_pick(id: i32, uv: vec2<f32>, p: vec2<f32>, t: f32) -> vec3<f32> {
    if (id == 1) { return scene_office(uv, p, t); }
    if (id == 2) { return scene_city(uv, p, t); }
    return scene_river(uv, p, t);
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let t = u.r.z;
    let asp = max(u.r.x, 1.0) / max(u.r.y, 1.0);
    let sh = 0.0045 * u.b.w;
    let uv = in.uv + vec2<f32>(sin(t * 61.0) * sh, cos(t * 47.0) * sh * 0.6);
    let p = vec2<f32>((uv.x - 0.5) * asp, uv.y - 0.5);
    let ia = i32(clamp(u.d.x, 0.0, 3.0) + 0.5);
    let ib = i32(clamp(u.d.y, 0.0, 3.0) + 0.5);
    let m = smoothstep(0.0, 1.0, clamp(u.d.z, 0.0, 1.0));
    var col: vec3<f32>;
    if (m < 0.002) {
        col = scene_pick(ia, uv, p, t);
    } else if (m > 0.998) {
        col = scene_pick(ib, uv, p, t);
    } else {
        col = mix(scene_pick(ia, uv, p, t), scene_pick(ib, uv, p, t), m);
    }

    let night = clamp(u.d.w, 0.0, 1.0);
    col = col * mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.80, 0.88, 1.04), night * 0.62);

    let rid = select(ia, ib, m >= 0.5);
    var rain_amt = 1.0;
    if (rid == 1) { rain_amt = 0.08; } else if (rid == 2) { rain_amt = 0.42; }
    let ra = rain_layer(uv, t, 70.0, 0.55, 1.0);
    let rb = rain_layer(uv, t, 42.0, 0.42, 2.7);
    let rc = rain_layer(uv, t, 120.0, 0.70, 5.1);
    let rn = (ra + 0.85 * rb + 0.45 * rc) * clamp(u.a.x, 0.0, 1.0);
    col = col + vec3<f32>(0.55, 0.61, 0.68) * rn * 0.30 * rain_amt;

    col = mix(col, col * vec3<f32>(0.90, 1.03, 0.90) + vec3<f32>(0.012, 0.02, 0.008), clamp(u.a.w, 0.0, 1.0) * 0.7);

    let vg = length((uv - vec2<f32>(0.5, 0.52)) * vec2<f32>(1.25, 1.05));
    col = col * (1.0 - 0.44 * pow(vg, 2.2));
    col = col + (h21(uv * u.r.xy * 0.5 + fract(t) * 31.0) - 0.5) * 0.016;

    // 画布是 sRGB 目标：Shader 里的颜色按“屏幕色”写，先在显示空间压一层对比，
    // 再转回线性交给硬件编码。否则暗部会被二次提亮，夜里像起了一层灰雾。
    var d = srgb_enc(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)));
    d = pow(d, vec3<f32>(1.38));
    d = mix(d, d * d * (3.0 - 2.0 * d), 0.18);
    col = srgb_dec(d);
    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
"#;

/// 每一帧送给着色器的状态。
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    pub r: [f32; 4],
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
    pub d: [f32; 4],
}

pub struct Scene {
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl Scene {
    pub fn new(surface: wgpu::Surface<'static>, device: &wgpu::Device, adapter: &wgpu::Adapter) -> Scene {
        let config = surface.get_default_config(adapter, 1, 1).unwrap();
        surface.configure(device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ink"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene-u"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ink-pipe"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(config.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene-bg"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });

        Scene { surface, config, pipeline, uniforms, bind_group }
    }

    pub fn draw(&mut self, canvas: &HtmlCanvasElement, device: &wgpu::Device, queue: &wgpu::Queue, u: Uniforms) {
        let ratio = web_sys::window().unwrap().device_pixel_ratio();
        let w = ((canvas.client_width() as f64 * ratio) as u32).max(1);
        let h = ((canvas.client_height() as f64 * ratio) as u32).max(1);
        if w != self.config.width || h != self.config.height {
            canvas.set_width(w);
            canvas.set_height(h);
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(device, &self.config);
        }
        queue.write_buffer(&self.uniforms, 0, bytemuck::cast_slice(&[u]));

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                self.surface.configure(device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ink"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.03, g: 0.04, b: 0.05, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..6, 0..1);
        }
        queue.submit([encoder.finish()]);
        queue.present(frame);
    }
}
