//! Every map as raw pixels for a look at the drawings: `atlas PLAYERS SEED > FILE`. For each its side, then a
//! byte of ground (terrain, or 10 + what grows there), a byte of climate and one of height for every tile, starts marked 99.
use sim::*;
use std::io::Write;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let mut out = std::io::stdout().lock();
    for k in MAP_KINDS {
        let (m, starts) = generate(k, Size::Standard, a[0] as usize, a[1]);
        let mut px: Vec<[u8; 3]> = (0..m.terrain.len()).map(|t| [if m.res[t] == R_NONE { m.terrain[t] } else { 10 + m.res[t] }, m.climate[t], m.high(t) as u8]).collect();
        for s in starts { for b in 0..4 { for a in 0..4 { px[m.idx(s.0 + a, s.1 + b)][0] = 99 } } }
        out.write_all(&[m.n as u8]).unwrap();
        for p in px { out.write_all(&p).unwrap() }
    }
}
