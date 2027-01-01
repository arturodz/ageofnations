//! The film before the menu: `assets/intro.mpg`, MPEG-1 with MP2 sound, which `pl_mpeg` decodes. Its last seconds are black for the title.
use crate::{art::{asset_dir, Art}, sound::wav, Config};
use macroquad::{audio::*, prelude::*};
use std::{ffi::c_void, path::Path, ptr::null_mut};

extern "C" {
    fn plm_create_with_memory(bytes: *const u8, length: usize, free: i32) -> *mut c_void;
    fn plm_destroy(film: *mut c_void);
    fn plm_rewind(film: *mut c_void);
    fn plm_probe(film: *mut c_void, size: usize) -> i32;
    fn plm_set_video_enabled(film: *mut c_void, on: i32);
    fn plm_set_audio_enabled(film: *mut c_void, on: i32);
    fn plm_get_width(film: *mut c_void) -> i32;
    fn plm_get_height(film: *mut c_void) -> i32;
    fn plm_get_samplerate(film: *mut c_void) -> i32;
    fn plm_get_framerate(film: *mut c_void) -> f64;
    fn film_picture(film: *mut c_void, rgba: *mut u8) -> f64;
    fn film_sound(film: *mut c_void, out: *mut f32) -> i32;
}

/// `at` is the time of the next picture. The decoder reads from `_bytes` as long as it lives.
struct Film { plm: *mut c_void, _bytes: Vec<u8>, image: Image, at: f64, step: f64 }
impl Film {
    fn open(path: &Path) -> Option<Film> {
        let bytes = std::fs::read(path).ok()?;
        // The decoder only reads the bytes, and leaves freeing them to us.
        unsafe {
            let plm = plm_create_with_memory(bytes.as_ptr(), bytes.len(), 0);
            if plm.is_null() { return None }
            let mut film = Film { plm, _bytes: bytes, image: Image::empty(), at: 0.0, step: 0.0 };
            if plm_probe(plm, 1 << 20) == 0 { return None }
            let (w, h, rate) = (plm_get_width(plm), plm_get_height(plm), plm_get_framerate(plm));
            if !(16..=4096).contains(&w) || !(16..=4096).contains(&h) || rate < 1.0 { return None }
            (film.image, film.step) = (Image::gen_image_color(w as u16, h as u16, BLACK), 1.0 / rate);
            Some(film)
        }
    }
    /// All of the sound as a file, after which the film is back at its start, without sound.
    fn sound(&mut self) -> Vec<u8> {
        let (mut all, mut part) = (vec![], [0.0f32; 2 * 1152]);
        unsafe {
            plm_set_video_enabled(self.plm, 0);
            while film_sound(self.plm, part.as_mut_ptr()) != 0 { all.extend_from_slice(&part) }
            plm_rewind(self.plm);
            plm_set_video_enabled(self.plm, 1);
            plm_set_audio_enabled(self.plm, 0);
            wav(&all, plm_get_samplerate(self.plm) as u32, 2)
        }
    }
    /// Goes on to the picture for `t` seconds, and says whether there is a new one; none when the film is over.
    fn seek(&mut self, t: f64) -> Option<bool> {
        let mut new = false;
        while self.at <= t {
            // Only the last of several pictures that are due is worth turning into colours.
            let to = if self.at + self.step > t { self.image.bytes.as_mut_ptr() } else { null_mut() };
            if unsafe { film_picture(self.plm, to) } < 0.0 { return None }
            new |= !to.is_null();
            self.at += self.step;
        }
        Some(new)
    }
}
impl Drop for Film { fn drop(&mut self) { unsafe { plm_destroy(self.plm) } } }

/// Seconds at which the picture turns black and the title appears, and at which the title is gone.
const TITLE: f32 = 29.1;
const END: f32 = 33.0;

