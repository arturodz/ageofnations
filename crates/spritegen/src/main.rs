//! Sprite pipeline: `gen [names]` asks Codex for raw sheets, `pack` turns them into the game atlas.
//! Units are modelled and animated in Blender (`art/blender`); `paint` has Codex paint the skins those models wear.
mod manifest;
#[path = "../../client/src/pile.rs"]
mod pile;
mod town;

use image::{imageops, Rgba, RgbaImage};
use manifest::{Art, Cut};
use std::{fmt::Write as _, fs, path::Path, process::Command, sync::Mutex};

const RAW: &str = "art/raw";
/// Where `art/kit/smooth_units.py` puts the sheets of units with all pictures between the painted ones.
const SMOOTH: &str = "target/smooth";
const ATLAS_W: u32 = 4096;
/// Rows a texture may have. Graphics cards of ten years ago take twice as many.
const TALLEST: u32 = 8192;
const PARALLEL: usize = 5;

struct Frame {
    name: String,
    img: RgbaImage,
    /// Ground contact point inside the frame.
    ax: f32,
    ay: f32,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("gen") => generate(&args[1..]),
        Some("paint") => paint(&args[1..]),
        Some("pack") => pack(),
        _ => {
            eprintln!("usage: spritegen gen [names...]   generate missing raw art (named ones are redone)\n       spritegen paint [cards...]  paint the turnaround cards of units that have no painting\n       spritegen pack             build assets/ from art/raw/ and art/town/");
            std::process::exit(2);
        }
    }
}

fn generate(only: &[String]) {
    fs::create_dir_all(RAW).unwrap();
    let todo: Vec<Art> = manifest::all()
        .into_iter()
        .filter(|a| !matches!(a.cut, Cut::Renders { .. }))
        .filter(|a| if only.is_empty() { !Path::new(&format!("{RAW}/{}.png", a.name)).exists() } else { only.contains(&a.name) })
        .collect();
    println!("{} sheets to generate", todo.len());
    let queue = Mutex::new(todo);
    std::thread::scope(|s| {
        for _ in 0..PARALLEL {
            s.spawn(|| loop {
                let Some(art) = queue.lock().unwrap().pop() else { break };
                let path = format!("{RAW}/{}.png", art.name);
                let cutout = !matches!(art.cut, Cut::Texture);
                for attempt in 1..=3 {
                let before = fs::metadata(&path).and_then(|m| m.modified()).ok();
                let task = format!("Use the built-in image_gen tool exactly once, then copy the generated file to ./{}.png (overwriting is fine). Do not write code, do not post-process, do nothing else. Image prompt: {}", art.name, art.prompt);
                let out = Command::new("codex")
                    .args(["exec", "--ephemeral", "--skip-git-repo-check", "-s", "workspace-write", "-C", RAW])
                    // Icons look alike because all are painted after the same sheet.
                    .args(if art.name.starts_with("techs") { &["-i", "icons2.png"][..] } else { &[] })
                    .args(["--", &task])
                    .stdin(std::process::Stdio::null())
                    .output()
                    .expect("codex CLI not found; install it and run `codex login`");
                let after = fs::metadata(&path).and_then(|m| m.modified()).ok();
                if after.is_some() && after != before {
                    if cutout && opaque(&path) {
                        println!("opaque {} (attempt {attempt})", art.name);
                        continue;
                    }
                    println!("ok     {}", art.name);
                    break;
                } else {
                    println!("FAILED {}: {}", art.name, String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or(""));
                }
                }
            });
        }
    });
}

