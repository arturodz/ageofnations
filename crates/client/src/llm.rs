//! Optional strategist: Claude reads a short situation report for each computer team about once a minute and
//! adjusts the plan its fast built-in AI follows. The game never waits for it. Only the host runs it, and the
//! resulting plans travel as ordinary commands, so every machine stays in step.
use anthropic::types::beta::messages::{BetaEffortLevel, BetaFallbacksParam, BetaJsonOutputFormat, BetaMessageParam, BetaOutputConfig, MessageCreateParams};
use serde::Deserialize;
use sim::*;
use std::{fmt::Write, sync::mpsc, time::Duration};

const EVERY: u32 = 60 * TICKS_PER_SEC;

pub struct Advisor { ask: mpsc::Sender<String>, answers: mpsc::Receiver<Result<Reply, String>>, last: u32, waiting: usize, pub status: String }

#[derive(Deserialize)]
struct Reply { orders: Vec<Advice> }
#[derive(Deserialize)]
struct Advice { player: u8, economy: u8, infantry: u8, archers: u8, cavalry: u8, siege: u8, navy: u8, aggression: u8, focus_player: i16, defend: bool, reason: String }

const SYSTEM: &str = "You are the high command of a computer-controlled team in a medieval real-time strategy game. \
A fast built-in AI handles all units; you only set its strategic weights, each 0 to 100, where 50 is neutral. \
Counters: spearmen beat cavalry, cavalry beats archers and siege, archers beat infantry and spearmen, skirmishers beat archers, \
infantry beats spearmen and buildings, camels beat cavalry, siege beats buildings and massed archers. \
High economy means more villagers and later attacks. High aggression means earlier, more frequent attacks. \
Use navy only on maps with water. Set defend when the team is losing ground. focus_player is an enemy player number, or -1 for no preference. \
Return one order per player on your team, with a reason of at most 12 words.";

impl Advisor {
    /// None when no Claude credentials are configured.
    pub fn start() -> Option<Advisor> {
        let model = std::env::var("AON_MODEL").unwrap_or_else(|_| "claude-opus-5-5".into());
        let client = anthropic::Client::from_env().ok()?;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
        let (ask, inbox) = mpsc::channel::<String>();
        let (outbox, answers) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(report) = inbox.recv() {
                let call = async {
                    let params = MessageCreateParams::new(model.as_str(), [BetaMessageParam::user(report)], 16000)
                        .system(SYSTEM)
                        .output_config(BetaOutputConfig::new().effort(BetaEffortLevel::Low).format(BetaJsonOutputFormat::new(schema())))
                        .add_beta("server-side-fallback-2026-07-01")
                        .fallbacks(BetaFallbacksParam::Default);
                    let m = client.beta().messages().create(params).await.map_err(|e| e.to_string())?;
                    // Refusals and cut-off replies fail to parse and are simply skipped.
                    m.parse_output::<Reply>().map_err(|e| e.to_string())
                };
                let r = rt.block_on(async { tokio::time::timeout(Duration::from_secs(50), call).await }).unwrap_or(Err("timed out".into()));
                if outbox.send(r).is_err() { break }
            }
        });
        Some(Advisor { ask, answers, last: 0, waiting: 0, status: "strategist ready".into() })
    }

    /// Sends reports when due and returns new plans.
    pub fn poll(&mut self, w: &World) -> Vec<Command> {
        if self.waiting == 0 && w.over.is_none() && w.tick >= self.last + EVERY {
            self.last = w.tick;
            let mut teams: Vec<u8> = w.players.iter().filter(|p| p.ai.is_some() && p.alive).map(|p| p.team).collect();
            teams.sort_unstable();
            teams.dedup();
            for t in teams { if self.ask.send(report(w, t)).is_ok() { self.waiting += 1 } }
        }
        let mut out = vec![];
        while let Ok(r) = self.answers.try_recv() {
            self.waiting = self.waiting.saturating_sub(1);
            match r {
                Ok(r) => for a in r.orders {
                    if w.players.get(a.player as usize).is_none_or(|p| p.ai.is_none()) { continue }
                    self.status = format!("{}: {}", CIVS[w.players[a.player as usize].civ].name, a.reason);
                    let pc = |v: u8| v.min(100);
                    out.push(Command::Direct { player: a.player, plan: Directive {
                        economy: pc(a.economy), infantry: pc(a.infantry), archers: pc(a.archers), cavalry: pc(a.cavalry), siege: pc(a.siege), navy: pc(a.navy),
                        aggression: pc(a.aggression), focus: if (0..w.players.len() as i16).contains(&a.focus_player) { a.focus_player as u8 + 1 } else { 0 }, defend: a.defend,
                    } });
                },
                Err(e) => self.status = format!("strategist unavailable: {e}"),
            }
        }
        out
    }
}

