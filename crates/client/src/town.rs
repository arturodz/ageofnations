//! Buildings and the light around them. A building is one picture with the height of each of its pixels, and a picture of
//! its plot: the light it leaves on the ground and where the ground is worn (art/kit/make.py, spritegen's town.rs).
//!
//! All shadows of a frame meet in one buffer. Red is shade, green the deeper shade close to things, blue how high above
//! that place the shade still reaches. A point at height z is dark if the shade reaches higher than z over the place where
//! its sun ray meets the ground: so shadows bend over roofs, and nothing darkens what throws it.
use crate::art::*;
use macroquad::{miniquad::{FilterMode as Filter, TextureFormat, TextureParams}, prelude::*};

/// Atlas pixels per tile of height.
pub const UP: f32 = 78.38;
/// Where light goes while it falls one tile, on the map: on screen 0.80 to the right and 0.25 toward the viewer.
pub const RAY: Vec2 = vec2(0.7425, -0.3889);

/// A building's ground: its place in the picture of all plots, and the tiles its plan has along a side.
#[derive(Clone, Copy)]
pub struct Plot { pub at: Frame, pub tiles: f32 }

/// How a building is drawn: whole, only what stands behind or in front of the animals in its yard, or in water.
#[derive(Clone, Copy)]
pub enum Part { Whole = 4, Back = 5, Front = 6, Wet = 7 }

/// Reads shade for the sprite shader; `sun` and `rim` take a pixel of the screen and its height to the buffer.
pub const SHADED: &str = "
uniform sampler2D height; uniform sampler2D shades; uniform vec4 sun; uniform float rim;
float tall(vec2 at) { return texture2D(height, at).a * 4.0; }
/// How dark it is at height z, 0 to 1. Shade must reach `slack` higher to count, or things would shade themselves.
float dark(float z, float slack) {
#ifdef LIGHT
    return 0.0;
#else
    vec2 at = vec2(gl_FragCoord.x * sun.x + z * sun.z, rim + gl_FragCoord.y * sun.y - z * sun.w);
    // Three looks a few pixels apart make its edge as soft as that of a shadow on the ground.
    vec3 top = vec3(texture2D(shades, at).b, texture2D(shades, at + sun.xy * vec2(3.5, 1.5)).b, texture2D(shades, at - sun.xy * vec2(2.0, 3.5)).b) * 4.5;
    return dot(smoothstep(vec3(slack), vec3(slack + 0.20), top - z), vec3(0.3334));
#endif
}
const vec3 DUSK = vec3(0.50, 0.51, 0.56);
";

/// See `Art::mask`, `Art::lay` and `Art::soft`. extra.x 0 is a sprite's outline from page extra.y, below 0 a plot, above 0 the
/// roundness of a soft shape over extra.yz with a core of extra.w. The first two reach as high as the larger of extra.zw.
/// They come in order from far down the light to near its source, so that the highest shade covers the others.
pub const MASK: &str = "
varying vec2 uv; varying vec4 color; varying vec4 extra;
uniform sampler2D shade;
void main() {
    float high = clamp(max(extra.z, extra.w), 0.0, 4.5) / 4.5;
    if (extra.x > 0.5) {
        vec2 q = pow(abs(extra.yz) + 0.0001, vec2(extra.x));
        float a = 1.0 - smoothstep(extra.w, 1.0, pow(q.x + q.y, 1.0 / extra.x));
        gl_FragColor = vec4(0.0, color.g * a, 0.0, color.g * a);
    } else if (extra.x < -0.5) {
        // In the open the sky still lights a shadow to 0.45; under a roof it is darker.
        float l = texture2D(shade, uv).a;
        float a = clamp((1.0 - l) / 0.55, 0.0, 1.0) * color.a;
        gl_FragColor = vec4(a * color.r, clamp((0.45 - l) / 0.20, 0.0, 1.0) * color.r * color.a, a * high, a);
    } else {
        float a = page(extra.y, uv).a * color.a;
        gl_FragColor = vec4(a * color.r, 0.0, a * high, a);
    }
}";

fn grey(bytes: &[u8], size: Vec2) -> Texture2D {
    let params = TextureParams { format: TextureFormat::Alpha, width: size.x as u32, height: size.y as u32, min_filter: Filter::Linear, mag_filter: Filter::Linear, ..Default::default() };
    Texture2D::from_miniquad_texture(unsafe { get_internal_gl() }.quad_context.new_texture_from_data_and_format(bytes, params))
}

/// Heights, and light and wear of the plots, one byte each.
pub struct Ground { pub height: Texture2D, pub shade: Texture2D, pub worn: Texture2D, size: Vec2 }
impl Ground {
    /// `high` is the size of the picture of heights, `size` that of the plots.
    pub fn of(height: &[u8], high: Vec2, shade: &[u8], worn: &[u8], size: Vec2) -> Ground {
        Ground { height: grey(height, high), shade: grey(shade, size), worn: grey(worn, size), size }
    }
    /// Macroquad does not look after textures of this kind.
    pub fn free(self) { for t in [self.height, self.shade, self.worn] { unsafe { get_internal_gl() }.quad_context.delete_texture(t.raw_miniquad_id()) } }
}