/// Turns the plain turnarounds `NAME.card.png` rendered by `art/blender/units.py` into painted ones, `NAME.png`.
fn paint(only: &[String]) {
    let dir = format!("{RAW}/units/paint");
    let mut todo: Vec<String> = fs::read_dir(&dir).expect("render the cards first").filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".card.png").map(String::from))
        .filter(|n| if only.is_empty() { !Path::new(&format!("{dir}/{n}.png")).exists() } else { only.contains(n) })
        .collect();
    todo.sort();
    println!("{} cards to paint", todo.len());
    let queue = Mutex::new(todo);
    std::thread::scope(|s| {
        for _ in 0..PARALLEL {
            s.spawn(|| loop {
                let Some(card) = queue.lock().unwrap().pop() else { break };
                let who: Vec<&str> = card.split('+').map(manifest::skin).collect();
                let task = format!("Edit the attached image ({card}.card.png) with the built-in image_gen tool exactly once, using the attached image as the edit target, then copy the generated file to ./{card}.png. Do not write code, do not post-process. Edit prompt: {}", manifest::skin_prompt(&who, card.split('+').all(manifest::beast)));
                let done = Command::new("codex")
                    .args(["exec", "--ephemeral", "--skip-git-repo-check", "-s", "workspace-write", "-C", &dir, "-i", &format!("{dir}/{card}.card.png"), "--", &task])
                    .stdin(std::process::Stdio::null())
                    .output()
                    .expect("codex CLI not found; install it and run `codex login`");
                let ok = Path::new(&format!("{dir}/{card}.png")).exists();
                println!("{} {card}{}", if ok { "ok    " } else { "FAILED" }, if ok { String::new() } else { format!(": {}", String::from_utf8_lossy(&done.stderr).lines().last().unwrap_or("")) });
            });
        }
    });
}

/// The model sometimes paints a background instead of leaving it transparent.
fn opaque(path: &str) -> bool {
    let Ok(img) = image::open(path) else { return true };
    let img = img.to_rgba8();
    let solid = img.pixels().filter(|p| p.0[3] > 120).count();
    solid * 10 > img.pixels().len() * 8
}

/// Drops the faint halo image models leave around cut-outs and hardens the edge.
/// Fine plants come with a stronger glow, so `fine` keeps only what is nearly solid.
fn clean(img: &mut RgbaImage, fine: bool) {
    let (from, span) = if fine { (205, 45) } else { (90, 130) };
    for p in img.pixels_mut() {
        p.0[3] = ((p.0[3] as i32 - from) * 255 / span).clamp(0, 255) as u8;
        if p.0[3] == 0 {
            p.0 = [0; 4];
        }
    }
}

/// Splits a sheet by connected shapes, so limbs that stray over a cell border stay with their owner.
fn split(img: &RgbaImage, cols: usize, rows: usize) -> Vec<RgbaImage> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut label = vec![u32::MAX; w * h];
    let mut shapes: Vec<(Vec<usize>, usize)> = vec![];
    for start in 0..w * h {
        if label[start] != u32::MAX || img.as_raw()[start * 4 + 3] == 0 {
            continue;
        }
        let id = shapes.len() as u32;
        let (mut stack, mut px) = (vec![start], vec![]);
        label[start] = id;
        let (mut sx, mut sy) = (0, 0);
        while let Some(i) = stack.pop() {
            px.push(i);
            let (x, y) = (i % w, i / w);
            sx += x;
            sy += y;
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = ny * w + nx;
                    if label[j] == u32::MAX && img.as_raw()[j * 4 + 3] > 0 {
                        label[j] = id;
                        stack.push(j);
                    }
                }
            }
        }
        let n = px.len();
        let cell = (sy / n * rows / h) * cols + sx / n * cols / w;
        if n > 12 {
            shapes.push((px, cell));
        } else {
            shapes.push((vec![], cell));
        }
    }
    (0..cols * rows)
        .map(|c| {
            let mine: Vec<usize> = shapes.iter().filter(|s| s.1 == c).flat_map(|s| s.0.iter().copied()).collect();
            if mine.is_empty() {
                return RgbaImage::new(1, 1);
            }
            let x0 = mine.iter().map(|i| i % w).min().unwrap();
            let x1 = mine.iter().map(|i| i % w).max().unwrap();
            let y0 = mine.iter().map(|i| i / w).min().unwrap();
            let y1 = mine.iter().map(|i| i / w).max().unwrap();
            let mut out = RgbaImage::new((x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32);
            for i in mine {
                out.put_pixel((i % w - x0) as u32, (i / w - y0) as u32, *img.get_pixel((i % w) as u32, (i / w) as u32));
            }
            out
        })
        .collect()
}