fn schema() -> serde_json::Value {
    let int = serde_json::json!({ "type": "integer" });
    let mut props = serde_json::Map::new();
    let names = ["player", "economy", "infantry", "archers", "cavalry", "siege", "navy", "aggression", "focus_player"];
    for n in names { props.insert(n.into(), int.clone()); }
    props.insert("defend".into(), serde_json::json!({ "type": "boolean" }));
    props.insert("reason".into(), serde_json::json!({ "type": "string" }));
    let required: Vec<&String> = props.keys().collect();
    let one = serde_json::json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false });
    serde_json::json!({ "type": "object", "properties": { "orders": { "type": "array", "items": one } }, "required": ["orders"], "additionalProperties": false })
}

/// What one team knows, and nothing it could not see.
fn report(w: &World, team: u8) -> String {
    let mut s = format!("Minute {} of the match. Water on map: {}.\n", w.tick / 1200, w.map.terrain.contains(&WATER));
    let _ = writeln!(s, "To win: {}. {}.", w.rules.victory.about(), if w.tick < w.truce() { format!("A truce holds until minute {}", w.truce() / 1200) } else { "There is no truce".into() });
    for c in &w.clocks { let _ = writeln!(s, "{} will win by {:?} in {} minutes unless stopped.", if c.team == team { "Your side" } else { "An enemy side" }, c.how, c.ends.saturating_sub(w.tick) / 1200); }
    for (i, p) in w.players.iter().enumerate() {
        let id = i as u8;
        let _ = write!(s, "Player {i} ({}, {}{}): score {}, controls {}% of the land", CIVS[p.civ].name, if p.team == team { "yours" } else { "enemy" }, if p.alive { "" } else { ", defeated" }, w.score(id), p.control / 10);
        if p.team == team {
            let army: Vec<String> = ALL.iter().filter(|k| k.is_military() && w.count(id, **k) > 0).map(|k| format!("{} {}", w.count(id, *k), k.name())).collect();
            let _ = write!(s, "; age {}, villagers {}, population {}/{}, food/wood/gold/stone {:?}, value destroyed {}, lost {}, army: {}", p.age + 1, w.count(id, Kind::Villager), p.pop, p.cap, p.res, p.killed, p.lost, army.join(", "));
        }
        s.push('\n');
    }
    if let Some(ai) = w.players.iter().filter(|p| p.team == team).find_map(|p| p.ai.as_ref()) {
        let seen: Vec<String> = ALL.iter().filter(|k| ai.seen[**k as usize] >= 16).map(|k| format!("{} {}", ai.seen[*k as usize] / 16, k.name())).collect();
        let _ = writeln!(s, "Enemy units scouted recently: {}", if seen.is_empty() { "none".into() } else { seen.join(", ") });
    }
    let _ = writeln!(s, "Market price per 100 food/wood/stone: {}/{}/{} gold.", w.market.price[FOOD], w.market.price[WOOD], w.market.price[STONE]);
    s
}

#[test]
fn reports_hide_enemy_details() {
    let w = World::new(&Setup { map: MapKind::Plains, size: Default::default(), rules: Default::default(), seed: 1, pop: 200, seats: (0..2).map(|i| Seat { civ: i, team: i, ai: 2, boost: 0 }).collect() });
    let r = report(&w, 1);
    assert_eq!(r.matches("villagers").count(), 1, "{r}");
    assert!(r.contains("Player 0 (Britons, enemy)"));
}
