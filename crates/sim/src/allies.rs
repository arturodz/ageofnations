//! What a computer player does for its side beyond fighting: troops for an ally in need, envoys, and trade.
use crate::{ai::*, command::*, data::*, forecast::*, host::*, plan::*, world::*};
use Kind::*;

impl World {
    /// Gives troops to an ally who loses the fight on his ground without them and wins it with them.
    pub(crate) fn reinforce(&mut self, p: u8, ai: &mut AiState, t: &Town) {
        if !self.due(ai, 80) || !t.threat.is_empty() || t.foes.is_empty() { return }
        let full = self.players[p as usize].pop >= self.pop_limit * 9 / 10;
        for q in self.allies(p).collect::<Vec<_>>() {
            let foes: Vec<Body> = t.foes.iter().copied().filter(|e| self.control[self.map.tile_at(e.x, e.y)] == q + 1).collect();
            let Some(at) = centre(&foes) else { continue };
            let theirs: Vec<Body> = self.iter().filter(|e| e.owner == q && e.kind.is_military() && !e.kind.is_ship() && e.inside == 0 && dist(e.x - at.0, e.y - at.1) < 20 * FP).map(body).collect();
            // Only those who get there in time, the nearest first, and never more than half of what we have.
            let mut gift: Vec<Body> = t.army.iter().copied().filter(|e| !e.kind.is_ship() && from(e, at) < 25 * FP && self.may_donate(p, self.get(e.id).unwrap(), q)).collect();
            gift.sort_by_key(|e| (from(e, at), e.id));
            gift.truncate((t.army.len() / 2).min((self.players[q as usize].cap - self.players[q as usize].pop).max(0) as usize));
            if gift.len() < 3 { continue }
            let (us, them) = (self.players[p as usize].eco, self.players[q as usize].eco);
            let foe = self.squads(foes.iter());
            let home = 100 + (them.home_hp + them.home_atk) / 2;
            let alone = margin([&self.squads(theirs.iter()), &foe], [home, 100]);
            let with = margin([&self.squads(theirs.iter().chain(&gift)), &foe], [home + us.gift, 100]);
            if alone > 0 || with < 0 { continue }
            // A full house can be filled again; otherwise it is our own strength we give away, the dearer the less of it there is.
            let price = if full { 0 } else { gift.len() as i32 * 400 / t.army.len() as i32 };
            if self.choose(ai.level, 200, vec![(100 + price, false), ((with - alone) / 2 + us.gift * 2 + them.home_hp, true)]) == Some(true) {
                self.run(p, Command::Donate { ids: ids(&gift).into_iter().take(MAX_IDS).collect(), to: q });
                self.tell(p, ai, "Take these soldiers.");
            }
        }
    }

    /// Where an embassy would pay: with an ally whose special unit does better against what we face than the best of our own.
    pub(crate) fn envoy(&self, p: u8, ai: &AiState) -> Option<(i32, i32)> {
        let pl = &self.players[p as usize];
        if self.count(p, Embassy) > 0 && self.iter().any(|e| e.owner == p && e.kind == Embassy && !e.done) { return None }
        let foe = self.expected(ai, pl.age, 1500);
        let good = |k: Kind| { let s = &pl.stats[k as usize]; margin([&[Squad { s, n: 150_000 / value(&s.cost).max(1) }], &foe], [100; 2]) };
        let own = soldiers(pl.civ, pl.age).map(good).max()?;
        self.allies(p).filter_map(|q| {
            let c = self.iter().find(|e| e.owner == q && e.kind == TownCenter && e.done)?;
            self.host(p, c.x / FP, c.y / FP)?;
            Some((good(CIVS[self.players[q as usize].civ].unique) - own, (c.x, c.y)))
        }).filter(|o| o.0 > 60).max().map(|o| o.1)
    }

    /// Gold a cart from `home` brings back in ten minutes, on the best route to an ally's building of a kind.
    pub(crate) fn traffic(&self, p: u8, home: &Ent, to: Kind) -> i32 {
        let s = &self.players[p as usize].stats[TradeCart as usize];
        self.iter().filter(|m| m.kind == to && m.done && m.owner != p && !self.hostile(p, m.owner) && self.land((m.x, m.y)) == self.land((home.x, home.y))).map(|m| {
            let tiles = dist(m.x - home.x, m.y - home.y) / FP;
            self.worth(p, home, m) * (600 * s.speed / 1000 * TICKS_PER_SEC as i32 / GSEC) / (tiles * 2).max(1)
        }).max().unwrap_or(0)
    }
}
