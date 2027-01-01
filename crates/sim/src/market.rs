//! One market shared by every player. Prices follow what actually exists in the match: stockpiles and
//! merchant stock push a price down, recent consumption pushes it up, and plentiful gold raises everything.
use crate::{data::*, world::World};

pub struct Market {
    /// What merchants hold and can sell.
    pub stock: [i32; 4],
    /// Gold per 100 units.
    pub price: [i32; 4],
    /// Consumption since the last market tick.
    pub used: [i32; 4],
    /// Smoothed consumption, scaled by 64.
    demand: [i32; 4],
    /// One sample every 10 game seconds, for the price chart.
    pub history: Vec<[i32; 4]>,
}

const FAIR: [i32; 4] = [65, 60, 100, 75];
/// Gold is the dearest there is: selling wood must never bring more of it than the same hands would mine.
const DEAREST: i64 = 90;
/// Merchant stock per player at the start, and the level caravans restore.
const RESERVE: i32 = 400;
pub const LOT: i32 = 100;

impl Market {
    pub fn new(players: i32) -> Self {
        Market { stock: [RESERVE * players; 4], price: FAIR, used: [0; 4], demand: [0; 4], history: vec![FAIR] }
    }
    /// Gold to buy one lot, and gold received for selling one, with the player's `Eco::fee`.
    pub fn buy_cost(&self, r: usize, fee: i32) -> i32 { (self.price[r] * (100 + fee) / 100).max(2) }
    pub fn sell_gain(&self, r: usize, fee: i32) -> i32 { (self.price[r] * (100 - fee) / 100).max(1) }
}

impl World {
    pub fn can_trade(&self, p: u8) -> bool { self.count(p, Kind::Market) > 0 }

    /// How far one lot moves the price.
    fn push(&self, p: u8, r: usize) -> i32 { (self.market.price[r] * (100 - self.players[p as usize].eco.steady) / 3000).max(1) }

    pub(crate) fn buy(&mut self, p: u8, r: usize) {
        if r > STONE || r == GOLD || !self.can_trade(p) || self.market.stock[r] < LOT { return }
        let (cost, push) = (self.market.buy_cost(r, self.players[p as usize].eco.fee), self.push(p, r));
        let res = &mut self.players[p as usize].res;
        if res[GOLD] < cost { return }
        res[GOLD] -= cost;
        res[r] += LOT;
        self.market.stock[r] -= LOT;
        self.market.price[r] += push;
    }

    pub(crate) fn sell(&mut self, p: u8, r: usize) {
        if r > STONE || r == GOLD || !self.can_trade(p) { return }
        let (gain, push) = (self.market.sell_gain(r, self.players[p as usize].eco.fee), self.push(p, r));
        let res = &mut self.players[p as usize].res;
        if res[r] < LOT { return }
        res[r] -= LOT;
        res[GOLD] += gain;
        self.market.stock[r] += LOT;
        self.market.price[r] = (self.market.price[r] - push).max(8);
    }

    /// Once per game second.
    pub(crate) fn market_tick(&mut self) {
        let n = self.players.iter().filter(|p| p.alive).count().max(1) as i32;
        let mut scarcity = [0i64; 4];
        for (r, s) in scarcity.iter_mut().enumerate() {
            let m = &mut self.market;
            // Smoothed over about 90 game seconds.
            m.demand[r] += (m.used[r] * 64 - m.demand[r]) / 90;
            m.used[r] = 0;
            // Caravans slowly return stock to its normal level.
            let gap = RESERVE * n - m.stock[r];
            m.stock[r] += if gap.abs() < 60 { gap.signum() } else { gap / 60 };
            let hoards: i32 = self.players.iter().filter(|p| p.alive).map(|p| p.res[r]).sum();
            let supply = (m.stock[r] / 2 + hoards) / n;
            let wanted = 350 + m.demand[r] * 60 / 64 / n;
            *s = (wanted as i64 + 100) * 1000 / (supply as i64 + 100);
        }
        for r in [FOOD, WOOD, STONE] {
            // Gold's own scarcity counts for half, so inflation is felt without swamping the rest.
            let target = (FAIR[r] as i64 * scarcity[r] * 2 / (scarcity[GOLD] + 1000)).clamp(12, DEAREST) as i32;
            let step = (target - self.market.price[r]) / 60;
            self.market.price[r] += if step == 0 { (target - self.market.price[r]).signum() } else { step };
        }
        if self.tick % (10 * GSEC as u32) == 0 {
            let p = self.market.price;
            self.market.history.push(p);
        }
    }
}
