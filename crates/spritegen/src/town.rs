//! Buildings made by `art/kit/make.py`: the picture, how high above the ground each of its pixels is, the light it leaves
//! on the ground around it, and the ground its feet have worn bare.
use crate::{resize, sheet, Frame, ATLAS_W};
use image::{GrayImage, Luma, RgbaImage};
use std::{collections::BTreeMap, fmt::Write as _, fs};

const DIR: &str = "art/town";
/// Picture pixels per tile of width, and per tile of height. The pictures of the ground have half as many.
pub const PX: f32 = 128.0;
const UP: f32 = 78.38;
/// What 255 means in a height picture, in tiles.
const TALLEST: f32 = 4.0;
/// Light above this is as good as open sun: cutting it off keeps the pictures of the ground small.
const OPEN: f32 = 0.94;

/// Writes a file for each style and people into assets/town, and one for what all share. Of `loose`, walls and gates go
/// with their style; the rest is given back.
pub fn pack(loose: Vec<Frame>) -> Vec<Frame> {
    let mut lines: Vec<String> = fs::read_dir(DIR).unwrap().filter_map(|f| fs::read_to_string(f.ok()?.path().to_str()?.strip_suffix(".txt").filter(|n| !n.ends_with("sample"))?.to_string() + ".txt").ok()).flat_map(|t| t.lines().map(String::from).collect::<Vec<_>>()).collect();
    lines.sort();
    let mut files: BTreeMap<String, (Vec<Frame>, Vec<GrayImage>, Vec<(Frame, f32)>)> = BTreeMap::new();
    for l in &lines {
        let (name, rest) = l.split_once(' ').expect("NAME and six numbers");
        let v: Vec<f32> = rest.split_whitespace().map(|v| v.parse().unwrap()).collect();
        let [tiles, ppt, ax, ay, sx, sy] = v[..] else { panic!("{l}: six numbers wanted") };
        let open = |kind: &str| image::open(format!("{DIR}/{name}{kind}.png")).unwrap_or_else(|e| panic!("{name}{kind}: {e}"));
        let (img, high, shade) = (open("").to_rgba8(), open(".height").to_luma8(), open(".shade").to_luma8());
        let k = PX / ppt;
        let small = resize(&img, (img.width() as f32 * k).round() as u32, (img.height() as f32 * k).round() as u32);
        let k = (small.width() as f32 / img.width() as f32, small.height() as f32 / img.height() as f32);
        // The highest of what a pixel covers: an average with the emptiness beside a roof would be a place in mid-air.
        let high = GrayImage::from_fn(small.width(), small.height(), |x, y| {
            let (x0, y0) = ((x as f32 / k.0) as u32, (y as f32 / k.1) as u32);
            let (x1, y1) = (((x + 1) as f32 / k.0).ceil() as u32, ((y + 1) as f32 / k.1).ceil() as u32);
            Luma([(y0..y1.min(high.height())).flat_map(|y| (x0..x1.min(high.width())).map(move |x| (x, y))).map(|(x, y)| high.get_pixel(x, y).0[0]).max().unwrap_or(0)])
        });
        let (ax, ay) = (ax * k.0, ay * k.1);
        let file = files.entry(name.split_once('_').map_or("common", |n| n.0).into()).or_default();
        file.2.push((ground(name, &small, &high, (ax, ay), &shade, (sx, sy), tiles), tiles));
        file.0.push(Frame { name: name.into(), img: small, ax, ay });
        file.1.push(high);
    }
    let mut rest = vec![];
    for f in loose {
        let Some(file) = f.name.split_once('_').and_then(|n| files.get_mut(n.0)) else { rest.push(f); continue };
        // A wall is as flat as a unit: it has no heights.
        file.1.push(GrayImage::new(f.img.width(), f.img.height()));
        file.0.push(f);
    }
    let _ = fs::remove_dir_all("assets/town");
    fs::create_dir_all("assets/town").unwrap();
    for (name, (pictures, heights, grounds)) in files {
        let (img, spots, mut index) = sheet(&pictures, ATLAS_W / 2, 2);
        img.save(format!("assets/town/{name}.png")).unwrap();
        // Heights lie where the pictures do, at half their size, each from the first pixel of its picture.
        let mut out = GrayImage::new(img.width() / 2, img.height() / 2);
        for (h, &(x, y)) in heights.iter().zip(&spots) {
            for (u, v) in (0..h.height().div_ceil(2)).flat_map(|v| (0..h.width().div_ceil(2)).map(move |u| (u, v))) {
                let top = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().filter_map(|(a, b)| h.get_pixel_checked(u * 2 + a, v * 2 + b)).map(|p| p.0[0]).max().unwrap();
                out.put_pixel(x / 2 + u, y / 2 + v, Luma([top]));
            }
        }
        out.save(format!("assets/town/{name}.height.png")).unwrap();
        let (grounds, tiles): (Vec<Frame>, Vec<f32>) = grounds.into_iter().unzip();
        let (img, _, plots) = sheet(&grounds, ATLAS_W / 2, 2);
        img.save(format!("assets/town/{name}.plot.png")).unwrap();
        // The game also needs to know how many tiles a building takes.
        for (l, t) in plots.lines().zip(tiles) { writeln!(index, "{l} {t}").unwrap() }
        fs::write(format!("assets/town/{name}.txt"), index).unwrap();
        println!("packed {name}: {} pictures, {} rows", pictures.len(), out.height() * 2);
    }
    rest
}
/// The ground around a building: red the light on it, green how worn it is.
fn ground(name: &str, img: &RgbaImage, high: &GrayImage, (ax, ay): (f32, f32), shade: &GrayImage, (sx, sy): (f32, f32), tiles: f32) -> Frame {
    // Room for the shade and for a worn edge around the plan.
    let half = (tiles * 0.5 + 0.55) * PX;
    let dark = |p: &(u32, u32, &Luma<u8>)| (p.2.0[0] as f32) < OPEN * 255.0;
    let (mut l, mut t, mut r, mut b) = (half, half / 2.0, half, half / 2.0);
    for (x, y, _) in shade.enumerate_pixels().filter(dark) { (l, t, r, b) = (l.max(sx - x as f32), t.max(sy - y as f32), r.max(x as f32 - sx), b.max(y as f32 - sy)) }
    let (gx, gy) = ((l / 2.0).ceil() + 2.0, (t / 2.0).ceil() + 2.0);
    let (w, h) = ((gx + r / 2.0) as u32 + 3, (gy + b / 2.0) as u32 + 3);
    // Every pixel of the picture, let down to the ground, marks the plan.
    let mut plan = GrayImage::new(w, h);
    for (x, y, _) in img.enumerate_pixels().filter(|p| p.2.0[3] > 128) {
        let z = high.get_pixel(x, y).0[0] as f32 / 255.0 * TALLEST;
        let (u, v) = (gx + (x as f32 - ax) / 2.0, gy + (y as f32 - ay + z * UP) / 2.0);
        if u >= 0.0 && v >= 0.0 && u < w as f32 && v < h as f32 { plan.put_pixel(u as u32, v as u32, Luma([255])) }
    }
    // Close around the walls, and thinner between them, where people walk.
    let (near, wide) = (spread(&plan, 9, 5), spread(&plan, 26, 13));
    let img = RgbaImage::from_fn(w, h, |x, y| {
        let at = |a: u32, b: u32| {
            let (u, v) = ((x * 2 + a) as f32 - gx * 2.0 + sx, (y * 2 + b) as f32 - gy * 2.0 + sy);
            if u < 0.0 || v < 0.0 { 1.0 } else { shade.get_pixel_checked(u as u32, v as u32).map_or(1.0, |p| (p.0[0] as f32 / 255.0 / OPEN).min(1.0)) }
        };
        let light = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.0;
        let worn = (near[(y * w + x) as usize] * 1.9).max(wide[(y * w + x) as usize] * 1.5).min(1.0);
        image::Rgba([(light * 255.0) as u8, (worn * 255.0) as u8, 0, 255])
    });
    Frame { name: name.into(), img, ax: gx, ay: gy }
}

