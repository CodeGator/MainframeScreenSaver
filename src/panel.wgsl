// Draws the panel as a heap of shapes, back to front, each a quad that works out its own look.

struct Frame {
    // The window's size in pixels.
    res: vec2f,
    // Where the view's top left corner goes, and how many pixels one of the photograph's takes.
    origin: vec2f,
    view: vec2f,
    scale: f32,
    // How bright the room is, and how much of the picture is left as it fades.
    room: f32,
    fade: f32,
    neon: u32,
};

@group(0) @binding(0) var<uniform> frame: Frame;

struct Shape {
    @location(0) pos: vec2f,
    @location(1) half: vec2f,
    @location(2) kind: u32,
    @location(3) level: f32,
    @location(4) data: u32,
    @location(5) extra: u32,
};

struct Point {
    @builtin(position) at: vec4f,
    // From the shape's center, in the photograph's pixels.
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) half: vec2f,
    @location(2) @interpolate(flat) kind: u32,
    @location(3) @interpolate(flat) level: f32,
    @location(4) @interpolate(flat) data: u32,
    @location(5) @interpolate(flat) extra: u32,
    @location(6) world: vec2f,
};

@vertex
fn vs(@builtin(vertex_index) i: u32, s: Shape) -> Point {
    let corner = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    // A little over, for the soft edge and shadow.
    let reach = s.half + vec2f(2.5);
    let p = corner * reach;
    let pixel = frame.origin + (s.pos + p - frame.view) * frame.scale;
    var out: Point;
    out.at = vec4f(pixel.x / frame.res.x * 2.0 - 1.0, 1.0 - pixel.y / frame.res.y * 2.0, 0.0, 1.0);
    out.p = p;
    out.half = s.half;
    out.kind = s.kind;
    out.level = s.level;
    out.data = s.data;
    out.extra = s.extra;
    out.world = s.pos + p;
    return out;
}

fn rgb(c: u32) -> vec3f {
    return vec3f(f32((c >> 16u) & 255u), f32((c >> 8u) & 255u), f32(c & 255u)) / 255.0;
}

// How much of the pixel is inside, given the distance to the edge.
fn inside(d: f32) -> f32 {
    return clamp(0.5 - d * frame.scale, 0.0, 1.0);
}

fn box_edge(p: vec2f, half: vec2f, round: f32) -> f32 {
    let q = abs(p) - half + round;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - round;
}

fn noise(p: vec2f) -> f32 {
    return fract(sin(dot(floor(p), vec2f(12.9898, 78.233))) * 43758.5453);
}

// The room's light falls from above and a little to the left.
fn room_light(world: vec2f) -> f32 {
    let d = (world - vec2f(330.0, 40.0)) / vec2f(900.0, 520.0);
    return frame.room * (1.15 - 0.45 * dot(d, d));
}

// Colors are premultiplied, so that no alpha at all means light added.
fn paint(color: vec3f, alpha: f32, world: vec2f) -> vec4f {
    return vec4f(color * room_light(world) * alpha, alpha) * frame.fade;
}

fn over(under: vec4f, color: vec3f, alpha: f32) -> vec4f {
    return vec4f(color * alpha, alpha) + under * (1.0 - alpha);
}

