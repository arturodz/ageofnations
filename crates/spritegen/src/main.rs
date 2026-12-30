//! Sprite pipeline: `gen [names]` asks Codex for raw sheets, `pack` turns them into the game atlas.
//! Units are modelled and animated in Blender (`art/blender`); `paint` has Codex paint the skins those models wear.
mod manifest;
mod town;

use image::{imageops, Rgba, RgbaImage};
use manifest::{Art, Cut};
use std::{fmt::Write as _, fs, path::Path, process::Command, sync::Mutex};

const RAW: &str = "art/raw";
const ATLAS_W: u32 = 4096;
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
                    .args(["exec", "--ephemeral", "--skip-git-repo-check", "-s", "workspace-write", "-C", RAW, &task])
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
                let task = format!("Edit the attached image ({card}.card.png) with the built-in image_gen tool exactly once, using the attached image as the edit target, then copy the generated file to ./{card}.png. Do not write code, do not post-process. Edit prompt: {}", manifest::skin_prompt(&who));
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
    frames.extend(ships());
    // One white pixel block lets shapes share the sprite batch.
    frames.push(Frame { name: "white".into(), img: RgbaImage::from_pixel(8, 8, Rgba([255; 4])), ax: 4.0, ay: 4.0 });
    println!("{missing} sheets missing");
    let (spots, rows) = arrange(&frames, ATLAS_W, "atlas");
    write(&frames, &spots, ATLAS_W, rows, "atlas");
    town::pack();
    pack_units();
}

