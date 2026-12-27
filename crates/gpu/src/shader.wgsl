// Pixel-for-pixel the same picture as art::draw::raster_at. All sampling is by whole texel.
struct View { size: vec2f, scale: f32, lit: u32, ambient: vec4f, srgb: u32, steps: f32, pad: vec2u }
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var ground: texture_2d<f32>;
@group(1) @binding(0) var world: texture_2d<f32>;
@group(1) @binding(1) var lamps: texture_2d<f32>;

fn corner(i: u32) -> vec2f { return vec2f(f32(i & 1u), f32(i >> 1u)); }
fn place(p: vec2f, size: vec2f) -> vec4f { return vec4f(p.x / size.x * 2.0 - 1.0, 1.0 - p.y / size.y * 2.0, 0.0, 1.0); }

struct Quad {
  @builtin(position) pos: vec4f,
  @location(0) @interpolate(flat) src: vec4i,
  @location(1) @interpolate(flat) dst: vec4i,
  @location(2) @interpolate(flat) tint: vec4f,
  @location(3) @interpolate(flat) flags: u32,
}
@vertex fn quad(@builtin(vertex_index) i: u32, @location(0) src: vec4i, @location(1) at: vec4i, @location(2) tint: u32, @location(3) flags: u32) -> Quad {
  var o: Quad;
  let k = i32(view.scale);
  o.dst = at * k;
  o.src = src;
  let lean = (bitcast<i32>(flags) >> 16u) * k;
  o.pos = place(vec2f(o.dst.xy) + corner(i) * vec2f(o.dst.zw) + vec2f(select(f32(min(lean, 0)), f32(max(lean, 0)), (i & 1u) == 1u), 0.0), view.size);
  o.tint = vec4f(f32(tint >> 16u & 255u), f32(tint >> 8u & 255u), f32(tint & 255u), f32(tint >> 24u)) / 255.0;
  o.flags = flags;
  return o;
}
fn out(c: vec3f) -> vec3f {
  if view.srgb == 0u { return c; }
  return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}
@fragment fn paint(q: Quad) -> @location(0) vec4f {
  var p = vec2i(q.pos.xy) - q.dst.xy;
  let lean = bitcast<i32>(q.flags) >> 16u;
  if lean != 0 {
    p.x -= lean * (q.dst.w - 1 - p.y) / q.dst.w;
    if p.x < 0 || p.x >= q.dst.z { discard; }
  }
  var s = p * q.src.zw / q.dst.zw;
  if (q.flags & 2u) != 0u { s.x = q.src.z - 1 - s.x; }
  s += q.src.xy;
  var c: vec4f;
  if (q.flags & 1u) != 0u { c = textureLoad(ground, s, 0); } else { c = textureLoad(atlas, s, 0); }
  let a = c.a * q.tint.a;
  if a <= 0.0 { discard; }
  let rgb = select(c.rgb * q.tint.rgb, q.tint.rgb, (q.flags >> 2u & 7u) == 1u);
  return vec4f(out(rgb) * a, a);
}

struct Lamp { @builtin(position) pos: vec4f, @location(0) d: vec2f, @location(1) @interpolate(flat) c: vec3f }
@vertex fn lamp(@builtin(vertex_index) i: u32, @location(0) at: vec4i, @location(1) color: u32) -> Lamp {
  var o: Lamp;
  o.d = corner(i) * 2.0 - 1.0;
  o.pos = place(vec2f(at.xy) + o.d * f32(at.z), view.size);
  o.c = vec3f(f32(color >> 16u & 255u), f32(color >> 8u & 255u), f32(color & 255u)) / 255.0 * f32(at.w) / 256.0;
  return o;
}
@fragment fn shine(l: Lamp) -> @location(0) vec4f {
  let k = max(1.0 - dot(l.d, l.d), 0.0);
  return vec4f(l.c * k * k, 0.0);
}

@vertex fn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0); }
@fragment fn enlarge(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let p = vec2i(pos.xy) / i32(view.scale);
  var c = textureLoad(world, p, 0).rgb;
  if view.lit != 0u {
    // lamplight lifts the ambient without clipping, and one step is taken for all three channels
    let l = 1.0 - (1.0 - min(textureLoad(lamps, p, 0).rgb, vec3f(1.0))) * (1.0 - view.ambient.rgb);
    let m = max(max(l.r, l.g), max(l.b, 0.001));
    c *= l * (floor(m * view.steps + 0.5) / view.steps / m);
  }
  return vec4f(out(c), 1.0);
}