fn draw(art: &mut Art, picture: &Texture2D, t: f32) {
    clear_background(BLACK);
    let (w, h) = (screen_width(), screen_height());
    let k = (w / picture.width()).min(h / picture.height());
    let size = vec2(picture.width(), picture.height()) * k;
    if t < TITLE + 0.2 { draw_texture_ex(picture, (w - size.x) / 2.0, (h - size.y) / 2.0, WHITE, DrawTextureParams { dest_size: Some(size), ..Default::default() }) }
    let fade = |from: f32, to: f32| ((t - from) / 0.9).min((to - t) / 0.7).clamp(0.0, 1.0);
    let mut line = |s: &str, x: f32, y: f32, size: f32, a: f32, title: bool| if a > 0.0 { let w = art.width(s, size, title); art.text(s, w_at(x, w), y, size, Color { a, ..crate::ui::GOLD_C }, title); };
    line("Age of Nations", w / 2.0, h * 0.53, h * 0.12, fade(TITLE + 0.2, END), true);
    line("Any key skips", w - h * 0.09, h * 0.97, h * 0.022, fade(0.6, 4.5) * 0.7, false);
    art.layer();
}
fn w_at(middle: f32, width: f32) -> f32 { middle - width / 2.0 }

/// Shows the film until its end or until a key, a click or the closing of the window. Without the file nothing happens.
pub async fn play(art: &mut Art, cfg: &Config) {
    let Some(mut film) = Film::open(&asset_dir().join("intro.mpg")) else { return };
    let volume = cfg.master * cfg.music;
    let sound = if volume > 0.0 { load_sound_from_bytes(&film.sound()).await.ok() } else { None };
    let picture = Texture2D::from_image(&film.image);
    picture.set_filter(FilterMode::Linear);
    show_mouse(false);
    // What was pressed while the game loaded does not count.
    next_frame().await;
    if let Some(s) = &sound { play_sound(s, PlaySoundParams { looped: false, volume }) }
    let start = get_time();
    loop {
        let t = get_time() - start;
        if film.seek(t.min(TITLE as f64)) == Some(true) { picture.update(&film.image) }
        draw(art, &picture, t as f32);
        let skip = get_last_key_pressed().is_some() || [MouseButton::Left, MouseButton::Right].into_iter().any(is_mouse_button_pressed);
        if skip || t as f32 > END || is_quit_requested() { break }
        next_frame().await
    }
    if let Some(s) = &sound { stop_sound(s) }
    show_mouse(true);
    // The key that ends the film does nothing in the menu.
    next_frame().await
}

/// The film as it is `t` seconds after its start, for a picture of it.
pub fn still(art: &mut Art, t: f32) {
    let mut film = Film::open(&asset_dir().join("intro.mpg")).expect("the film");
    let start = get_time();
    film.sound();
    let heard = get_time();
    film.seek(t.min(TITLE) as f64);
    println!("sound decoded in {:.0} ms, {:.1} ms for each picture", (heard - start) * 1e3, (get_time() - heard) * 1e3 / (film.at / film.step));
    draw(art, &Texture2D::from_image(&film.image), t);
}

#[test]
fn the_film_has_all_its_pictures_and_sound() {
    let mut film = Film::open(&asset_dir().join("intro.mpg")).unwrap();
    let sound = (film.sound().len() - 44) as f64 / 4.0 / 44100.0;
    assert_eq!(film.seek(10.0), Some(true));
    let light = film.image.bytes.chunks(4).map(|p| p[0] as u64).sum::<u64>() / (film.image.bytes.len() as u64 / 4);
    assert!((5..200).contains(&light), "{light}");
    assert_eq!(film.seek(10.0), Some(false));
    while film.seek(film.at).is_some() {}
    assert!(film.at > TITLE as f64 && (film.at - sound).abs() < 0.3, "{} s of pictures, {sound} s of sound", film.at);
}
#[test]
fn no_film_is_no_trouble() {
    assert!(Film::open(&asset_dir().join("no.mpg")).is_none());
    let f = std::env::temp_dir().join(format!("aon-film-{}", std::process::id()));
    for bytes in [vec![], vec![7u8; 5000], std::fs::read(asset_dir().join("intro.mpg")).unwrap()[..3000].to_vec()] {
        std::fs::write(&f, bytes).unwrap();
        if let Some(mut f) = Film::open(&f) { f.sound(); while f.seek(f.at).is_some() {} }
    }
    std::fs::remove_file(f).unwrap();
}