/// The ships of `art/kit/make_ships.py` as SHIP/DIRECTION. What reaches over the water in front of the hull, oars above
/// all, comes a second time as SHIP/DIRECTION/oars: the game wets a hull by screen height and would drown it.
fn ships() -> Vec<Frame> {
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
    out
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

/// Places pictures on a sheet `width` pixels wide and says how many rows it takes.
fn arrange(frames: &[Frame], width: u32, name: &str) -> (Vec<(u32, u32)>, u32) {
    // The lowest gap in the pile takes the widest frame that fits it, the tallest of those, until all are placed.
    // Graphics cards of the time stop at 4096 rows.
    let mut pile = vec![1u32; width as usize];
    let mut spots = vec![(0u32, 0u32); frames.len()];
    let mut left: Vec<usize> = (0..frames.len()).collect();
    left.sort_by_key(|&i| std::cmp::Reverse((frames[i].img.width(), frames[i].img.height())));
    while !left.is_empty() {
        let y = *pile[1..].iter().min().unwrap();
        let x = pile[1..].iter().position(|h| *h == y).unwrap() + 1;
        let gap = pile[x..].iter().take_while(|h| **h == y).count();
        let Some(n) = left.iter().position(|&i| frames[i].img.width() as usize + 2 <= gap) else {
            let beside = [pile[x - 1], *pile.get(x + gap).unwrap_or(&u32::MAX)];
            pile[x..x + gap].fill(*beside.iter().filter(|h| **h > y).min().unwrap());
            continue;
        };
        let i = left.remove(n);
        spots[i] = (x as u32, y);
        pile[x..x + frames[i].img.width() as usize + 2].fill(y + frames[i].img.height() + 2);
    }
    let height = *pile.iter().max().unwrap();
    assert!(height <= 4096, "{name} would be {height} rows tall");
    (spots, height)
}

fn write(frames: &[Frame], spots: &[(u32, u32)], width: u32, height: u32, name: &str) {
    let mut atlas = RgbaImage::new(width, height);
    let mut index = String::new();
    for (f, &(x, y)) in frames.iter().zip(spots) {
        imageops::replace(&mut atlas, &f.img, x as i64, y as i64);
        writeln!(index, "{} {x} {y} {} {} {} {}", f.name, f.img.width(), f.img.height(), f.ax, f.ay).unwrap();
    }
    atlas.save(format!("assets/{name}.png")).unwrap();
    fs::write(format!("assets/{name}.txt"), index).unwrap();
    println!("packed {} frames into {name}, {width}x{height}", frames.len());
}

/// Most of the units' own textures: graphics memory is what limits their number of frames.
const UNIT_PAGES: u32 = 2;

/// Packs the sheets rendered by `art/blender/units.py`: 8 rows of directions by all frames of all clips, in fixed cells.
/// Renders carry a little noise that nobody sees and PNG cannot squeeze: rounding it off makes the download much smaller.
fn save_small(img: &RgbaImage, path: &str) {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let mut img = img.clone();
    for p in img.pixels_mut() { if p.0[3] == 0 { p.0 = [0; 4] } else { for v in &mut p.0 { *v = (*v / 4 * 4).saturating_add(if *v > 251 { 3 } else { 2 }) } } }
    img.write_with_encoder(PngEncoder::new_with_quality(std::io::BufWriter::new(fs::File::create(path).unwrap()), CompressionType::Best, FilterType::Adaptive)).unwrap();
}

/// The rendered units, trimmed and laid on textures of their own.
fn pack_units() {
    struct Cut { x: u32, y: u32, w: u32, h: u32, sheet: usize }
    let mut names: Vec<String> = fs::read_dir(format!("{RAW}/units")).unwrap().filter_map(|f| f.ok()?.file_name().to_str()?.strip_suffix(".txt").map(String::from)).collect();
    names.sort();
    let (mut sheets, mut cuts, mut heads) = (vec![], vec![], vec![]);
    let mut cramped = std::collections::BTreeSet::new();
    for (s, name) in names.iter().enumerate() {
        let img = image::open(format!("{RAW}/units/{name}.png")).unwrap().to_rgba8();
        let info = fs::read_to_string(format!("{RAW}/units/{name}.txt")).unwrap();
        let field = |key: &str| -> Vec<&str> { info.lines().filter_map(|l| l.strip_prefix(key)).flat_map(str::split_whitespace).collect() };
        let cell: Vec<u32> = field("cell ").iter().map(|v| v.parse().unwrap()).collect();
        let [w, h, foot] = cell[..] else { panic!("{name}.txt: cell needs three numbers") };
        for dir in 0..8 {
            for col in 0..img.width() / w {
                let solid = |x: u32, y: u32| img.get_pixel(col * w + x, dir * h + y).0[3] > 36;
                let (xs, ys): (Vec<u32>, Vec<u32>) = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| solid(x, y)).unzip();
                let (Some(x0), Some(x1), Some(y0), Some(y1)) = (xs.iter().min(), xs.iter().max(), ys.iter().min(), ys.iter().max()) else { panic!("{name}: empty frame {col}, direction {dir}") };
                if *x0 == 0 || *y0 == 0 || *x1 == w - 1 || *y1 == h - 1 { cramped.insert((name.clone(), col)); }
                heads.push((name.clone(), info.clone(), w as f32 / 2.0 - *x0 as f32, (h - foot) as f32 - *y0 as f32));
                cuts.push(Cut { x: col * w + x0, y: dir * h + y0, w: x1 - x0 + 1, h: y1 - y0 + 1, sheet: s });
            }
        }
        sheets.push(img);
    }
    let mut order: Vec<usize> = (0..cuts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((cuts[i].h, cuts[i].w)));
    let (mut x, mut y, mut shelf, mut page, mut spots) = (1, 1, cuts[order[0]].h, 0, vec![(0, 0, 0); cuts.len()]);
    while !order.is_empty() {
        // The end of a shelf takes the tallest frame narrow enough for it.
        let next = order.iter().position(|&i| x + cuts[i].w < ATLAS_W);
        let i = order.remove(next.unwrap_or(0));
        let c = &cuts[i];
        if next.is_none() { (x, y, shelf) = (1, y + shelf + 2, c.h) }
        if y + shelf + 1 > ATLAS_W { (x, y, shelf, page) = (1, 1, c.h, page + 1) }
        spots[i] = (page, x, y);
        x += c.w + 2;
    }
    let area: u32 = cuts.iter().map(|c| c.w * c.h).sum();
    println!("{} unit frames, {:.1} million pixels, {} pages of {ATLAS_W}, the last filled to {}", cuts.len(), area as f32 / 1e6, page + 1, y + shelf);
    if !cramped.is_empty() { println!("frames too large for their cells: {cramped:?}") }
    for (s, n) in names.iter().enumerate() { println!("  {n}: {:.2}", cuts.iter().filter(|c| c.sheet == s).map(|c| c.w * c.h).sum::<u32>() as f32 / 1e6) }
    assert!(page < UNIT_PAGES, "too many unit frames: render them smaller (PX in art/blender/stage.py) or drop some");
    let mut pages: Vec<RgbaImage> = (0..=page).map(|p| RgbaImage::new(ATLAS_W, if p == page { (y + shelf + 1).next_multiple_of(4) } else { ATLAS_W })).collect();
    let mut index = String::new();
    for (i, (c, &(p, x, y))) in cuts.iter().zip(&spots).enumerate() {
        imageops::replace(&mut pages[p as usize], &*imageops::crop_imm(&sheets[c.sheet], c.x, c.y, c.w, c.h), x as i64, y as i64);
        let (name, info, ax, ay) = &heads[i];
        if i == 0 || heads[i - 1].0 != *name { writeln!(index, "unit {name}\n{}", info.trim()).unwrap() }
        writeln!(index, "{p} {x} {y} {} {} {ax} {ay}", c.w, c.h).unwrap();
    }
    for (i, p) in pages.iter().enumerate() { save_small(p, &format!("assets/units{i}.png")) }
    fs::write("assets/units.txt", index).unwrap();
}
