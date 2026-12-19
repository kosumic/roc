//! The only browser inputs are integers. Output strings come from the
//! built-in card pool and fixed game messages, never arbitrary user text.
use crate::{deck, duel::*};
use std::{cell::RefCell, fmt::Write};

#[derive(Default)]
struct Session {
    game: Option<Duel>,
    build: Vec<Card>,
    output: String,
}

thread_local! {static SESSION: RefCell<Session> = RefCell::new(Session::default());}

fn payment(plan: Option<(Vec<usize>, usize)>) -> String {
    match plan {
        Some((indices, gold)) => format!(r#"{{"lands":{indices:?},"gold":{gold}}}"#),
        None => "null".to_owned(),
    }
}
fn player(g: &Duel, i: usize) -> String {
    let p = &g.p[i];
    let hide = i == 1;
    let route = p.route.map_or("null".into(), |k| k.to_string());
    let route_reason = if hide {
        String::new()
    } else {
        g.route_block(i).unwrap_or_default()
    };
    let site_reasons: Vec<_> = (0..p.lands.len())
        .map(|k| {
            if hide {
                String::new()
            } else {
                g.site_block(i, k).unwrap_or_default()
            }
        })
        .collect();
    let spent: Vec<_> = (0..p.lands.len()).map(|k| p.site_exhausted(k)).collect();
    let autonomous: Vec<_> = (0..p.lands.len()).map(|k| p.autonomous(k)).collect();
    let units:Vec<String>=p.units.iter().map(|u|{
        let reason=if hide{String::new()}else{g.ability_block(i,u).unwrap_or_default()};
        let mut preview = String::new();
        if !hide && g.phase == Phase::Block && g.actor == i {
            write!(preview, r#","blocking":{:?}"#, p.block_stats(u)).unwrap();
        }
        if u.attack != 0 && matches!(g.phase, Phase::Block | Phase::React | Phase::Assign)
            && let Some(damage) = g.strike_preview(u) {
            write!(preview, r#","strikePreview":{damage:?}"#).unwrap();
        }
        format!(r#"{{"id":{},"name":{:?},"army":{},"atk":{},"hp":{},"tap":{},"fresh":{},"aim":{},"guard":{},"blocked":{},"keywords":{:?},"generated":{},"reason":{reason:?}{preview}}}"#,
        u.id,u.card,army(u.card),p.power(u),u.health(),u.tapped,u.fresh,u.attack,u.guarding,u.blocked,p.keywords(u),u.generated)
    }).collect();
    let lands = p
        .lands
        .iter()
        .map(|(c, t)| format!("[{c:?},{t}]"))
        .collect::<Vec<_>>();
    let hand = if hide { &[][..] } else { &p.hand[..] };
    // Hand-indexed so a targeted spell has the same preview for every target.
    let payments = hand
        .iter()
        .map(|&card| payment(p.payment(card)))
        .collect::<Vec<_>>();
    let fees = hand.iter().map(|&c| p.fee(c)).collect::<Vec<_>>();
    let fatigue = p.fatigue;
    let used = p.org_used;
    let org_reasons = org_skills(p.faction).map(|s| g.influence_block(i, s).unwrap_or(""));
    let preparations = p.preparing.map_or_else(
        || "null".into(),
        |(c, turns)| format!(r#"{{"name":{c:?},"turns":{turns}}}"#),
    );
    let route_payment = payment(if !hide && route_reason.is_empty() {
        p.route_payment()
    } else {
        None
    });
    format!(
        r#"{{"fees":{fees:?},"preparing":{preparations},"route":{route},"routeReason":{route_reason:?},"routePayment":{route_payment},"governed":{},"sitesUsed":{},"siteLimit":{},"siteReasons":{site_reasons:?},"spent":{spent:?},"autonomous":{autonomous:?},"f":{},"life":{},"gold":{},"hand":{:?},"payments":[{}],"size":{},"pile":{},"units":[{}],"lands":[{}],"assets":{:?},"org":{},"orgUsed":{used},"orgReasons":{org_reasons:?},"fatigue":{fatigue},"skill":{},"placed":{},"pending":{:?},"policies":{:?}}}"#,
        p.governed,
        p.sites_used,
        p.site_limit(),
        p.faction,
        p.life,
        p.wealth,
        hand,
        payments.join(","),
        p.hand.len(),
        p.pile.len(),
        units.join(","),
        lands.join(","),
        p.assets,
        p.org,
        p.skill,
        p.placed,
        p.pending.unwrap_or(""),
        p.discarded_policies
    )
}

fn render(g: &Duel) -> String {
    let actions = g.choices();
    let ai = recommended(&actions).unwrap_or(0);
    let mut targets = std::collections::BTreeMap::new();
    let moves = actions
        .iter()
        .map(|m| {
            let Choice(k, a, b, s, ..) = m;
            let quote = if g.actor == 0 {
                match *k {
                    "activate" | "suppress" => g.activation_payment(m),
                    "prepare" | "reinforce" => g.p[0].alternative_payment(g.p[0].hand[*a]),
                    _ => None,
                }
            } else {
                None
            };
            let mut extra = if let Some(plan) = quote {
                format!(r#","payment":{}"#, payment(Some(plan)))
            } else {
                String::new()
            };
            if let Some(city) = m.city_target() {
                write!(extra, r#","city":{city}"#).unwrap();
            }
            if g.actor == 0 && *k == "suppress" {
                let card = g.p[0].unit(*a).unwrap().card;
                let ids = targets
                    .entry(card)
                    .or_insert_with(|| g.firing_targets(card))[*b];
                let ids: Vec<_> = ids.into_iter().filter(|&id| id != 0).collect();
                extra.push_str(&format!(r#","targets":{ids:?}"#));
            }
            format!(r#"{{"k":{k:?},"a":{a},"b":{b},"label":{s:?}{extra}}}"#)
        })
        .collect::<Vec<_>>();
    let splits = g.splits.iter().filter(|s| s.adjustable()).map(|s| {
        let guards = s.guards.iter().map(|(id, n)| format!("[{id},{n}]")).collect::<Vec<_>>().join(",");
        format!(r#"{{"attacker":{},"counter":{},"guards":[{guards}],"direct":{},"remaining":{},"trample":{}}}"#,
            s.attacker, s.counter, s.direct, s.remaining(), s.trample)
    }).collect::<Vec<_>>().join(",");
    let stack = g
        .stack
        .iter()
        .map(|(owner, card, id)| {
            let target =
                g.p.iter()
                    .find_map(|p| p.unit(*id))
                    .map_or("已离场", |u| u.card);
            format!(
                "{} · {card} → {target}",
                if *owner == 0 { "我方" } else { "对方" }
            )
        })
        .collect::<Vec<_>>();
    let revealed = g.revealed.as_ref().map_or_else(
        || "null".to_owned(),
        |(source, hand)| format!(r#"{{"source":{source:?},"hand":{hand:?}}}"#),
    );
    format!(
        r#"{{"active":{},"actor":{},"turn":{},"phase":"{:?}","winner":{},"why":{:?},"p":[{},{}],"log":{:?},"stack":{:?},"strikes":{:?},"firstStrikes":{},"damageStep":"{:?}","splits":[{splits}],"revealed":{},"draws":{:?},"swaps":{:?},"moves":[{}],"best":{}}}"#,
        g.active,
        g.actor,
        g.turn,
        g.phase,
        g.winner.unwrap_or(2),
        g.reason,
        player(g, 0),
        player(g, 1),
        g.log,
        stack,
        g.strikes,
        g.first_strikes,
        g.damage_step,
        revealed,
        g.ability_draws,
        g.swaps,
        moves.join(","),
        ai
    )
}

fn pool(f: usize) -> Vec<Card> {
    // Filter by implemented duel rules, independently of which cards happen
    // to appear in today's starter lists. Only the home organization is legal.
    deck::CARDS
        .iter()
        .filter_map(|&(c, _, kind, mark)| {
            if mark.is_some_and(|owner| owner != FACTIONS[f]) {
                return None;
            }
            (kind == deck::Kind::Land
                || stats(c).0 > 0
                || ORGS[f] == c
                || facility(c)
                || policy(c)
                || event(c)
                || matches!(c, "撤军" | "穿插突击" | "严明军纪"))
            .then_some(c)
        })
        .collect()
}
fn card_option(c: Card, n: usize) -> String {
    let (index, &(_, cost, card_type, mark)) = deck::CARDS
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.0 == c)
        .expect("all playable cards have a catalogue entry");
    let max = card_type.limit();
    let land = card_type == deck::Kind::Land;
    // The location sheets follow the order of the land entries in CARDS.
    let site = if land {
        index.to_string()
    } else {
        "null".into()
    };
    let kind = if facility(c) {
        "设施"
    } else if policy(c) {
        "政策"
    } else if event(c) {
        "事件"
    } else {
        ""
    };
    let (atk, hp) = stats(c);
    let (affiliation, rule) = biography(c).unwrap_or((mark.unwrap_or(""), ""));
    let rule = campaign_rule(c).unwrap_or(rule);
    let alt = alternative(c).map_or_else(
        || "null".into(),
        |a| {
            format!(
                r#"{{"kind":{:?},"fee":{:?},"text":{:?}}}"#,
                a.kind, a.fee, a.text
            )
        },
    );
    let power = if land {
        let city = crate::duel::site(c);
        format!(
            r#"{{"name":{:?},"text":{:?},"detail":{:?}}}"#,
            city.title,
            city.text(),
            city.city_rule(),
        )
    } else if let Some(a) = unit_ability(c) {
        let limit = if a.fee.is_empty() {
            ""
        } else {
            match ability_phase(c) {
                Some(Phase::Main) => "战前主阶段，同名每回合一次",
                Some(Phase::Second) => "战后主阶段，同名每回合一次",
                _ => "己方主阶段，同名每回合一次",
            }
        };
        format!(
            r#"{{"name":{:?},"text":{:?},"fee":{:?},"limit":{limit:?}}}"#,
            a.name, a.text, a.fee
        )
    } else {
        "null".into()
    };
    format!(
        r#"{{"keywords":{:?},"alternative":{alt},"ability":{power},"affiliation":{affiliation:?},"rule":{rule:?},"name":{c:?},"cost":{cost:?},"land":{land},"site":{site},"kind":{kind:?},"max":{max},"atk":{atk},"hp":{hp},"n":{n}}}"#,
        printed_keywords(c)
    )
}

fn catalog() -> String {
    let mut decks = Vec::new();
    for (f, name) in FACTIONS.iter().enumerate() {
        let cards = starter(f);
        let options = pool(f)
            .iter()
            .map(|&c| card_option(c, cards.iter().filter(|&&a| a == c).count()))
            .collect::<Vec<_>>();
        let paths = routes(f).map(|r| {
            format!(
                r#"{{"name":{:?},"art":{:?},"reward":{:?},"order":{:?},"text":{:?}}}"#,
                r.name,
                r.art,
                r.reward(),
                r.order.title,
                r.order.text()
            )
        });
        let variants = VARIANTS
            .iter()
            .enumerate()
            .filter(|(_, v)| v.faction() == f)
            .map(|(index, v)| {
                let cards = deck_cards(v.list);
                let counts: Vec<_> = pool(f)
                    .into_iter()
                    .map(|c| cards.iter().filter(|&&n| n == c).count())
                    .collect();
                format!(
                    r#"{{"id":{},"slug":{:?},"name":{:?},"summary":{:?},"counts":{counts:?}}}"#,
                    DECKS.len() + index,
                    v.slug,
                    v.name,
                    v.summary
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let powers = org_skills(f)
            .map(|s| {
                format!(
                    r#"{{"change":{},"name":{:?},"text":{:?}}}"#,
                    s.change, s.name, s.text
                )
            })
            .join(",");
        decks.push(format!(
            r#"{{"name":{name:?},"org":{:?},"powers":[{powers}],"routes":[{}],"chooseAt":{CHOOSE_AT},"governAt":{GOVERN_AT},"variants":[{variants}],"cards":[{}]}}"#,
            ORGS[f],paths.join(","),
            options.join(",")
        ));
    }
    format!("[{}]", decks.join(","))
}

#[unsafe(no_mangle)]
pub extern "C" fn list() -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        s.output = catalog();
        s.output.as_ptr()
    })
}
// Return common text only once, independently of factions and saved deck indices.
#[unsafe(no_mangle)]
pub extern "C" fn archive() -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        let tokens = deck::TOKENS.map(|c| {
            let (atk, hp) = stats(c);
            format!(r#"{c:?}:{{"atk":{atk},"hp":{hp}}}"#)
        });
        s.output = format!(
            r#"{{"lessons":{:?},"battles":{:?},"councils":{:?},"notes":{},"tokens":{{{}}}}}"#,
            PRACTICE.map(|s| s.name),
            BATTLES.map(|s| s.name),
            COUNCILS.map(|s| s.name),
            crate::flavor::catalog(|_| true),
            tokens.join(",")
        );
        s.output.as_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn length() -> usize {
    SESSION.with_borrow(|s| s.output.len())
}
#[unsafe(no_mangle)]
pub extern "C" fn clear() {
    SESSION.with_borrow_mut(|s| s.build.clear())
}
#[unsafe(no_mangle)]
pub extern "C" fn copies(f: usize, k: usize, n: usize) {
    if f >= DECKS.len() || n == 0 || n > 40 {
        return;
    }
    SESSION.with_borrow_mut(|s| {
        if let Some(c) = pool(f).get(k)
            && s.build.len() + n <= 40
        {
            s.build.extend(std::iter::repeat_n(*c, n));
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn start(f: usize, enemy: usize, seed: u32) -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        if f >= DECKS.len() || enemy >= PRESETS {
            return std::ptr::null();
        }
        let mut list = FACTIONS[f].to_string();
        let allowed = pool(f);
        for c in &s.build {
            if !allowed.contains(c) {
                return std::ptr::null();
            }
            writeln!(list, "\n1 {c}").unwrap();
        }
        if deck::check(&list).is_err() {
            return std::ptr::null();
        }
        let game = Duel::new(f, enemy, seed, s.build.clone());
        s.output = render(&game);
        s.game = Some(game);
        s.output.as_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn practice(preset: usize) -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        let Some(game) = Duel::practice(preset) else {
            return std::ptr::null();
        };
        s.output = render(&game);
        s.game = Some(game);
        s.output.as_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn preview(index: usize) -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        let Some(summary) = s.game.as_ref().and_then(|g| g.activation_preview(index)) else {
            return std::ptr::null();
        };
        s.output = format!("{summary:?}");
        s.output.as_ptr()
    })
}
// Keep the original action order and effects while replaying an old save.
// At the boundary, render the same position with the current legal actions.
#[unsafe(no_mangle)]
pub extern "C" fn replay_rules(version: u8) -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        let Some(g) = s.game.as_mut() else {
            return std::ptr::null();
        };
        g.replay_rules(version);
        s.output = render(g);
        s.output.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn step(index: usize) -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        let Some(g) = s.game.as_mut() else {
            return std::ptr::null();
        };
        let Some(m) = g.choices().get(index).cloned() else {
            return std::ptr::null();
        };
        g.apply(&m);
        s.output = render(g);
        s.output.as_ptr()
    })
}
