//! What each resource is worth to a computer player at the moment. Every decision about the economy, from who chops wood to
//! which soldier is raised and what is sold, is a score at these prices, so a heap of anything makes whatever uses it attractive.
use crate::{ai::*, data::*, plan::makers, world::*};
use Kind::*;

/// Minutes of income and spending that are weighed against each other.
const SPAN: i32 = 3;
/// Looks at the town over which the usual prices are taken.
pub(crate) const SLOW: i32 = 400;

impl World {
    /// What a hand brings in per minute, walking included.
    // shortcut: measured once in computer matches (`worth` example), measure again when gathering rates change.
    pub(crate) fn yields(&self, p: u8) -> [i32; 4] {
        let e = &self.players[p as usize].eco;
        [18 * (e.farm + e.gather[FOOD]) / 200, 23 * e.gather[WOOD] / 100, 17 * e.gather[GOLD] / 100, 20 * e.gather[STONE] / 100].map(|v| v.max(1))
    }

    /// How many hands each resource should have, after `fixed` costs that come first; sets the prices on the way.
    /// The rest of the income goes to soldiers, in the proportions of the next ones.
    pub(crate) fn appraise(&self, p: u8, ai: &mut AiState, fixed: Cost, on: &[i32; 4], t: &Town) -> [i32; 4] {
        let hands = t.villagers;
        let pl = &self.players[p as usize];
        let make = self.yields(p);
        let mut bill = [0; 4];
        for k in &ai.levy { for (b, c) in bill.iter_mut().zip(pl.stats[*k as usize].cost) { *b += c } }
        let whole = bill.iter().sum::<i32>().max(1);
        // The army is a goal for minutes: the hands follow what is raised over time, not every change of mind.
        for r in 0..4 { let share = bill[r] * 16_000 / whole; ai.bill[r] += if self.tick < 1200 || ai.bill == [0; 4] { share - ai.bill[r] } else { (share - ai.bill[r]) / 100 } }
        let bill = if pl.age == 0 || ai.levy.is_empty() { [60, 40, 0, 0] } else { ai.bill.map(|b| b * whole / 16_000) };
        // The most soldiers that all hands together can pay for with what lies in store: whatever there is a heap of needs no hands.
        let (farm, plots) = (pl.stats[Farm as usize].cost[WOOD], self.count(p, Farm));
        let need = |rounds: i32| -> Cost {
            let mut n: Cost = std::array::from_fn(|r| fixed[r] + bill[r] * rounds / 16);
            let food = (n[FOOD] - pl.res[FOOD]).max(0);
            // Food costs wood: a field for every hand, sown again each time it is empty.
            if self.tick > 4 * 1200 { n[WOOD] += food * farm / pl.eco.farm_food.max(1) + (food / (make[FOOD] * SPAN) - plots).max(0) * farm }
            n
        };
        let hands_for = |rounds: i32| -> [i32; 4] { let n = need(rounds); std::array::from_fn(|r| (n[r] - pl.res[r]).max(0) * 4 / (make[r] * SPAN)) };
        // No more than the buildings can train and the town can house, or a heap would be thought well spent.
        let slots: i32 = ai.levy.iter().map(|&k| makers(k).map(|b| t.has(b)).sum::<i32>() * SPAN * 100 / pl.stats[k as usize].time.max(1)).sum::<i32>() / ai.levy.len().max(1) as i32;
        let most = if pl.age == 0 { 256 } else { slots.min(self.pop_limit - pl.pop + 10).max(1) * 16 / ai.levy.len().max(1) as i32 };
        let (mut low, mut high) = (0, most + 1);
        while high - low > 1 { let mid = (low + high) / 2; if hands_for(mid).iter().sum::<i32>() <= hands * 4 { low = mid } else { high = mid } }
        ai.full = pl.age > 0 && low == most;
        let need = need(low);
        ai.need = need;
        for r in 0..4 {
            // The work in it, by how much of what is still missing the hands on it bring in: a heap beyond the need is worth next to nothing, what holds everything up is dear.
            let cover = ((need[r] - pl.res[r]).max(0) as i64 * 100 / (on[r] * make[r] * SPAN + 30) as i64).clamp(5, 250) as i32;
            // Slowly, or the town would run after every purchase.
            ai.prices[r] += (cover * 16 * 20 / make[r] - ai.prices[r]) / 48;
            ai.usual[r] += ai.prices[r] - ai.usual[r] / SLOW;
        }
        // In quarters of a hand, so that small needs are not lost.
        let mut to = hands_for(low);
        // Whoever is left over works first where the stock still falls short of what will be needed.
        let mut weight: [i64; 4] = std::array::from_fn(|r| (need[r] as i64 - pl.res[r] as i64).max(0) * 16 / make[r].max(1) as i64);
        if weight.iter().all(|&w| w == 0) { weight = std::array::from_fn(|r| need[r].max(0) as i64 * 16 / make[r].max(1) as i64); }
        let whole = weight.iter().sum::<i64>().max(1);
        let over = (hands * 4 - to.iter().sum::<i32>()).max(0) as i64;
        for r in 0..4 { to[r] += (over * weight[r] / whole) as i32 }
        // Fields and camps are built for years, so the hands follow a change of plan only within the minute.
        for r in 0..4 { ai.split[r] = if self.tick < 40 { to[r] * 256 } else { ai.split[r] + (to[r] * 256 - ai.split[r]) / 32 } }
        ai.split
    }
}

impl AiState {
    /// What a price means to us, in resources of ordinary worth.
    pub(crate) fn feels(&self, c: &Cost) -> i32 { (0..4).map(|r| c[r] * self.prices[r]).sum::<i32>() / 1600 }
    /// Gold we would give for a hundred of something.
    pub(crate) fn bid(&self, r: usize) -> i32 { self.prices[r] * 100 / self.prices[GOLD].max(1) }
}

/// What must be paid in the next minutes whatever soldiers we raise.
pub(crate) fn upkeep(brood: i32, wants: &[Cost]) -> Cost {
    let mut v = [brood * 50, brood * 8, 0, 0];
    for c in wants { for r in 0..4 { v[r] += c[r] } }
    v
}
