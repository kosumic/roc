//! Reproducible, seat-balanced AI play. Each ordered matchup has a designated
//! deck whose results are counted. Its reverse matchup uses independent deals.
//! --compare replays each deal with each of that deck's three commitments.
use roc::duel::{
    Card, Duel, ORGS, PRESETS, Phase, land, legend, mulligan, preset, preset_name, recommended,
};
use std::{collections::BTreeSet, env, thread};

#[derive(Default)]
struct Stats {
    games: usize,
    wins: usize,
    first_wins: usize,
    response_available: usize,
    reply_available: usize,
    behind: usize,
    comebacks: usize,
    spent_influence: usize,
    invested: usize,
    ultimate: usize,
    fatigue: usize,
    used_order: usize,
    joint_defense: usize,
    damage_choice: usize,
    held_discipline: usize,
    played_discipline: usize,
    used_ability: usize,
    used_wealth: usize,
    prepared: usize,
    reinforced: usize,
    expensive: usize,
    activations: std::collections::BTreeMap<Card, usize>,
    // Count matches, not the number of activations a long game allows.
    chen_played: usize,
    elected: usize,
    second_city: usize,
    reused_city: usize,
    peace: usize,
    picks: [usize; 3],
    names: [Card; 3],
    cities: BTreeSet<Card>,
    people: BTreeSet<Card>,
}

struct Outcome {
    won: bool,
    had_org: bool,
    suggested: usize,
}

impl Stats {
    fn play(&mut self, a: usize, b: usize, run: usize, forced: Option<usize>) -> Outcome {
        // Four consecutive games cover each combination of seat and initiative.
        let seat = run % 2;
        let (left, right) = if seat == 0 { (a, b) } else { (b, a) };
        let mut seed = ((run * PRESETS + a) * PRESETS + b) as u32 ^ 0x6492_0377;
        let mut game = loop {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let (f, cards) = preset(left);
            let g = Duel::new(f, right, seed, cards);
            if g.active == run / 2 % 2 {
                break g;
            }
        };
        let first = game.active == seat;
        // The right seat automatically mulligans on keep. Give the normally
        // human-controlled left seat exactly the same rule, via legal moves.
        let opening = game.choices();
        for k in mulligan(&game.p[0].hand) {
            game.apply(opening.iter().find(|m| m.0 == "swap" && m.1 == k).unwrap());
        }
        game.apply(opening.iter().find(|m| m.0 == "keep").unwrap());
        let mut used = false;
        let mut influence = [false; 3];
        let mut blocked_together = false;
        let mut split_damage = false;
        let mut held_discipline = false;
        let mut played_discipline = false;
        let mut activated = false;
        let mut paid = false;
        let mut prepared = false;
        let mut reinforced = false;
        let mut expensive = false;
        let mut chen_played = false;
        let mut elected = false;
        let mut second_city = false;
        let mut reused_city = false;
        let mut peace = false;
        let mut response = false;
        let mut reply = false;
        let mut fifth_turn = None;
        // Deals ending before commitment have identical outcomes on all three
        // paths. Count them once, with the first path as a placeholder.
        let (mut had_org, mut suggested) = (false, 0);
        for _ in 0..2500 {
            held_discipline |= game.p[seat].hand.contains(&"严明军纪");
            if game.winner.is_some() {
                break;
            }
            let moves = game.choices();
            // Count actual legal opportunities, even when the AI passes.
            if forced.is_none() {
                if game.phase == Phase::React && moves.iter().any(|m| m.0 == "play") {
                    response = true;
                    reply |= game.stack.last().is_some_and(|m| m.0 != game.actor);
                }
                // One snapshot after the draw and start-of-turn triggers.
                if game.turn == (if first { 9 } else { 10 }) && game.phase == Phase::Main {
                    fifth_turn.get_or_insert(game.p[1 - seat].life - game.p[seat].life);
                }
            }
            let mut action = &moves[recommended(&moves).unwrap_or_else(|| {
                let player=&game.p[game.actor];
                panic!("no moves: {left} {right} {seed} route {forced:?}, turn {}, {:?}, hand {}, pile {}, authority {}, last {:?}",game.turn,game.phase,player.hand.len(),player.pile.len(),player.life,game.log.iter().rev().take(4).collect::<Vec<_>>())
            })];
            if game.actor == seat {
                if let Some(k) = forced
                    && action.0 == "route"
                {
                    let p = &game.p[seat];
                    had_org = p.org > 0 || p.hand.contains(&ORGS[p.faction]);
                    suggested = action.1;
                    action = moves.iter().find(|m| m.0 == "route" && m.1 == k).unwrap();
                }
                let p = &game.p[seat];
                match action.0 {
                    "govern" => used = true,
                    "influence" => influence[action.1] = true,
                    "defend" if !blocked_together => {
                        let mut blocked = BTreeSet::new();
                        blocked_together = p
                            .units
                            .iter()
                            .any(|v| v.guarding != 0 && !blocked.insert(v.guarding));
                    }
                    "damage" => split_damage = true,
                    "site" => {
                        self.cities.insert(p.lands[action.1].0);
                        second_city |= p.sites_used == 1;
                        reused_city |= p.spent(action.1);
                    }
                    "end" => peace |= game.peace_bonus(),
                    "activate" | "suppress" => {
                        activated = true;
                        paid |= game.activation_payment(action).unwrap().1 > 0;
                        let source = p.unit(action.1).unwrap();
                        elected |= source.card == "陈炯明";
                        *self.activations.entry(source.card).or_default() += 1;
                    }
                    "play" | "prepare" | "reinforce" => {
                        let c = p.hand[action.1];
                        played_discipline |= c == "严明军纪";
                        chen_played |= c == "陈炯明";
                        if legend(c) {
                            self.people.insert(c);
                        }
                        prepared |= action.0 == "prepare";
                        reinforced |= action.0 == "reinforce";
                        if !land(c) {
                            let cost: u32 = roc::duel::cost(c)
                                .chars()
                                .map(|c| c.to_digit(10).unwrap_or(1))
                                .sum();
                            expensive |= cost >= 5;
                        }
                    }
                    _ => {}
                }
            }
            game.apply(action);
        }
        let won = game
            .winner
            .unwrap_or_else(|| panic!("game stalled: {left} {right} {seed}"))
            == seat;
        self.games += 1;
        self.wins += usize::from(won);
        self.first_wins += usize::from(first && won);
        self.response_available += usize::from(response);
        self.reply_available += usize::from(reply);
        if fifth_turn.is_some_and(|gap| gap >= 5) {
            self.behind += 1;
            self.comebacks += usize::from(won);
        }
        assert_eq!(game.p[1 - game.winner.unwrap()].life, 0);
        assert!(game.p[game.winner.unwrap()].life > 0);
        self.invested += usize::from(influence[0]);
        self.spent_influence += usize::from(influence[1] || influence[2]);
        self.ultimate += usize::from(influence[2]);
        self.fatigue += usize::from(game.p[seat].fatigue > 0);
        self.used_order += usize::from(used);
        self.joint_defense += usize::from(blocked_together);
        self.damage_choice += usize::from(split_damage);
        self.held_discipline += usize::from(held_discipline);
        self.played_discipline += usize::from(played_discipline);
        self.used_ability += usize::from(activated);
        self.used_wealth += usize::from(paid);
        self.prepared += usize::from(prepared);
        self.reinforced += usize::from(reinforced);
        self.expensive += usize::from(expensive);
        self.chen_played += usize::from(chen_played);
        self.elected += usize::from(elected);
        self.second_city += usize::from(second_city);
        self.reused_city += usize::from(reused_city);
        self.peace += usize::from(peace);
        let p = &game.p[seat];
        if let Some(k) = p.route {
            self.picks[k] += 1;
            self.names[k] = p.plan_name();
        }
        Outcome {
            won,
            had_org,
            suggested,
        }
    }
    fn pct(&self, n: usize) -> f64 {
        100. * n as f64 / self.games as f64
    }
    fn effective_routes(&self) -> f64 {
        let n = self.picks.iter().sum::<usize>();
        if n == 0 {
            return 0.;
        }
        let entropy = self
            .picks
            .iter()
            .filter(|&&v| v > 0)
            .map(|&v| {
                let p = v as f64 / n as f64;
                -p * p.ln()
            })
            .sum::<f64>();
        entropy.exp()
    }
}

