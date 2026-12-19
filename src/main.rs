//! Generate both offline puzzles or validate a custom deck.
mod deck;
mod flavor;
mod locale;
mod revolution;
use locale::{Language, Reader};
use std::fmt::Write;
use std::{env, fs, process::ExitCode};

const UNITS: [&str; 3] = ["直系混成旅", "野战炮队", "北洋步兵"];
const POWER: [u8; 3] = [4, 3, 2];
const AUTHORITY: u8 = 7;
const INFLUENCE: u8 = 8;
const MERCHANT_POWER: u8 = 1;
const MERCHANT_DEFENSE: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Hold,
    Government,
    Chamber,
}
use Target::*;

#[derive(Clone, Copy)]
enum Response {
    Pass,
    Breakthrough(usize),
    Protect(usize),
}
use Response::*;

struct Combat {
    orders: [Target; 3],
    blocked: Option<usize>,
    recalled: Option<usize>,
}

struct Outcome {
    authority: u8,
    player: u8,
    influence: u8,
    damage: [u8; 3],
    counter: u8,
    returned: Option<usize>,
}

impl Outcome {
    fn verdict(&self) -> &'static str {
        if self.authority == 0 {
            "直系获胜"
        } else if self.player == 0 {
            "江浙商帮获胜"
        } else {
            "封锁被阻止"
        }
    }
}

impl Combat {
    fn new(orders: [Target; 3]) -> Self {
        // The scenario's defender always protects the Chamber first.
        let priority = |skip: Option<usize>| {
            (0..3)
                .filter(|&i| orders[i] != Hold && Some(i) != skip)
                .max_by_key(|&i| (orders[i] == Chamber, POWER[i]))
        };
        let blocked = priority(None);
        let recalled = priority(blocked);
        Self {
            orders,
            blocked,
            recalled,
        }
    }

    fn resolve(&self, response: Response) -> Outcome {
        // Our order resolves before Recall, which resolves before combat damage.
        let unprotected = |&i: &usize| !matches!(response, Protect(j) if i == j);
        let returned = self.recalled.filter(unprotected);
        let counter = if self.blocked.filter(unprotected).is_some() {
            MERCHANT_POWER
        } else {
            0
        };
        let mut authority = AUTHORITY;
        let mut influence = INFLUENCE;
        let mut damage = [0; 3];
        for (i, &target) in self.orders.iter().enumerate() {
            if target == Hold || Some(i) == returned {
                continue;
            }
            let breaks = matches!(response, Breakthrough(j) if i == j);
            let power = POWER[i] + if breaks { 2 } else { 0 };
            damage[i] = match (self.blocked == Some(i), breaks) {
                (true, true) => power.saturating_sub(MERCHANT_DEFENSE),
                (true, false) => 0,
                (false, _) => power,
            };
            let pool = if target == Chamber {
                &mut influence
            } else {
                &mut authority
            };
            *pool = pool.saturating_sub(damage[i]);
        }
        // If the Chamber survives with enough influence, the opponent
        // always uses its −7 skill in the following main phase.
        let mut player = 6;
        if authority > 0 && influence >= 7 {
            influence -= 7;
            authority += 6;
            player -= 6;
        }
        Outcome {
            authority,
            player,
            influence,
            damage,
            counter,
            returned,
        }
    }
}