/// From atlas pixels right of and below a place on level ground to tiles on the map.
pub fn tiles(d: Vec2) -> Vec2 { vec2(d.x / 128.0 + d.y / 64.0, d.y / 64.0 - d.x / 128.0) }

/// How high the shade of a square plan of `size` tiles reaches at `d` from its middle, along each of its two far sides;
/// the larger counts. Never more than the truth, so a building's own shade stays below its own walls.
pub fn reach(d: Vec2, size: f32) -> Vec2 { vec2((d.x - size / 2.0) / RAY.x, (d.y + size / 2.0) / RAY.y) }

impl Art {
    pub fn plot(&self, s: Spr) -> Option<Plot> { self.plots.get(&s).copied() }
    /// Scale of a building's picture on `size` tiles: 1 except for building sites and rubble, which serve several sizes.
    pub fn fit(&self, s: Spr, size: f32) -> f32 { self.plot(s).map_or(1.0, |p| size / p.tiles) }

    /// Cuts a plot into pieces, `n` along each side: where their corners are in tiles from the middle, and in the picture.
    pub fn spread(&self, p: Plot, k: f32, n: usize) -> impl Iterator<Item = ([Vec2; 4], [Vec2; 4])> {
        let (f, size) = (p.at, self.ground_art.size);
        (0..n * n).map(move |i| {
            let c = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| vec2((i % n + a) as f32 / n as f32 * (f.w - 1.0) + 0.5, (i / n + b) as f32 / n as f32 * (f.h - 1.0) + 0.5));
            // The picture has half the atlas's scale. Half a pixel is left out at the edge, or the neighbours would show.
            (c.map(|c| tiles((c - vec2(f.ax, f.ay)) * 2.0 * k)), c.map(|c| (c + vec2(f.x, f.y)) / size))
        })
    }
    /// The shade of a plot, into the shadow buffer; `dim` weakens it.
    pub fn lay(&mut self, to: [Vec2; 4], uv: [Vec2; 4], high: [Vec2; 4], light: f32, dim: f32) {
        self.push(to, uv, Color::new(light, 0.0, 0.0, dim), high.map(|h| vec4(-1.0, 0.0, h.x, h.y)));
    }
    /// The worn ground of a plot.
    pub fn wear(&mut self, to: [Vec2; 4], uv: [Vec2; 4], earth: [Vec2; 4], c: Color, light: f32) {
        self.push(to, earth, c, uv.map(|v| vec4(v.x, v.y, 0.0, light)));
    }
    /// Draws a building with the middle of its plan at `at`.
    #[allow(clippy::too_many_arguments)]
    pub fn block(&mut self, s: Spr, at: Vec2, scale: f32, color: Color, light: f32, charred: f32, part: Part) { self.slab(s, at, scale, color, light, charred.min(1.0) * 0.45, part) }
    /// The same while it is being built, `done` from 0 to 1.
    pub fn rising(&mut self, s: Spr, at: Vec2, scale: f32, color: Color, light: f32, done: f32) {
        let top = self.frame(s).ay / 78.4;
        self.slab(s, at, scale, color, light, 0.5 + (top * done.powf(1.35) / 5.0).clamp(0.0, 1.0) * 0.48, Part::Whole)
    }
    fn slab(&mut self, s: Spr, at: Vec2, scale: f32, color: Color, light: f32, state: f32, part: Part) {
        let f = self.frame(s);
        let mode = 10.0 + part as i32 as f32 + state + self.page(s);
        let light = light + 10.0 * self.snow;
        // Corners relative to the middle, in tile sides to the right and toward the viewer.
        let e = |x: f32, y: f32| vec4(light, mode, (x - f.ax) / 90.51, (y - f.ay) / 45.25);
        self.push(corners(self.bounds(s, at, scale, false)), self.uv(s, 0.0, false), color, [e(0.0, 0.0), e(f.w, 0.0), e(f.w, f.h), e(0.0, f.h)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shade_never_reaches_above_the_walls_that_throw_it() {
        // A point at height z over the plan: its ray lands where the plan's own shade reaches no higher than z.
        for (x, y, z) in [(1.0, -1.0, 1.0), (-1.0, 1.0, 2.0), (0.0, 0.0, 0.5), (0.99, 0.99, 3.0)] { assert!(reach(vec2(x, y) + RAY * z, 2.0).max_element() <= z + 0.001) }
        // Another building next to it, down the light, is hit; one up the light is not.
        assert!(reach(vec2(2.0, -0.5) + RAY * 0.5, 2.0).max_element() > 0.6);
        assert!(reach(vec2(-2.0, 0.5) + RAY * 2.0, 2.0).max_element() < 2.0);
    }
    #[test]
    fn the_ray_leans_as_the_art_was_lit() {
        let screen = vec2((RAY.x - RAY.y) * 64.0, (RAY.x + RAY.y) * 32.0);
        assert!((screen - vec2(0.80 * 90.51, 0.25 * 45.25)).length() < 0.05);
        assert!((tiles(screen) - RAY).length() < 0.001);
    }
}
