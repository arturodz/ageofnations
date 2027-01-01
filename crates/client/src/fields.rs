//! Where new farms go: packed around the nearest mill or town center, one for every villager sent.
use macroquad::prelude::*;
use sim::*;

const SIZE: i32 = 3;
/// Tiles between a drop site and a farm up to which farms are drawn to it.
const REACH: i32 = 5;

/// Corners of up to `n` farms, the one under the cursor last. Away from any drop site there is one, where the cursor is.
pub fn lay(w: &World, me: u8, cursor: Vec2, n: usize) -> Vec<(i32, i32)> {
    let half = SIZE as f32 / 2.0;
    let own = ((cursor.x - half + 0.5).floor() as i32, (cursor.y - half + 0.5).floor() as i32);
    // Tiles between a square of ground and a farm, along the longer way.
    let gap = |(x, y, s): (i32, i32, i32), f: (i32, i32)| [f.0 - x - s, x - f.0 - SIZE, f.1 - y - s, y - f.1 - SIZE].into_iter().max().unwrap().max(0);
    let home = w.iter().filter(|b| b.owner == me && matches!(b.kind, Kind::Mill | Kind::TownCenter))
        .map(|b| { let s = BASE[b.kind as usize].size; ((b.x - s * FP / 2) / FP, (b.y - s * FP / 2) / FP, s) })
        .min_by_key(|&h| (gap(h, own), h));
    let Some(home) = home.filter(|h| gap(*h, own) <= REACH) else { return vec![own] };
    let r = REACH + SIZE;
    let mut free: Vec<(i32, i32)> = (home.1 - r..=home.1 + home.2 + r).flat_map(|y| (home.0 - r..=home.0 + home.2 + r).map(move |x| (x, y)))
        .filter(|&(x, y)| gap(home, (x, y)) <= REACH && w.can_place(me, Kind::Farm, x, y)).collect();
    let mut laid: Vec<(i32, i32)> = vec![];
    while laid.len() < n.max(1) {
        // How much of its edge a farm shares with the drop site, other farms and those just laid: this is what packs them.
        let snug = |f: (i32, i32)| (0..SIZE).flat_map(|i| [(f.0 + i, f.1 - 1), (f.0 + i, f.1 + SIZE), (f.0 - 1, f.1 + i), (f.0 + SIZE, f.1 + i)]).filter(|&(x, y)| {
            laid.iter().any(|l| (l.0..l.0 + SIZE).contains(&x) && (l.1..l.1 + SIZE).contains(&y))
                || w.map.inside(x, y) && w.get(w.map.occ[w.map.idx(x, y)]).is_some_and(|b| b.owner == me && matches!(b.kind, Kind::Farm | Kind::Mill | Kind::TownCenter))
        }).count() as f32;
        let from = |f: (i32, i32), p: Vec2| (vec2(f.0 as f32, f.1 as f32) + half).distance(p);
        let middle = vec2(home.0 as f32, home.1 as f32) + home.2 as f32 / 2.0;
        // The first follows the cursor; the others keep the farmers' way short.
        let cost = |f: (i32, i32)| if laid.is_empty() { from(f, cursor) - 0.3 * snug(f) } else { from(f, middle) + 0.15 * from(f, cursor) - 0.3 * snug(f) };
        let Some(best) = free.iter().copied().filter(|&f| snug(f) > 0.0).min_by(|a, b| cost(*a).total_cmp(&cost(*b))) else { break };
        laid.push(best);
        free.retain(|f| (f.0 - best.0).abs() >= SIZE || (f.1 - best.1).abs() >= SIZE);
    }
    if laid.is_empty() { return vec![own] }
    laid.reverse();
    laid
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn farms_pack_around_a_mill() {
        let mut w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 50, seats: (0..2).map(|i| Seat { civ: 0, team: i, ai: 0, boost: 0 }).collect() });
        w.map.res.fill(R_NONE);
        for v in &mut w.vis { v.fill(1) }
        let (x, y) = (w.map.n / 2, w.map.n / 2);
        for t in 0..w.map.terrain.len() { let (a, b) = w.map.xy(t); if (a - x).abs() < 14 && (b - y).abs() < 14 { w.map.terrain[t] = GRASS } }
        w.add_building(0, Kind::Mill, x, y, true);
        let at = vec2(x as f32 + 4.0, y as f32 + 1.0);
        let all = lay(&w, 0, at, 8);
        assert_eq!(all.len(), 8);
        for (i, a) in all.iter().enumerate() {
            assert!(w.can_place(0, Kind::Farm, a.0, a.1) && (a.0 - x).abs() <= 7 && (a.1 - y).abs() <= 7);
            assert!(all[..i].iter().all(|b| (a.0 - b.0).abs() >= SIZE || (a.1 - b.1).abs() >= SIZE), "{all:?}");
        }
        let near = all[7];
        assert!(near.0 == x + 2, "the one at the cursor touches the mill: {near:?}");
        // One after another they fill the same ground, and far away the cursor decides.
        w.add_building(0, Kind::Farm, near.0, near.1, false);
        assert!(!lay(&w, 0, at, 1).contains(&near));
        assert_eq!(lay(&w, 0, vec2(x as f32 + 12.5, y as f32 + 1.5), 5), [(x + 11, y)]);
    }
}