/// Resizes with premultiplied alpha so transparent black does not bleed into edges.
fn resize(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let mut pre = img.clone();
    for p in pre.pixels_mut() {
        for c in 0..3 {
            p.0[c] = (p.0[c] as u32 * p.0[3] as u32 / 255) as u8;
        }
    }
    let mut out = imageops::resize(&pre, w.max(1), h.max(1), imageops::FilterType::Lanczos3);
    for p in out.pixels_mut() {
        let a = p.0[3] as u32;
        for c in 0..3 {
            p.0[c] = if a == 0 { 0 } else { (p.0[c] as u32 * 255 / a).min(255) as u8 };
        }
    }
    out
}

fn seamless(img: &RgbaImage) -> RgbaImage {
    let n = 1024u32;
    let band = 192u32;
    let src = imageops::resize(img, n + band, n + band, imageops::FilterType::Lanczos3);
    let mix = |a: Rgba<u8>, b: Rgba<u8>, t: f32| Rgba([0, 1, 2, 3].map(|i| (a.0[i] as f32 * (1.0 - t) + b.0[i] as f32 * t) as u8));
    let at = |x: u32, y: u32| {
        let p = *src.get_pixel(x, y);
        if x < band { mix(*src.get_pixel(x + n, y), p, x as f32 / band as f32) } else { p }
    };
    RgbaImage::from_fn(n, n, |x, y| {
        let mut p = if y < band { mix(at(x, y + n), at(x, y), y as f32 / band as f32) } else { at(x, y) };
        p.0[3] = 255;
        p
    })
}

fn pack() {
    let mut frames: Vec<Frame> = vec![];
    let mut missing = 0;
    for art in manifest::all() {
        match &art.cut {
            Cut::Renders { names, at } => {
                for name in names {
                    let path = format!("{RAW}/{}/{name}.png", art.name);
                    let Ok(img) = image::open(&path) else {
                        println!("missing {path}");
                        missing += 1;
                        continue;
                    };
                    let img = img.to_rgba8();
                    let (x0, y0, w, h) = solid(&img).unwrap();
                    let cut = imageops::crop_imm(&img, x0, y0, w, h).to_image();
                    // The ground point may lie outside what is left, as it does for a wall's half pieces.
                    frames.push(Frame { name: name.clone(), img: cut, ax: at.0 as f32 - x0 as f32, ay: at.1 as f32 - y0 as f32 });
                }
                continue;
            }
            _ => {}
        }
        let path = format!("{RAW}/{}.png", art.name);
        let Ok(img) = image::open(&path) else {
            println!("missing {path}");
            missing += 1;
            continue;
        };
        let mut img = img.to_rgba8();
        match art.cut {
            Cut::Texture => seamless(&img).save(format!("assets/{}.png", art.name)).unwrap(),
            Cut::Renders { .. } => unreachable!(),
            Cut::Items { cols, rows, names } => {
                clean(&mut img, matches!(art.name.as_str(), "flora" | "crops" | "weeds"));
                for (cell, (name, width)) in split(&img, cols, rows).iter().zip(names) {
                    if cell.width() < 4 {
                        println!("empty item {name}");
                    }
                    if name.is_empty() {
                        continue;
                    }
                    let h = (cell.height() as f32 * width as f32 / cell.width() as f32) as u32;
                    let f = resize(cell, width, h);
                    frames.push(Frame { name, ax: width as f32 / 2.0, ay: f.height() as f32, img: f });
                }
            }
        }
    }
    let (mut fleet, special) = ships();
    frames.append(&mut fleet);
    // One white pixel block lets shapes share the sprite batch.
    frames.push(Frame { name: "white".into(), img: RgbaImage::from_pixel(8, 8, Rgba([255; 4])), ax: 4.0, ay: 4.0 });
    println!("{missing} sheets missing");
    let frames = town::pack(frames);
    pack_units();
    pack_special(special, frames);
}