/// Blurs a mask over `rx` by `ry` pixels, three times over, which is close to a Gaussian.
fn spread(m: &GrayImage, rx: i32, ry: i32) -> Vec<f32> {
    let (w, h) = (m.width() as i32, m.height() as i32);
    let mut v: Vec<f32> = m.pixels().map(|p| p.0[0] as f32 / 255.0).collect();
    for _ in 0..3 {
        for (r, dx, dy) in [(rx / 2, 1, 0), (ry / 2, 0, 1)] {
            let old = v.clone();
            for y in 0..h { for x in 0..w {
                let sum: f32 = (-r..=r).map(|i| (x + i * dx, y + i * dy)).filter(|(x, y)| (0..w).contains(x) && (0..h).contains(y)).map(|(x, y)| old[(y * w + x) as usize]).sum();
                v[(y * w + x) as usize] = sum / (2 * r + 1) as f32;
            } }
        }
    }
    v
}

#[test]
fn a_tall_post_wears_the_ground_at_its_foot_only() {
    // One post, 40 pixels high, standing on the middle of a tile.
    let img = RgbaImage::from_fn(8, 41, |_, _| image::Rgba([255; 4]));
    let high = GrayImage::from_fn(8, 41, |_, y| Luma([((40 - y) as f32 / UP / TALLEST * 255.0).round() as u8]));
    let f = ground("post", &img, &high, (4.0, 40.0), &GrayImage::from_pixel(200, 100, Luma([255])), (100.0, 50.0), 1.0);
    let worn = |x: f32, y: f32| f.img.get_pixel((f.ax + x) as u32, (f.ay + y) as u32).0[1];
    assert!(worn(0.0, 0.0) > 25 && worn(0.0, -18.0) < worn(0.0, 0.0) / 2 && f.img.get_pixel(0, 0).0[0] == 255);
}