// Does knowing the opponent or holding an organization help choose a route?
// Alternate blocks of four deals to balance seats. Choose on one half, count
// wins on the other, then swap. Break ties by the same route order throughout.
fn evaluate_routes(matchups: &[[[usize; 3]; 2]]) -> (usize, usize) {
    let (mut fixed, mut tailored) = (0, 0);
    for train in 0..2 {
        let test = 1 - train;
        let common = (0..3)
            .max_by_key(|&k| matchups.iter().map(|m| m[train][k]).sum::<usize>())
            .unwrap();
        for wins in matchups {
            let best = (0..3).max_by_key(|&k| wins[train][k]).unwrap();
            fixed += wins[test][common];
            tailored += wins[test][best];
        }
    }
    (fixed, tailored)
}

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let n = args.first().map_or(Some(120), |a| a.parse::<usize>().ok());
    let compare = args.get(1).is_some_and(|a| a == "--compare");
    let Some(n) = n.filter(|v| {
        *v > 0 && *v <= 100_000 && v % 4 == 0 && args.len() <= 1 + usize::from(compare)
    }) else {
        eprintln!(
            "用法　cargo run --release --example league -- 400 [--compare]（局数须为 4 的正整数倍，最多 100000）"
        );
        std::process::exit(2);
    };
    let jobs: Vec<_> = (0..PRESETS)
        .map(|a| {
            thread::spawn(move || {
                let mut rows =
                    Vec::from_iter((0..if compare { 3 } else { 1 }).map(|_| Stats::default()));
                let mut changed = 0usize;
                let mut matchups = [[[0usize; 3]; 2]; PRESETS];
                let mut organizations = [[[0usize; 3]; 2]; 2];
                let mut recommended_wins = 0;
                for b in (0..PRESETS).filter(|&b| b != a) {
                    for run in 0..n {
                        let mut wins = 0;
                        for (k, stats) in rows.iter_mut().enumerate() {
                            let result = stats.play(a, b, run, compare.then_some(k));
                            if result.won {
                                wins += 1;
                                matchups[b][run / 4 % 2][k] += 1;
                                organizations[usize::from(result.had_org)][run / 4 % 2][k] += 1;
                                recommended_wins += usize::from(result.suggested == k);
                            }
                        }
                        // Same seats, opponent and shuffle, only the route changes.
                        changed += usize::from(wins > 0 && wins < rows.len());
                    }
                }
                let (fixed, opponent) = evaluate_routes(&matchups);
                let (_, org) = evaluate_routes(&organizations);
                (rows, changed, fixed, opponent, org, recommended_wins)
            })
        })
        .collect();
    let mut games = 0;
    let (mut responses, mut replies, mut behind, mut comebacks, mut changes) = (0, 0, 0, 0, 0);
    let (mut fixed, mut tailored, mut by_org, mut suggested) = (0, 0, 0, 0);
    let mut cities = BTreeSet::new();
    let mut people = BTreeSet::new();
    let mut routes = BTreeSet::new();
    let mut unused = Vec::new();
    for (a, job) in jobs.into_iter().enumerate() {
        let (rows, changed, common, by_opponent, organization, ai) = job.join().unwrap();
        changes += changed;
        fixed += common;
        tailored += by_opponent;
        by_org += organization;
        suggested += ai;
        let name = preset_name(a);
        print!("{name}　");
        let mut here = BTreeSet::new();
        for (k, s) in rows.iter().enumerate() {
            if compare {
                print!("{} {:.1}%　", s.names[k], s.pct(s.wins));
            } else {
                print!(
                    "胜率 {:.1}%　先手 {:.1}%　后手 {:.1}%　消耗影响力 {:.1}%　施行 {:.1}%　有效路线 {:.2}　",
                    s.pct(s.wins),
                    s.pct(2 * s.first_wins),
                    s.pct(2 * (s.wins - s.first_wins)),
                    s.pct(s.spent_influence),
                    s.pct(s.used_order),
                    s.effective_routes()
                );
                for (path, count) in s.names.iter().zip(s.picks) {
                    print!("{path} {count}　");
                }
                print!(
                    "付费技能 {:.1}%　财富发动 {:.1}%　五费起 {:.1}%　筹备 {:.1}%　增援 {:.1}%　",
                    s.pct(s.used_ability),
                    s.pct(s.used_wealth),
                    s.pct(s.expensive),
                    s.pct(s.prepared),
                    s.pct(s.reinforced)
                );
                print!("合挡 {}　分伤 {}　", s.joint_defense, s.damage_choice);
                if s.held_discipline > 0 {
                    print!(
                        "严明军纪入手 {}　打出 {}　",
                        s.held_discipline, s.played_discipline
                    );
                }
                print!(
                    "提升影响力 {}　终极技能 {}　空库抽牌 {}　",
                    s.invested, s.ultimate, s.fatigue
                );
                for (card, n) in &s.activations {
                    print!("{card} {n}　");
                }
                if s.chen_played > 0 {
                    print!(
                        "陈炯明登场 {}　民选县长 {}　联省自治 {}　城市复用 {}　保境安民 {}　",
                        s.chen_played, s.elected, s.second_city, s.reused_city, s.peace
                    );
                }
            }
            games += s.games;
            responses += s.response_available;
            replies += s.reply_available;
            behind += s.behind;
            comebacks += s.comebacks;
            routes.extend(s.names.into_iter().filter(|c| !c.is_empty()));
            here.extend(s.cities.iter().copied());
            people.extend(s.people.iter().copied());
        }
        println!();
        for c in preset(a).1 {
            if land(c) && !here.contains(c) {
                unused.push(format!("{name}·{c}"));
            }
        }
        cities.extend(here);
    }
    if compare {
        println!("同牌序 {} 组　更换路线改变胜负 {changes} 组", games / 3);
        if n >= 8 {
            println!(
                "交叉验证　每副牌固定路线 {fixed} 胜　按对手选路线 {tailored} 胜　按手中或场上是否有组织选路线 {by_org} 胜"
            );
        }
        println!("电脑原本推荐的路线 {suggested} 胜");
    } else {
        println!("任一方可出即时牌回应 {responses} 局　可回应对方栈顶牌 {replies} 局");
        println!("统计方第五个回合开始落后至少 5 点统治力 {behind} 局　其中获胜 {comebacks} 局");
    }
    println!(
        "{games} 局　选定 {} 条路线　发动 {} 座城市　打出 {} 位传奇",
        routes.len(),
        cities.len(),
        people.len()
    );
    if !unused.is_empty() {
        println!("在对应预组里未发动的城市　{}", unused.join("、"));
    }
}