/// The ships of `art/kit/make_ships.py` as SHIP/DIRECTION. What reaches over the water in front of the hull, oars above
/// all, comes a second time as SHIP/DIRECTION/oars: the game wets a hull by screen height and would drown it.
/// First everybody's ships, then those of one people each.
fn ships() -> (Vec<Frame>, Vec<Frame>) {
    let mut out = vec![];
    for line in fs::read_to_string("art/ships/ships.txt").unwrap().lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        let [name, dir, px, ax, ay] = p[..] else { panic!("ships.txt: {line}") };
        let k = town::PX / px.parse::<f32>().unwrap();
        let [ax, ay] = [ax, ay].map(|v| (v.parse::<f32>().unwrap() * k).round());
        let open = |end: &str| image::open(format!("art/ships/{name}_{dir}{end}.png")).unwrap();
        let mut img = open("").to_rgba8();
        clear_ropes(&mut img);
        let img = resize(&img, (img.width() as f32 * k).round() as u32, (img.height() as f32 * k).round() as u32);
        let high = imageops::resize(&open(".height").to_luma8(), img.width(), img.height(), imageops::FilterType::Nearest);
        let dry: Vec<bool> = high.pixels().zip(img.pixels()).map(|(h, p)| h.0[0] > 0 && p.0[3] > 0).collect();
        let part = overboard(&dry, img.width() as usize);
        let mut oars = img.clone();
        for (p, keep) in oars.pixels_mut().zip(&part) { if !keep { p.0 = [0; 4] } }
        out.push(Frame { name: format!("{name}/{dir}"), img, ax, ay });
        if let Some((x, y, w, h)) = solid(&oars) {
            out.push(Frame { name: format!("{name}/{dir}/oars"), img: imageops::crop_imm(&oars, x, y, w, h).to_image(), ax: ax - x as f32, ay: ay - y as f32 });
        }
    }
    out.into_iter().partition(|f| ["fishing/", "galley/", "fire/", "demolition/", "transport/", "cannon_galleon/"].iter().any(|s| f.name.starts_with(s)))
}

/// Ropes and seams in front of team cloth take on its magenta, too weakly for the game to dye it. Beside a blue sail they
/// would be pink, so they become brown.
fn clear_ropes(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    let tinge = |p: &Rgba<u8>| p.0[0].min(p.0[2]) as i32 - p.0[1] as i32;
    // The shader fully dyes what is above this share.
    let cloth: Vec<bool> = img.pixels().map(|p| p.0[3] > 0 && tinge(p) > 20 && tinge(p) * 100 >= 55 * (p.0[0].max(p.0[2]) as i32 - p.0[1] as i32)).collect();
    for (x, y, p) in img.enumerate_pixels_mut() {
        let near = || (y.saturating_sub(2)..(y + 3).min(h)).any(|v| (x.saturating_sub(2)..(x + 3).min(w)).any(|u| cloth[(v * w + u) as usize]));
        if cloth[(y * w + x) as usize] || !near() { continue }
        let g = p.0[1] as i32 + tinge(p).max(0);
        p.0 = [(p.0[0] as i32).min(g * 5 / 4) as u8, g as u8, (p.0[2] as i32).min(g * 3 / 4) as u8, p.0[3]];
    }
}

