//! Pages of units as `spritegen pack` presses them: blocks of 4 x 4 pixels that graphics cards read as they are (BC3, colours
//! times alpha), at full, half and quarter size. They take a quarter of the memory of plain pixels.
use crate::art::open;
use macroquad::{miniquad::{gl::*, RawId, TextureId}, prelude::*};

const BC3: u32 = 0x83F3;

/// A page in memory: pixels across and down, and the blocks at full, half and quarter size (the last only as read from a file).
#[derive(Default)]
pub struct Page { pub w: usize, pub h: usize, pub blocks: [Vec<u8>; 3] }
impl Page {
    pub fn new(w: usize, h: usize) -> Page { Page { w, h, blocks: [vec![0; w * h], vec![0; w * h / 4], vec![]] } }
    /// `index` is the text that goes with the picture; its first line has the size.
    pub fn read(file: &str, index: &str) -> Page {
        let size: Vec<usize> = index.lines().next().unwrap_or("").split(' ').filter_map(|v| v.parse().ok()).collect();
        let [w, h] = size[..] else { panic!("{file}: no size") };
        let mut page = Page::new(w, h);
        page.blocks[2] = vec![0; w * h / 16];
        let from = open(file).bytes;
        let n = page.blocks.iter().map(|b| b.len()).sum::<usize>() / 16;
        assert!(from.len() >= n * 16, "{file} is too short");
        for (b, to) in page.blocks.iter_mut().flat_map(|b| b.chunks_exact_mut(16)).enumerate() {
            // Alike parts of all blocks lie together in the file, which makes it smaller.
            for (at, k) in [(0, 2), (2, 6), (8, 4), (12, 4)] { to[at..at + k].copy_from_slice(&from[n * at + b * k..][..k]) }
        }
        page
    }
    /// The same at half the size.
    pub fn small(self) -> Page { let [_, half, quarter] = self.blocks; Page { w: self.w / 2, h: self.h / 2, blocks: [half, quarter, vec![]] } }
    /// Lays another page down at `(x, y)`, all of them multiples of 8.
    pub fn lay(&mut self, p: &Page, (x, y): (usize, usize)) {
        for (k, (to, from)) in self.blocks.iter_mut().zip(&p.blocks).take(2).enumerate() {
            // A row of blocks is four rows of pixels at one byte each.
            let (across, row) = ((self.w >> k) * 4, (p.w >> k) * 4);
            for (i, r) in from.chunks_exact(row).enumerate() { let at = ((y >> k) / 4 + i) * across + (x >> k) * 4; to[at..at + row].copy_from_slice(r) }
        }
    }
    /// The texture at full size, or at half with `k` 1.
    pub fn load(&self, k: usize) -> Texture2D {
        let (w, h) = (self.w >> k, self.h >> k);
        if !can() { return crate::art::smooth(&Image { width: w as u16, height: h as u16, bytes: unpack(&self.blocks[k], w, h) }) }
        // miniquad has no name for this format, and remembers what it bound: its texture goes back where it was.
        unsafe {
            let (mut id, mut before) = (0, 0);
            glGetIntegerv(GL_TEXTURE_BINDING_2D, &mut before);
            glGenTextures(1, &mut id);
            glBindTexture(GL_TEXTURE_2D, id);
            glCompressedTexImage2D(GL_TEXTURE_2D, 0, BC3, w as i32, h as i32, 0, (w * h) as i32, self.blocks[k].as_ptr() as *const _);
            for (what, to) in [(GL_TEXTURE_MIN_FILTER, GL_LINEAR), (GL_TEXTURE_MAG_FILTER, GL_LINEAR), (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE), (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)] { glTexParameteri(GL_TEXTURE_2D, what, to as i32) }
            glBindTexture(GL_TEXTURE_2D, before as u32);
            Texture2D::from_miniquad_texture(TextureId::from_raw_id(RawId::OpenGl(id)))
        }
    }
}
const GL_TEXTURE_BINDING_2D: u32 = 0x8069;

/// Whether the graphics card takes such blocks. All of the last twenty years do.
pub fn can() -> bool {
    static CAN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CAN.get_or_init(|| unsafe {
        let mut n = 0;
        glGetIntegerv(GL_NUM_EXTENSIONS, &mut n);
        (0..n.max(0) as u32).any(|i| { let s = glGetStringi(GL_EXTENSIONS, i); !s.is_null() && std::ffi::CStr::from_ptr(s as *const _).to_bytes() == b"GL_EXT_texture_compression_s3tc" })
    })
}

/// Gives back the memory of a texture of `Page::load`, which nobody else does.
pub fn free(t: &Texture2D) { if let (true, RawId::OpenGl(id)) = (can(), unsafe { get_internal_gl().quad_context.texture_raw_id(t.raw_miniquad_id()) }) { unsafe { glDeleteTextures(1, &id) } } }

/// The same as plain pixels.
fn unpack(blocks: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0; w * h * 4];
    for (i, b) in blocks.chunks_exact(16).enumerate() {
        let (x, y) = (i % (w / 4) * 4, i / (w / 4) * 4);
        let (a, c) = ([b[0] as u32, b[1] as u32], [u16::from_le_bytes([b[8], b[9]]), u16::from_le_bytes([b[10], b[11]])]);
        let (bits, picks) = (u64::from_le_bytes(b[..8].try_into().unwrap()) >> 16, u32::from_le_bytes(b[12..].try_into().unwrap()));
        let rgb = c.map(|c| { let c = c as u32; [(c >> 11) * 255 / 31, (c >> 5 & 63) * 255 / 63, (c & 31) * 255 / 31] });
        for p in 0..16 {
            let k = (bits >> (3 * p) & 7) as u32;
            let alpha = match k { 0 | 1 => a[k as usize], _ if a[0] > a[1] => ((8 - k) * a[0] + (k - 1) * a[1]) / 7, 6 => 0, 7 => 255, _ => ((6 - k) * a[0] + (k - 1) * a[1]) / 5 };
            let m = [[3, 0], [0, 3], [2, 1], [1, 2]][(picks >> (2 * p) & 3) as usize];
            let at = ((y + p / 4) * w + x + p % 4) * 4;
            for j in 0..3 { out[at + j] = ((m[0] * rgb[0][j] + m[1] * rgb[1][j]) / 3) as u8 }
            out[at + 3] = alpha as u8;
        }
    }
    out
}

#[test]
fn blocks_are_laid_and_read_where_they_belong() {
    // One red and one half-clear green block, side by side.
    let block = |a: u8, c: u16| { let mut b = [0u8; 16]; (b[0], b[1]) = (a, a); b[8..10].copy_from_slice(&c.to_le_bytes()); b };
    let mut small = Page::new(8, 8);
    small.blocks[0][..16].copy_from_slice(&block(255, 31 << 11));
    small.blocks[0][48..].copy_from_slice(&block(128, 63 << 5));
    small.blocks[1].copy_from_slice(&block(77, 31));
    let mut page = Page::new(32, 16);
    page.lay(&small, (16, 8));
    let (full, half) = (unpack(&page.blocks[0], 32, 16), unpack(&page.blocks[1], 16, 8));
    let at = |p: &[u8], w: usize, x: usize, y: usize| -> [u8; 4] { p[(y * w + x) * 4..][..4].try_into().unwrap() };
    assert_eq!((at(&full, 32, 17, 9), at(&full, 32, 23, 15), at(&full, 32, 15, 9)), ([255, 0, 0, 255], [0, 255, 0, 128], [0; 4]));
    assert_eq!((at(&half, 16, 8, 4), at(&half, 16, 7, 4)), ([0, 0, 255, 77], [0; 4]));
}
