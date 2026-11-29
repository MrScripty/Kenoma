// Shaders for the 3D viewport: lit triangles (solids and meshes) and
// constant-width lines. Colours arrive in linear light; the colour target
// stores sRGB-encoded values, so each fragment shader encodes its result.

struct Globals {
    view_proj: mat4x4<f32>,
    // xyz: camera position in the world.
    eye: vec4<f32>,
    // xy: target size in physical pixels. z: physical pixels per logical pixel.
    viewport: vec4<f32>,
    // xyz: unit vector from the scene towards the sun.
    sun_direction: vec4<f32>,
    // rgb: light reflected per unit albedo by a surface facing the sun.
    sun: vec4<f32>,
    // rgb: the same for a surface facing straight up / straight down.
    sky: vec4<f32>,
    ground: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;

fn srgb_from_linear(linear: vec3<f32>) -> vec3<f32> {
    let c = clamp(linear, vec3<f32>(0.0), vec3<f32>(1.0));
    let low = c * 12.92;
    let high = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, c <= vec3<f32>(0.0031308));
}

// ------------------------------------------------------------ lit triangles

struct LitInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // Per instance: the four columns of the model matrix, then the colour.
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
    @location(6) color: vec4<f32>,
    // Per vertex: a colour multiplied with the instance's (white unless a
    // mesh is coloured by a field).
    @location(7) tint: vec4<f32>,
};

struct LitOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};

@vertex
fn vs_lit(in: LitInput) -> LitOutput {
    let model = mat4x4<f32>(in.model_0, in.model_1, in.model_2, in.model_3);
    let world = model * vec4<f32>(in.position, 1.0);
    // Normals transform by the cofactor matrix of the model's linear part,
    // which stays correct when a unit shape is stretched unevenly (a long
    // thin cylinder, a flat box).
    let c0 = in.model_0.xyz;
    let c1 = in.model_1.xyz;
    let c2 = in.model_2.xyz;
    let normal = cross(c1, c2) * in.normal.x + cross(c2, c0) * in.normal.y + cross(c0, c1) * in.normal.z;

    var out: LitOutput;
    out.clip = globals.view_proj * world;
    out.world = world.xyz;
    out.normal = normal;
    out.color = in.color * in.tint;
    return out;
}

// Share of light a dielectric surface mirrors at normal incidence, and the
// roughness and metalness the browser viewer gives every material.
const DIELECTRIC_REFLECTANCE: f32 = 0.04;
const ROUGHNESS: f32 = 0.65;
const METALNESS: f32 = 0.05;

@fragment
fn fs_lit(in: LitOutput) -> @location(0) vec4<f32> {
    let to_eye = normalize(globals.eye.xyz - in.world);
    var normal = in.normal;
    let normal_length = length(normal);
    if normal_length > 1e-20 {
        normal = normal / normal_length;
    } else {
        normal = to_eye;
    }
    // Surfaces are double-sided: light whichever side faces the camera.
    if dot(normal, to_eye) < 0.0 {
        normal = -normal;
    }

    let albedo = in.color.rgb * (1.0 - METALNESS);
    let to_sun = globals.sun_direction.xyz;
    let facing_sun = max(dot(normal, to_sun), 0.0);
    let hemisphere = mix(globals.ground.rgb, globals.sky.rgb, 0.5 * normal.y + 0.5);
    var lit = albedo * (hemisphere + globals.sun.rgb * facing_sun);

    // A broad, faint highlight (GGX distribution, constant visibility).
    let half_vector = normalize(to_sun + to_eye);
    let alpha = ROUGHNESS * ROUGHNESS;
    let alpha2 = alpha * alpha;
    let n_dot_h = max(dot(normal, half_vector), 0.0);
    let denominator = n_dot_h * n_dot_h * (alpha2 - 1.0) + 1.0;
    let distribution = alpha2 / (denominator * denominator);
    let reflectance = mix(vec3<f32>(DIELECTRIC_REFLECTANCE), in.color.rgb, METALNESS);
    lit += reflectance * globals.sun.rgb * (distribution * 0.25 * facing_sun);

    return vec4<f32>(srgb_from_linear(lit), in.color.a);
}

// ------------------------------------------------------------------- lines

struct LineInput {
    @builtin(vertex_index) corner: u32,
    // Per instance. xyz: start of the segment; w: width in logical pixels.
    @location(0) start: vec4<f32>,
    // xyz: end of the segment.
    @location(1) end: vec4<f32>,
    @location(2) color: vec4<f32>,
};

struct LineOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};

// Smallest clip-space w a line end may have; ends nearer the camera plane
// than this are slid along the segment until they reach it.
const MIN_W: f32 = 1e-4;

@vertex
fn vs_line(in: LineInput) -> LineOutput {
    var out: LineOutput;
    out.color = in.color;

    var a = globals.view_proj * vec4<f32>(in.start.xyz, 1.0);
    var b = globals.view_proj * vec4<f32>(in.end.xyz, 1.0);
    if a.w < MIN_W && b.w < MIN_W {
        // Wholly behind the camera: emit a point outside the clip volume.
        out.clip = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        return out;
    }
    if a.w < MIN_W {
        a = mix(a, b, (MIN_W - a.w) / (b.w - a.w));
    } else if b.w < MIN_W {
        b = mix(b, a, (MIN_W - b.w) / (a.w - b.w));
    }

    // Work in physical pixels so the quad has the same thickness everywhere.
    let half_size = 0.5 * globals.viewport.xy;
    let a_px = a.xy / a.w * half_size;
    let b_px = b.xy / b.w * half_size;
    var along = b_px - a_px;
    let length_px = length(along);
    if length_px > 1e-6 {
        along = along / length_px;
    } else {
        along = vec2<f32>(1.0, 0.0);
    }
    let across = vec2<f32>(-along.y, along.x);
    let half_width = 0.5 * in.start.w * globals.viewport.z;

    // Two triangles: corners 0-1-2 and 3-4-5 of the quad around the segment.
    // `at_end` picks the segment end, `side` the edge of the quad.
    var at_end = array<f32, 6>(0.0, 1.0, 0.0, 0.0, 1.0, 1.0);
    var side = array<f32, 6>(-1.0, -1.0, 1.0, 1.0, -1.0, 1.0);
    let e = at_end[in.corner];
    let s = side[in.corner];
    let base = mix(a, b, e);
    // Each end is pushed out by half the width so consecutive segments of a
    // polyline overlap at their joint instead of leaving a notch.
    let offset_px = across * (s * half_width) + along * ((2.0 * e - 1.0) * half_width);
    out.clip = vec4<f32>(base.xy + offset_px / half_size * base.w, base.z, base.w);
    return out;
}

@fragment
fn fs_line(in: LineOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(srgb_from_linear(in.color.rgb), in.color.a);
}