/// Of a picture of what is above the water, the thin parts with none of the hull below them.
fn overboard(dry: &[bool], w: usize) -> Vec<bool> {
    // Wider than an oar and narrower than the side of a hull.
    const THICK: usize = 9;
    let h = dry.len() / w;
    let mut hull = vec![false; dry.len()];
    for y in 0..=h.saturating_sub(THICK) {
        for x in 0..=w.saturating_sub(THICK) {
            let block = || (0..THICK * THICK).map(|i| (y + i / THICK) * w + x + i % THICK);
            if block().all(|i| dry.get(i) == Some(&true)) { for i in block() { hull[i] = true } }
        }
    }
    (0..dry.len()).map(|i| dry[i] && !(i..dry.len()).step_by(w).any(|j| hull[j])).collect()
}

/// The smallest box around everything that is not transparent: left, top, width and height.
fn solid(img: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let px = || img.enumerate_pixels().filter(|p| p.2.0[3] > 0);
    let (x0, y0) = (px().map(|p| p.0).min()?, px().map(|p| p.1).min()?);
    Some((x0, y0, px().map(|p| p.0).max()? - x0 + 1, px().map(|p| p.1).max()? - y0 + 1))
}

#[test]
fn oars_are_told_from_the_hull() {
    // A hull 20 wide and 12 high, a mast on it, and an oar over its side.
    let (w, h) = (40, 60);
    let at = |x: usize, y: usize| (10..30).contains(&x) && (20..32).contains(&y) || (18..21).contains(&x) && y < 20 || (14..17).contains(&x) && (32..50).contains(&y);
    let part = overboard(&(0..w * h).map(|i| at(i % w, i / w)).collect::<Vec<_>>(), w);
    for i in 0..w * h { assert_eq!(part[i], at(i % w, i / w) && i / w >= 32, "{} {}", i % w, i / w) }
}

/// The sheet of `frames`, their places on it, and its index.
fn sheet(frames: &[Frame], width: u32, gap: u32) -> (RgbaImage, Vec<(u32, u32)>, String) {
    let sizes: Vec<(u32, u32)> = frames.iter().map(|f| (f.img.width(), f.img.height())).collect();
    let (spots, rows) = pile::arrange(&sizes, width, gap);
    assert!(rows <= TALLEST, "{} and others would take {rows} rows", frames[0].name);
    let mut img = RgbaImage::new(width, rows.next_multiple_of(4));
    let mut index = String::new();
    for (f, &(x, y)) in frames.iter().zip(&spots) {
        imageops::replace(&mut img, &f.img, x as i64, y as i64);
        writeln!(index, "{} {x} {y} {} {} {} {}", f.name, f.img.width(), f.img.height(), f.ax, f.ay).unwrap();
    }
    (img, spots, index)
}

/// Every sheet `art/kit/smooth_units.py` made in a folder, 32 cells to a row, clip by clip and direction by direction:
/// its name, its description, and its frames trimmed.
fn renders(dir: &str) -> Vec<(String, String, Vec<Frame>)> {
    let mut names: Vec<String> = fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir}: {e}, run art/kit/smooth_units.py first")).filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".txt").map(String::from)).collect();
    names.sort();
    names.into_iter().map(|name| {
        let img = image::open(format!("{dir}/{name}.png")).unwrap().to_rgba8();
        let info = fs::read_to_string(format!("{dir}/{name}.txt")).unwrap();
        let of = |what: &'static str| info.lines().filter_map(move |l| l.strip_prefix(what)).map(|l| l.split_whitespace().filter_map(|v| v.parse::<u32>().ok()).collect::<Vec<_>>());
        let [w, h, foot] = of("cell ").next().unwrap_or_default()[..] else { panic!("{name}.txt: cell needs three numbers") };
        let (mut frames, mut cramped) = (vec![], std::collections::BTreeSet::new());
        for i in 0..of("clip ").map(|c| c[0] * c[1]).sum::<u32>() {
            let (left, top) = (i % 32 * w, i / 32 * h);
            let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                if img.get_pixel(left + x, top + y).0[3] > 36 { (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y)) }
            }
            assert!(x0 <= x1, "{name}: picture {i} is empty");
            if x0 == 0 || y0 == 0 || x1 == w - 1 || y1 == h - 1 { cramped.insert(i); }
            frames.push(Frame { name: String::new(), img: imageops::crop_imm(&img, left + x0, top + y0, x1 - x0 + 1, y1 - y0 + 1).to_image(), ax: w as f32 / 2.0 - x0 as f32, ay: (h - foot) as f32 - y0 as f32 });
        }
        println!("  {name}: {} pictures, {:.2} million pixels{}", frames.len(), area(&frames), if cramped.is_empty() { String::new() } else { format!(", {} too large for their cells", cramped.len()) });
        (name, info, frames)
    }).collect()
}
fn area(frames: &[Frame]) -> f32 { frames.iter().map(|f| f.img.width() * f.img.height()).sum::<u32>() as f32 / 1e6 }

