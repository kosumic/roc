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
    let spent: Vec<_> = (0..p.lands.len()).map(|k| p.spent(k)).collect();
    let units:Vec<String>=p.units.iter().map(|u|{
        format!(r#"{{"id":{},"name":{:?},"atk":{},"hp":{},"tap":{},"fresh":{},"aim":{},"guard":{},"safe":{},"pierce":{}}}"#,
        u.id,u.card,p.power(u),stats(u.card).1-u.damage,u.tapped,u.fresh,u.attack,u.blocker,u.safe,p.breaks_through(u))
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
    let route_payment = payment(if !hide && route_reason.is_empty() {
        p.route_payment()
    } else {
        None
    });
    format!(
        r#"{{"route":{route},"routeReason":{route_reason:?},"routePayment":{route_payment},"governed":{},"siteUsed":{},"siteReasons":{site_reasons:?},"spent":{spent:?},"f":{},"life":{},"gold":{},"hand":{:?},"payments":[{}],"size":{},"pile":{},"units":[{}],"lands":[{}],"assets":{:?},"org":{},"skill":{},"placed":{},"pending":{:?},"policies":{:?}}}"#,
        p.governed,
        p.site_used,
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
    let moves = actions
        .iter()
        .map(|Choice(k, a, b, s, _)| format!(r#"{{"k":{k:?},"a":{a},"b":{b},"label":{s:?}}}"#))
        .collect::<Vec<_>>();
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
    let revealed = g
        .revealed
        .as_ref()
        .map_or_else(|| "null".to_owned(), |hand| format!("{hand:?}"));
    format!(
        r#"{{"active":{},"actor":{},"turn":{},"phase":"{:?}","winner":{},"why":{:?},"p":[{},{}],"log":{:?},"stack":{:?},"strikes":{:?},"revealed":{},"draws":{:?},"swaps":{:?},"moves":[{}],"best":{}}}"#,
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
    let (index, &(_, cost, card_type, _)) = deck::CARDS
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
    let (affiliation, rule) = biography(c).unwrap_or(("", ""));
    let power = if land {
        let city = crate::duel::site(c);
        format!(
            r#"{{"name":{:?},"text":{:?},"detail":{:?}}}"#,
            city.title,
            city.text(),
            city.city_rule(),
        )
    } else if let Some((name, text)) = unit_ability(c) {
        format!(r#"{{"name":{name:?},"text":{text:?}}}"#)
    } else {
        "null".into()
    };
    format!(
        r#"{{"ability":{power},"affiliation":{affiliation:?},"rule":{rule:?},"name":{c:?},"cost":{cost:?},"land":{land},"site":{site},"kind":{kind:?},"max":{max},"atk":{atk},"hp":{hp},"n":{n}}}"#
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
        let alternate = if *name == "革命派" {
            let expedition = deck_cards(EXPEDITION);
            let counts: Vec<_> = pool(f)
                .into_iter()
                .map(|c| expedition.iter().filter(|&&n| n == c).count())
                .collect();
            format!("{counts:?}")
        } else {
            "null".into()
        };
        decks.push(format!(
            r#"{{"name":{name:?},"org":{:?},"routes":[{}],"chooseAt":{CHOOSE_AT},"governAt":{GOVERN_AT},"alternate":{alternate},"cards":[{}]}}"#,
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
            r#"{{"notes":{},"tokens":{{{}}}}}"#,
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