fn index(i: Option<usize>) -> i32 {
    i.map_or(-1, |v| v as i32)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let (lang, args) = match args.as_slice() {
        [flag, code, rest @ ..] if flag == "--lang" => {
            let Some(lang) = Language::parse(code) else {
                eprintln!("--lang zh | en | ja");
                return ExitCode::FAILURE;
            };
            (Some(lang), rest)
        }
        rest => (None, rest),
    };
    if args.is_empty() {
        render(lang);
        return ExitCode::SUCCESS;
    }
    let lang = lang.unwrap_or_else(Language::system);
    let reader = Reader::new(lang);
    match args {
        [command, name] if command == "story" => {
            let Some(story) = reader.story(name) else {
                eprintln!("{}", reader.tr("找不到《{0}》").replace("{0}", name));
                return ExitCode::FAILURE;
            };
            println!("{story}");
        }
        [command, file] if command == "check" => {
            match fs::read_to_string(file)
                .map_err(|err| err.to_string())
                .and_then(|text| reader.check(&text))
            {
                Ok(report) => println!("{report}"),
                Err(err) => {
                    eprintln!(
                        "{file}{}{}",
                        if lang == Language::English {
                            ": "
                        } else {
                            "："
                        },
                        err
                    );
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => {
            eprintln!(
                "{}",
                reader.tr("用法：roc > demo.html、roc check <牌表文件> 或 roc story <牌名>")
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn render(lang: Option<Language>) {
    let mut data = String::new();
    // A ternary digit per unit, in display order. The UI uses matching button values.
    for n in 0..27 {
        let orders =
            std::array::from_fn(|i| [Hold, Government, Chamber][n / 3usize.pow(i as u32) % 3]);
        let battle = Combat::new(orders);
        write!(
            data,
            "{{block:{},recall:{},options:[",
            index(battle.blocked),
            index(battle.recalled)
        )
        .unwrap();
        let mut replies = vec![("不出牌".to_owned(), Pass)];
        for (i, unit) in UNITS.iter().enumerate() {
            if orders[i] != Hold {
                replies.push((format!("穿插突击 · {unit}"), Breakthrough(i)));
            }
        }
        for i in [battle.recalled, battle.blocked].into_iter().flatten() {
            replies.push((format!("严明军纪 · {}", UNITS[i]), Protect(i)));
        }
        for (label, response) in replies {
            let out = battle.resolve(response);
            write!(data, "{{label:{label:?},result:{:?},authority:{},player:{},influence:{},damage:{:?},counter:{},returned:{}}},",
                out.verdict(), out.authority, out.player, out.influence, out.damage, out.counter, index(out.returned)).unwrap();
        }
        data.push_str("]},\n");
    }
    let template = include_str!("battle.html");
    // The puzzles use a small subset of the same offline catalogue as the duel.
    let notes = flavor::catalog(|name| UNITS.contains(&name) || template.contains(name));
    // A normal build must follow the player's browser, never the build host.
    let root = lang.map_or_else(
        || r#"<html lang="zh-CN">"#.to_owned(),
        |lang| format!(r#"<html lang="{0}" data-default-lang="{0}">"#, lang.tag()),
    );
    let page = template
        .replace(r#"<html lang="zh-CN">"#, &root)
        .replace("@I18N@", include_str!("../web/i18n.js"))
        .replace("@NOTES@", &notes)
        .replace("@REVOLUTION@", &revolution::positions())
        .replace("@UNITS@", &format!("{UNITS:?}"))
        .replace("@POWER@", &format!("{POWER:?}"))
        .replace("@AUTHORITY@", &AUTHORITY.to_string())
        .replace("@INFLUENCE@", &INFLUENCE.to_string())
        .replace("@CASES@", &data)
        .replace("@REPORT@", include_str!("../web/report.js"));
    let labels = [
        locale::NAMES,
        include_str!("../locales/game.tsv"),
        locale::UI,
        include_str!("../locales/rules.tsv"),
        include_str!("../locales/events.tsv"),
        locale::HISTORY,
    ]
    .into_iter()
    .flat_map(str::lines)
    .filter(|row| {
        let Some((id, _)) = row.split_once('\t') else {
            return false;
        };
        if let Some(card) = id
            .strip_prefix("note:")
            .or_else(|| id.strip_prefix("credit:"))
        {
            notes.contains(&format!(r#""{card}":"#))
        } else {
            !id.starts_with('#') && page.contains(id)
        }
    })
    .chain(include_str!("../locales/puzzles.tsv").lines())
    .collect::<Vec<_>>()
    .join("\n");
    let page = page
        .replace("@TRANSLATIONS@", &format!("{labels:?}"))
        .replace("@RESOURCES@", include_str!("../web/resources.css"))
        .replace("@VOLLEY@", include_str!("../web/volley.js"))
        .replace(
            "@RIFLE@",
            &format!("{:?}", include_bytes!("../web/audio/rifle.wav")),
        )
        .replace(
            "@CANNON@",
            &format!("{:?}", include_bytes!("../web/audio/cannon.wav")),
        );
    print!("{page}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_damages_government_after_merchant_blocks() {
        let fight = Combat::new([Government; 3]);
        let out = fight.resolve(Breakthrough(0));
        assert_eq!(out.damage, [5, 0, 2]);
        assert_eq!(out.verdict(), "直系获胜");
    }

    #[test]
    fn a_recalled_attacker_deals_no_damage_even_if_buffed() {
        let out = Combat::new([Government; 3]).resolve(Breakthrough(1));
        assert_eq!(out.damage, [0, 0, 2]);
        assert_eq!(out.verdict(), "江浙商帮获胜");
    }

    #[test]
    fn protection_foils_recall_but_does_not_grant_breakthrough() {
        let out = Combat::new([Chamber, Chamber, Government]).resolve(Protect(1));
        assert_eq!(out.damage, [0, 3, 2]);
        assert_eq!((out.authority, out.influence), (5, 5));
        assert_eq!(out.verdict(), "封锁被阻止");
    }

    #[test]
    fn protection_stops_the_merchant_but_does_not_save_a_different_attacker() {
        let fight = Combat::new([Government; 3]);
        let out = fight.resolve(Protect(0));
        assert_eq!(fight.resolve(Pass).counter, 1);
        assert_eq!(out.counter, 0);
        assert_eq!(out.returned, Some(1));
        assert_eq!(out.damage, [0, 0, 2]);
    }

    #[test]
    fn lone_attacker_can_break_through_without_a_recall() {
        let fight = Combat::new([Hold, Hold, Chamber]);
        assert_eq!(fight.resolve(Pass).verdict(), "江浙商帮获胜");
        assert_eq!(fight.resolve(Breakthrough(2)).influence, 5);
    }
}