/// The index of units whose frames lie where the lines of `spots` say.
fn unit_index(units: &[(String, String, usize)], spots: &str) -> String {
    let mut lines = spots.lines();
    units.iter().map(|(name, info, n)| format!("unit {name}\n{}\n{}", info.trim(), lines.by_ref().take(*n).map(|l| format!("{}\n", l.trim())).collect::<String>())).collect()
}

/// Lays pictures on a page whose every block of 4 x 4 pixels belongs to one of them, and writes it with copies of half and quarter size below
/// as graphics cards take it (BC3, colours times alpha). The blocks travel as the pixels of a PNG, sorted so that they squeeze well.
fn press(frames: &[Frame], width: u32, path: &str) -> String {
    use texpresso::{Algorithm, Format, Params};
    let sizes: Vec<(u32, u32)> = frames.iter().map(|f| (f.img.width().div_ceil(4), f.img.height().div_ceil(4))).collect();
    let (spots, rows) = pile::arrange(&sizes, width / 4, 1);
    let rows = (rows * 4).next_multiple_of(16);
    assert!(rows <= TALLEST * 2, "{path} would take {rows} rows");
    let (mut img, mut index) = (RgbaImage::new(width, rows), format!("page {width} {rows}\n"));
    for (f, &(x, y)) in frames.iter().zip(&spots) {
        imageops::replace(&mut img, &f.img, x as i64 * 4, y as i64 * 4);
        writeln!(index, "{} {} {} {} {} {} {}", f.name, x * 4, y * 4, f.img.width(), f.img.height(), f.ax, f.ay).unwrap();
    }
    for p in img.pixels_mut() { for c in 0..3 { p.0[c] = (p.0[c] as u32 * p.0[3] as u32 / 255) as u8 } }
    let halve = |img: &RgbaImage| RgbaImage::from_fn(img.width() / 2, img.height() / 2, |x, y| Rgba(std::array::from_fn(|c| ([(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(u, v)| img.get_pixel(x * 2 + u, y * 2 + v).0[c] as u32).sum::<u32>() / 4) as u8)));
    let half = halve(&img);
    let mut blocks = vec![];
    for i in [&img, &half, &halve(&half)] {
        let (w, h) = (i.width() as usize, i.height() as usize);
        let mut out = vec![0; Format::Bc3.compressed_size(w, h)];
        // Strips of four rows are independent of each other.
        std::thread::scope(|s| {
            let n = (h / 4).div_ceil(12).max(1);
            for (from, to) in i.as_raw().chunks(w * 16 * n).zip(out.chunks_mut(w * 4 * n)) { s.spawn(move || Format::Bc3.compress(from, w, from.len() / w / 4, Params { algorithm: Algorithm::ClusterFit, ..Default::default() }, to)); }
        });
        blocks.extend(out);
    }
    // Each eighth byte pair of a block by itself: ends with ends, patterns with patterns.
    let n = blocks.len() / 16;
    let sorted: Vec<u8> = [(0, 2), (2, 6), (8, 4), (12, 4)].iter().flat_map(|&(at, k)| (0..n).flat_map(move |b| (0..k).map(move |i| b * 16 + at + i))).map(|i| blocks[i]).collect();
    let side = 4096;
    let mut file = RgbaImage::new(side, (sorted.len() as u32).div_ceil(side * 4));
    file.as_mut()[..sorted.len()].copy_from_slice(&sorted);
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    file.write_with_encoder(PngEncoder::new_with_quality(std::io::BufWriter::new(fs::File::create(path).unwrap()), CompressionType::Best, FilterType::NoFilter)).unwrap();
    index
}

/// The units everybody has, on as few pages of their own as hold them.
fn pack_units() {
    for i in 0..9 { for e in ["png", "txt"] { let _ = fs::remove_file(format!("assets/units{i}.{e}")); } }
    let mut pages: Vec<Vec<(String, String, Vec<Frame>)>> = vec![vec![]];
    let mut full = 0.0;
    for u in renders(&format!("{SMOOTH}/units")) {
        // Blocks and gaps take a tenth more than the pictures alone.
        let a = u.2.iter().map(|f| (f.img.width().div_ceil(4) + 1) * (f.img.height().div_ceil(4) + 1) * 16).sum::<u32>() as f32 * 1.06;
        if full + a > (ATLAS_W * TALLEST * 2) as f32 { pages.push(vec![]); full = 0.0 }
        full += a;
        pages.last_mut().unwrap().push(u);
    }
    for (i, page) in pages.into_iter().enumerate() {
        let (mut heads, mut frames) = (vec![], vec![]);
        for (name, info, mut f) in page { heads.push((name, info, f.len())); frames.append(&mut f) }
        let index = press(&frames, ATLAS_W, &format!("assets/units{i}.png"));
        let (page, spots) = index.split_once('\n').unwrap();
        println!("page {i}: {} pictures, {page}", frames.len());
        fs::write(format!("assets/units{i}.txt"), format!("{page}\n{}", unit_index(&heads, spots))).unwrap();
    }
}

/// What a single people has, and what units look like after an upgrade, in a file each under assets/units, and a picture of each in the common atlas, which is `atlas`.
fn pack_special(ships: Vec<Frame>, mut atlas: Vec<Frame>) {
    let _ = fs::remove_dir_all("assets/units");
    fs::create_dir_all("assets/units").unwrap();
    // As `portrait` in the game shows them.
    let mut face = |name: &str, f: &Frame| atlas.push(Frame { name: format!("face/{name}"), img: f.img.clone(), ax: f.ax, ay: f.ay });
    for (name, info, frames) in ["special", "upgrade"].iter().flat_map(|d| renders(&format!("{SMOOTH}/{d}"))) {
        // Standing, a step to the left of facing the viewer: the third of sixteen directions.
        let rest = info.lines().find_map(|l| l.strip_prefix("clip idle ")).unwrap().split(' ').next().unwrap().parse::<usize>().unwrap();
        face(&name, &frames[2 * rest]);
        let index = press(&frames, ATLAS_W / 2, &format!("assets/units/{name}.png"));
        let (page, spots) = index.split_once('\n').unwrap();
        fs::write(format!("assets/units/{name}.txt"), format!("{page}\n{}", unit_index(&[(name, info, frames.len())], spots))).unwrap();
    }
    let mut fleets: std::collections::BTreeMap<String, Vec<Frame>> = Default::default();
    for f in ships { fleets.entry(f.name.split('/').next().unwrap().into()).or_default().push(f) }
    for (name, frames) in fleets {
        face(&name, frames.iter().find(|f| f.name.ends_with("/1")).unwrap());
        let index = press(&frames, ATLAS_W / 4, &format!("assets/units/{name}.png"));
        fs::write(format!("assets/units/{name}.txt"), index).unwrap();
    }
    let (img, _, index) = sheet(&atlas, ATLAS_W, 2);
    println!("packed {} frames into the common atlas, {} rows", atlas.len(), img.height());
    img.save("assets/atlas.png").unwrap();
    fs::write("assets/atlas.txt", index).unwrap();
}