@fragment
fn fs(in: Point) -> @location(0) vec4f {
    let p = in.p;
    let r = in.half.x;
    let d = length(p);
    let up = -(p.x * 0.45 + p.y * 0.9) / max(r, 0.001);
    switch in.kind {
        // A flat plate, with a bevel.
        case 0u: {
            let edge = box_edge(p, in.half, 1.5);
            var c = rgb(in.data) * (0.97 + 0.06 * noise(in.world * 1.7));
            let top = smoothstep(1.6, 0.0, p.y + in.half.y);
            let bottom = smoothstep(1.6, 0.0, in.half.y - p.y);
            c += 0.16 * top - 0.16 * bottom;
            return paint(c, inside(edge), in.world);
        }
        // A screw head.
        case 1u: {
            var c = vec3f(0.62, 0.63, 0.61) + 0.25 * up;
            if abs(p.x + p.y) < 0.55 && d < r * 0.8 {
                c *= 0.45;
            }
            return paint(c, inside(d - r), in.world);
        }
        // A lamp: a chrome ring and a cap, with the neon glowing in its middle.
        case 2u, 3u: {
            let pale = in.kind == 2u;
            var out = paint(vec3f(0.0), 0.35 * inside(length(p - vec2f(0.8, 1.6)) - r), in.world);
            let ring = select(vec3f(0.13, 0.14, 0.15), vec3f(0.80, 0.81, 0.79), pale) + 0.18 * up;
            out = over(out, ring * room_light(in.world) * frame.fade, inside(d - r) * frame.fade);
            var cap = select(vec3f(0.075, 0.072, 0.075), vec3f(0.52, 0.53, 0.50), pale);
            cap += 0.10 * up * (1.0 - d / r);
            let shine = smoothstep(r * 0.34, 0.0, length(p - vec2f(-0.22, -0.3) * r));
            cap = cap * room_light(in.world) + shine * 0.45 * frame.room;
            var glow = rgb(select(in.data, frame.neon, in.data == 0u));
            let core = smoothstep(r * 0.75, 0.0, d);
            glow = glow * (0.75 + 0.35 * core) + vec3f(core * core * 0.55);
            cap = mix(cap, glow, in.level * (0.55 + 0.45 * smoothstep(r * 0.8, r * 0.25, d)));
            return over(out, cap * frame.fade, inside(d - r * 0.74) * frame.fade);
        }
        // A toggle switch, its lever up when thrown.
        case 4u: {
            let nut = d - r * 0.95;
            var out = paint(vec3f(0.70, 0.71, 0.69) + 0.2 * up, inside(nut), in.world);
            let tip = vec2f(0.0, select(r * 0.95, -r * 0.95, in.level > 0.5));
            let along = clamp(dot(p, tip) / dot(tip, tip), 0.0, 1.0);
            let lever = length(p - tip * along) - r * (0.22 + 0.16 * along);
            let c = vec3f(0.82, 0.83, 0.82) - 0.35 * p.x / r;
            out = over(out, vec3f(0.12) * frame.fade, inside(d - r * 0.45) * frame.fade);
            return over(out, c * room_light(in.world) * frame.fade, inside(lever) * frame.fade);
        }
        // A pointer knob, turned to one of its four marks.
        case 5u: {
            let angle = in.level;
            let q = vec2f(cos(angle) * p.x + sin(angle) * p.y, -sin(angle) * p.x + cos(angle) * p.y);
            let body = length(q) - r * 0.75;
            let nose = max(abs(q.x) - (q.y + in.half.y) * 0.55, q.y);
            let nose_edge = max(nose, -q.y - in.half.y);
            let edge = min(body, nose_edge);
            var c = vec3f(0.10, 0.10, 0.11) + 0.12 * up;
            if abs(q.x) < 0.7 && q.y < -r * 0.35 {
                c = vec3f(0.85);
            }
            return paint(c, inside(edge), in.world);
        }
        // A large black dial.
        case 6u: {
            var c = vec3f(0.08, 0.08, 0.09) + 0.14 * up * d / r;
            if d < r * 0.82 && abs(p.x) < 0.9 && p.y < 0.0 {
                c = vec3f(0.8);
            }
            c += smoothstep(r * 0.4, 0.0, length(p - vec2f(-0.35, -0.4) * r)) * 0.3;
            return paint(c, inside(d - r), in.world);
        }
        // A small push button.
        case 7u: {
            var c = vec3f(0.12, 0.12, 0.13) + 0.22 * up * d / r;
            if d > r * 0.72 {
                c = vec3f(0.6) + 0.25 * up;
            }
            return paint(c, inside(d - r), in.world);
        }
        // A letter.
        case 8u: {
            let cell = vec2i(floor((p / in.half * 0.5 + 0.5) * vec2f(5.0, 7.0)));
            // Smoothed by sampling about the pixel.
            var cover = 0.0;
            let step = 0.28 / frame.scale;
            for (var sy = -1; sy <= 1; sy++) {
                for (var sx = -1; sx <= 1; sx++) {
                    let at = (p + vec2f(f32(sx), f32(sy)) * step) / in.half * 0.5 + 0.5;
                    if all(at >= vec2f(0.0)) && all(at < vec2f(1.0)) {
                        let g = vec2u(at * vec2f(5.0, 7.0));
                        var row: u32;
                        if g.y < 4u {
                            row = in.data >> (5u * (3u - g.y));
                        } else {
                            row = in.extra >> (5u * (6u - g.y));
                        }
                        cover += f32((row >> (4u - g.x)) & 1u) / 9.0;
                    }
                }
            }
            let pale = (in.data >> 24u) == 1u;
            let c = select(vec3f(0.07, 0.08, 0.09), vec3f(0.82, 0.83, 0.80), pale);
            return paint(c, cover, in.world);
        }
        // A fuse cap.
        case 9u: {
            var out = paint(vec3f(0.0), 0.35 * inside(length(p - vec2f(1.0, 2.0)) - r), in.world);
            let c = vec3f(0.09, 0.09, 0.10) + 0.13 * up * d / r;
            return over(out, c * room_light(in.world) * frame.fade, inside(d - r) * frame.fade);
        }
        // Light spilling from a lamp onto the panel around it.
        default: {
            let glow = rgb(select(in.data, frame.neon, in.data == 0u));
            let near = max(1.0 - d / r, 0.0);
            return vec4f(glow * near * near * in.level * 0.34 * frame.fade, 0.0);
        }
    }
}
