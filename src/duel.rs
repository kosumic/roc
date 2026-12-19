use crate::deck::{CARDS, Kind};
mod abilities;
mod combat;
mod influence;
mod keywords;
mod mobilize;
mod people;
mod practice;
mod strategy;
pub(crate) use abilities::{ability_phase, unit_ability};
use combat::DamageStep;
pub use influence::org_skills;
pub(crate) use keywords::printed_keywords;
pub(crate) use mobilize::{alternative, campaign_rule};
pub(crate) use people::biography;
pub(crate) use practice::{BATTLES, COUNCILS, PRACTICE};
pub(crate) use strategy::{CHOOSE_AT, GOVERN_AT, routes, site};

pub type Card = &'static str;
pub(crate) const RULES_VERSION: u8 = 12;
pub(crate) use crate::deck::FACTIONS;
pub const DECKS: [&str; FACTIONS.len()] = [
    include_str!("../decks/zhili.txt"),
    include_str!("../decks/merchants.txt"),
    include_str!("../decks/revolution.txt"),
    include_str!("../decks/anhui.txt"),
    include_str!("../decks/fengtian.txt"),
    include_str!("../decks/yunnan.txt"),
    include_str!("../decks/guangxi.txt"),
    include_str!("../decks/constitution.txt"),
    include_str!("../decks/academia.txt"),
    include_str!("../decks/yue.txt"),
    include_str!("../decks/new-guangxi.txt"),
];
// Variants follow the base factions in release order. If another faction is
// added, migrate the previous variant ids in the web save loader.
pub struct Variant {
    pub slug: Card,
    pub name: Card,
    pub summary: Card,
    pub list: Card,
}

impl Variant {
    pub fn faction(&self) -> usize {
        let name = self.list.split_whitespace().next().unwrap();
        FACTIONS.iter().position(|&f| f == name).unwrap()
    }
}

pub const VARIANTS: &[Variant] = &[
    Variant {
        slug: "expedition",
        name: "粤军北伐",
        summary: "经营城市，以实业支援北伐",
        list: include_str!("../decks/expedition.txt"),
    },
    Variant {
        slug: "redeploy",
        name: "直军调防",
        summary: "先攻组织，战后回师稳住防线",
        list: include_str!("../decks/redeploy.txt"),
    },
    Variant {
        slug: "militia",
        name: "广州商团",
        summary: "储备财富，联动两城召集护商队",
        list: include_str!("../decks/militia.txt"),
    },
    Variant {
        slug: "cabinet",
        name: "府院之争",
        summary: "以武汉起兵，休战时积蓄财富",
        list: include_str!("../decks/cabinet.txt"),
    },
    Variant {
        slug: "guangxi-north",
        name: "桂军北伐",
        summary: "李白合兵，迂回压制后发起冲锋",
        list: include_str!("../decks/guangxi-north.txt"),
    },
    Variant {
        slug: "restoration",
        name: "丁巳复辟",
        summary: "拥立溥仪，集结警卫突然出击",
        list: include_str!("../decks/restoration.txt"),
    },
    Variant {
        slug: "coalition",
        name: "五省联军",
        summary: "招募民团，以太原军械支援联军",
        list: include_str!("../decks/coalition.txt"),
    },
    Variant {
        slug: "wartime",
        name: "战时国府",
        summary: "侦知敌情，调度金库与军队",
        list: include_str!("../decks/wartime.txt"),
    },
    Variant {
        slug: "burma",
        name: "滇缅公路",
        summary: "从昆明筑路，补充手牌和军费",
        list: include_str!("../decks/burma.txt"),
    },
    Variant {
        slug: "iron",
        name: "铁军北伐",
        summary: "李济深整编第四军，张发奎率军突击",
        list: include_str!("../decks/iron.txt"),
    },
];
pub const PRESETS: usize = DECKS.len() + VARIANTS.len();

pub fn preset(which: usize) -> (usize, Vec<Card>) {
    if which < DECKS.len() {
        (which, starter(which))
    } else {
        let d = &VARIANTS[which - DECKS.len()];
        (d.faction(), deck_cards(d.list))
    }
}

pub fn preset_name(which: usize) -> Card {
    if which < DECKS.len() {
        FACTIONS[which]
    } else {
        VARIANTS[which - DECKS.len()].name
    }
}

pub const ORGS: [Card; FACTIONS.len()] = [
    "保定军校",
    "上海总商会",
    "革命党支部",
    "安福俱乐部",
    "东三省督军署",
    "护国军政府",
    "地方议会",
    "国会",
    "北京大学",
    "广州市政厅",
    "广西省政府",
];
pub fn policy(c: Card) -> bool {
    matches!(
        c,
        "临时约法" | "全民动员" | "临时拨款" | "教育章程" | "乡团公约" | "天坛宪草"
    )
}
pub fn facility(c: Card) -> bool {
    matches!(
        c,
        "钱庄" | "兵工厂" | "大生纱厂" | "商务印书馆" | "海珠桥" | "广西大学"
    )
}
pub fn event(c: Card) -> bool {
    matches!(
        c,
        "侨界联络"
            | "护国运动"
            | "招商募股"
            | "公开讲演"
            | "号外"
            | "街头募捐"
            | "第一次直奉战争"
            | "北伐誓师"
            | "西原借款"
            | "棉花坡之战"
            | "百色缴械"
            | "重开国会"
            | "白话文运动"
            | "粤军回师"
            | "汀泗桥之战"
            | "龙潭之战"
    )
}

pub fn starter(f: usize) -> Vec<Card> {
    deck_cards(DECKS[f])
}
pub fn deck_cards(list: Card) -> Vec<Card> {
    let mut cards = vec![];
    for line in list.lines().skip(1) {
        let (n, c) = line.split_once(' ').unwrap();
        cards.extend(std::iter::repeat_n(c, n.parse().unwrap()));
    }
    cards
}
pub fn cost(c: Card) -> Card {
    CARDS.iter().find(|x| x.0 == c).map_or("", |x| x.1)
}
pub fn land(c: Card) -> bool {
    CARDS.iter().any(|x| x.0 == c && x.2 == Kind::Land)
}
fn multicolor(c: Card) -> bool {
    land(c) && cost(c).chars().count() > 1
}
pub fn legend(c: Card) -> bool {
    CARDS.iter().any(|x| x.0 == c && x.2 == Kind::Legend)
}
pub fn stats(c: Card) -> (i32, i32) {
    match c {
        "学生" | "工兵" | "民团" | "侦骑" | "上海商人" | "民兵" | "学员" => (1, 1),
        "警卫" | "卫戍营" | "奉军步兵" | "革命军" | "北洋步兵" | "筑路工程师" | "护国军" => {
            (2, 2)
        }
        "北洋第三师" | "桂军第一师" => (4, 5),
        "东北航空队" => (5, 4),
        "护国第一军" => (5, 5),
        "招商局船队" => (5, 6),
        "直系混成旅" | "蒋介石" | "袁世凯" | "孙传芳" | "粤军第一师" => (4, 4),
        "参战军" | "新编旅" | "野战炮队" | "黄兴" | "张宗昌" | "蔡锷" | "张勋" | "冯玉祥" => {
            (3, 3)
        }
        "敢死队" => (3, 1),
        "地方民团" | "报社记者" | "溥仪" => (1, 2),
        "滇军劲旅" | "装甲车队" | "讨逆军" => (4, 3),
        "山地炮队" | "韩复榘" | "张发奎" => (3, 2),
        "蔡元培" | "胡适" | "林徽因" | "宋子文" | "陈廉伯" => (1, 3),
        "张謇" | "徐世昌" => (1, 4),
        "陆荣廷" | "段祺瑞" | "护商队" | "康有为" | "莫荣新" | "胡汉民" | "冯国璋" => {
            (2, 4)
        }
        "孙文" | "阎锡山" => (2, 5),
        "议会卫队" | "桂军巡防营" | "梁启超" | "宋教仁" | "曹锟" | "徐树铮" | "黎元洪"
        | "汪精卫" | "戴笠" | "白崇禧" | "邓铿" | "第四军" | "黄绍竑" => (2, 3),
        "张作霖" | "唐继尧" | "吴佩孚" | "陈济棠" | "陈炯明" | "李宗仁" | "龙云" | "李济深"
        | "第七军" => (3, 4),
        _ => (0, 0),
    }
}
pub(crate) fn army(c: Card) -> bool {
    stats(c).0 > 0
        && !matches!(
            c,
            "学生"
                | "民团"
                | "段祺瑞"
                | "梁启超"
                | "蔡元培"
                | "上海商人"
                | "筑路工程师"
                | "报社记者"
                | "地方民团"
                | "孙文"
                | "宋教仁"
                | "张謇"
                | "胡汉民"
                | "胡适"
                | "林徽因"
                | "康有为"
                | "陈廉伯"
                | "徐世昌"
                | "黎元洪"
                | "宋子文"
                | "汪精卫"
                | "溥仪"
                | "戴笠"
        )
}
fn token(c: Card) -> bool {
    crate::deck::TOKENS.contains(&c)
}

#[derive(Clone, Default)]
pub struct Unit {
    pub id: usize,
    pub card: Card,
    pub fresh: bool,
    granted_haste: bool,
    sortie: bool,
    rallied: bool,
    joint: bool,
    flanking: bool,
    pub tapped: bool,
    pub temporary: bool,
    /// A token may copy a printed unit such as 革命军. It still vanishes on bounce.
    pub generated: bool,
    pub attack: usize,   // 0 resting, 1 government, 2 organization
    pub guarding: usize, // attacker id, zero when not assigned
    pub blocked: bool,   // latched at declaration, even if every blocker later leaves
    defense_bonus: i32,
    pub boost: i32,
    pub breakthrough: bool,
    pub safe: bool,
    pub damage: i32,
}
#[derive(Default, Clone)]
pub struct Player {
    pub faction: usize,
    pub life: i32,
    pub fatigue: i32,
    pub org_used: bool,
    pub wealth: usize,
    pub hand: Vec<Card>,
    pub pile: Vec<Card>,
    pub units: Vec<Unit>,
    pub lands: Vec<(Card, bool)>,
    pub assets: Vec<Card>,
    pub discarded_policies: Vec<Card>,
    pub pending: Option<Card>,
    event_played: bool,
    pub org: i32,
    pub skill: bool,
    pub placed: bool,
    pub route: Option<usize>,
    pub governed: bool,
    pub sites_used: u8,
    // Locations stay in deployment order. The historic mask counts different
    // cities for recruitment and influence, even when an order can be repeated.
    pub spent_sites: u64,
    autonomous_sites: u64,
    used_sites_this_turn: u64,
    attacked: bool,
    commanded: bool,
    pub skip: bool,
    pub rewarded: bool,
    growth: i32,
    diplomacy: bool,
    overseas_reward: bool,
    spent_wealth: bool,
    used_abilities: Vec<Card>,
    pub events_played: usize,
    pub preparing: Option<(Card, u8)>,
    policy: bool,
    facility: bool,
}
impl Player {
    fn has(&self, card: Card) -> bool {
        self.units.iter().any(|u| u.card == card)
    }
    fn count(&self, c: Card) -> usize {
        self.assets.iter().filter(|&&a| a == c).count()
    }
    pub fn unit(&self, id: usize) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }
    fn get(&mut self, id: usize) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.id == id)
    }
    pub fn power(&self, u: &Unit) -> i32 {
        self.power_for(u, u.attack != 0, u.guarding != 0)
    }
    fn power_for(&self, u: &Unit, attacking: bool, blocking: bool) -> i32 {
        let bonus = self.org >= 4
            && match FACTIONS[self.faction] {
                "直系" => attacking && matches!(u.card, "北洋步兵" | "学员"),
                "革命派" => attacking && u.card == "革命军",
                "奉系" => {
                    attacking
                        && !u.generated
                        && army(u.card)
                        && self.assets.iter().any(|&c| facility(c))
                }
                "旧桂系" => blocking && matches!(u.card, "地方民团" | "民团"),
                _ => false,
            };
        let supported = match u.card {
            "议会卫队" | "卫戍营" | "革命军" => self.assets.iter().any(|&c| policy(c)),
            "护商队" => self.wealth > 0,
            "第四军" => self.has("李济深") || self.has("张发奎"),
            _ => false,
        };
        let formation = i32::from(u.flanking) + 2 * i32::from(u.card == "第七军" && u.joint);
        stats(u.card).0 + u.boost + formation + i32::from(bonus) + i32::from(supported)
    }
    pub fn breaks_through(&self, u: &Unit) -> bool {
        u.breakthrough
            || u.flanking
            || (u.card == "装甲车队" && self.assets.contains(&"兵工厂"))
            || (u.card == "北洋第三师"
                && u.attack != 0
                && self
                    .units
                    .iter()
                    .any(|other| other.id != u.id && other.attack == u.attack && army(other.card)))
            || (FACTIONS[self.faction] == "滇系"
                && self.org >= 4
                && !u.generated
                && army(u.card)
                && stats(u.card).0 >= 3)
    }
    fn discard(&mut self, c: Card) {
        if policy(c) {
            self.discarded_policies.push(c)
        }
    }
    // Reassign earlier colours when two flexible sites overlap. A single
    // site can cover exactly one symbol, no matter how many colours it offers.
    fn assign(
        &self,
        color: char,
        priority: &[usize],
        slots: &mut [Option<char>],
        seen: &mut [bool],
    ) -> bool {
        for &i in priority {
            if seen[i] || !cost(self.lands[i].0).contains(color) {
                continue;
            }
            seen[i] = true;
            if slots[i].is_none_or(|prev| self.assign(prev, priority, slots, seen)) {
                slots[i] = Some(color);
                return true;
            }
        }
        false
    }
    fn plan(&self, fee: Card) -> Option<(Vec<usize>, usize)> {
        self.funding(fee, self.faction == 1 && self.org > 0)
    }
    fn funding(&self, fee: Card, spend_first: bool) -> Option<(Vec<usize>, usize)> {
        // Pay with the least flexible sources first. Among equally flexible
        // cities, preserve unused specials for a later action this turn.
        let mut priority: Vec<_> = (0..self.lands.len())
            .filter(|&i| !self.lands[i].1)
            .collect();
        priority.sort_by_key(|&i| {
            (
                cost(self.lands[i].0).chars().count(),
                !self.site_exhausted(i),
            )
        });
        let mut slots = vec![None; self.lands.len()];
        let mut gold = 0;
        for color in fee.chars().filter(|c| !c.is_ascii_digit()) {
            if !self.assign(
                color,
                &priority,
                &mut slots,
                &mut vec![false; self.lands.len()],
            ) {
                gold += 1
            }
        }
        let mut used = slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.map(|_| i))
            .collect::<Vec<_>>();
        let mut available = priority.into_iter().filter(|&i| slots[i].is_none());
        for _ in 0..fee.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(0) {
            if spend_first && gold < self.wealth {
                gold += 1;
                continue;
            }
            if let Some(i) = available.next() {
                used.push(i)
            } else {
                gold += 1
            }
        }
        (gold <= self.wealth).then_some((used, gold))
    }
    pub fn payment(&self, c: Card) -> Option<(Vec<usize>, usize)> {
        if land(c) {
            Some((vec![], 0))
        } else {
            self.plan(self.fee(c))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Mulligan,
    Main,
    Attack,
    Block,
    React,
    Assign,
    Second,
    Discard,
}
use Phase::*;
#[derive(Clone)]
pub struct Choice(
    pub Card,
    pub usize,
    pub usize,
    pub String,
    pub i32,
    pub(crate) Option<usize>,
);

impl Choice {
    // An activation can pick a city independently of how much wealth is paid.
    pub fn city_target(&self) -> Option<usize> {
        self.5
    }
}
/// UI and offline balance runs make the same decision from the same legal moves.
pub fn recommended(moves: &[Choice]) -> Option<usize> {
    moves
        .iter()
        .enumerate()
        .max_by_key(|(_, m)| m.4)
        .map(|(k, _)| k)
}

pub fn mulligan(hand: &[Card]) -> Vec<usize> {
    let mut lands = 0;
    hand.iter()
        .enumerate()
        .filter_map(|(k, &c)| {
            let replace = if land(c) {
                lands += 1;
                lands > 3
            } else {
                cost(c).starts_with(['2', '3'])
            };
            replace.then_some(k)
        })
        .collect()
}

#[derive(Clone)]
pub struct Duel {
    pub p: [Player; 2],
    pub active: usize,
    pub actor: usize,
    pub turn: usize,
    pub phase: Phase,
    pub winner: Option<usize>,
    pub log: Vec<String>,
    pub stack: Vec<(usize, Card, usize)>,
    /// Actual combat contacts on this step, after instants and before losses.
    /// Each row holds source, receiver (0 for direct), and aim (0 for a
    /// blocker striking on its own). Early contacts precede normal ones.
    pub strikes: Vec<[usize; 3]>,
    pub(crate) first_strikes: usize,
    pub(crate) splits: Vec<combat::Split>,
    pub(crate) damage_step: DamageStep,
    /// One action's observations for the human player. An empty hand means the
    /// opponent had no cards when the ability resolved.
    pub revealed: Option<(Card, Vec<Card>)>,
    /// [ability source, drawn card]. Never expose the computer's draws.
    pub ability_draws: Vec<[Card; 2]>,
    pub swaps: Vec<usize>,
    pub reason: String,
    return_to: Phase,
    seed: u32,
    next: usize,
    passed: bool,
    /// Old saves replay completed actions under the rules that produced them.
    pub(crate) rules_version: u8,
}
impl Duel {
    fn random(&mut self) -> usize {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x as usize
    }
    fn shuffle(&mut self, i: usize) {
        for n in (1..self.p[i].pile.len()).rev() {
            let j = self.random() % (n + 1);
            self.p[i].pile.swap(n, j);
        }
    }
    pub fn new(f: usize, enemy: usize, seed: u32, cards: Vec<Card>) -> Self {
        let mut g = Self {
            p: Default::default(),
            active: 0,
            actor: 0,
            turn: 0,
            phase: Mulligan,
            winner: None,
            log: vec![],
            stack: vec![],
            strikes: vec![],
            first_strikes: 0,
            splits: vec![],
            damage_step: DamageStep::Single,
            revealed: None,
            ability_draws: vec![],
            swaps: vec![],
            reason: String::new(),
            return_to: Main,
            seed: seed.max(1),
            next: 1,
            passed: false,
            rules_version: RULES_VERSION,
        };
        g.active = g.random() % 2;
        g.p[0].pile = cards;
        let (enemy, opponent) = preset(enemy);
        g.p[1].pile = opponent;
        for (i, faction) in [f, enemy].into_iter().enumerate() {
            g.p[i].faction = faction;
            g.p[i].life = 20;
            // A seed should reproduce a deal regardless of editor or file order.
            g.p[i].pile.sort_unstable();
            g.shuffle(i);
            for _ in 0..6 {
                g.draw(i, None);
            }
        }
        g
    }
    fn note(&mut self, i: usize, msg: impl std::fmt::Display) {
        self.log.push(format!(
            "{} · {}",
            if i == 0 { "我方" } else { "对方" },
            msg
        ));
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }
    /// Authority is the only victory condition. An empty library costs
    /// progressively more authority each time a draw cannot be fulfilled.
    fn lose_authority(&mut self, i: usize, n: i32) {
        if self.winner.is_some() || n <= 0 {
            return;
        }
        self.p[i].life = (self.p[i].life - n).max(0);
        if self.p[i].life == 0 {
            self.winner = Some(1 - i);
            self.reason = format!("{}统治力归零", if i == 0 { "我方" } else { "对方" });
            self.note(i, "统治力归零，政权瓦解");
        }
    }
    fn recover_authority(&mut self, i: usize, n: i32) {
        if self.winner.is_none() {
            self.p[i].life += n;
        }
    }
    fn draw(&mut self, i: usize, source: Option<Card>) {
        if self.winner.is_some() {
            return;
        }
        if let Some(c) = self.p[i].pile.pop() {
            self.p[i].hand.push(c);
            if let Some(source) = source {
                if i == 0 {
                    self.ability_draws.push([source, c]);
                    self.note(i, format!("{source}抽到《{c}》"));
                } else {
                    self.note(i, format!("{source}抽了 1 张牌"));
                }
            }
        } else {
            self.p[i].fatigue += 1;
            let cost = self.p[i].fatigue;
            self.note(
                i,
                format!(
                    "{} · 牌库已空，失去 {cost} 点统治力",
                    source.unwrap_or("抽牌")
                ),
            );
            self.lose_authority(i, cost);
        }
    }
    fn swap(&mut self, i: usize, mut picks: Vec<usize>) {
        picks.sort_unstable();
        let old: Vec<_> = picks
            .into_iter()
            .rev()
            .map(|k| self.p[i].hand.remove(k))
            .collect();
        for _ in &old {
            self.draw(i, None);
        }
        self.p[i].pile.extend(old);
        self.shuffle(i);
    }
    fn grow(&mut self, i: usize, n: i32) {
        let p = &mut self.p[i];
        if i != self.active || p.org == 0 {
            return;
        }
        let add = n.min(2 - p.growth).min(8 - p.org);
        if add == 0 {
            return;
        }
        p.growth += add;
        self.add_influence(i, add);
    }
    // A +1 skill pays its own cost independently of the passive growth limit.
    fn add_influence(&mut self, i: usize, add: i32) {
        let p = &mut self.p[i];
        p.org += add;
        let reward = !p.rewarded && p.org >= 2;
        let f = p.faction;
        let value = p.org;
        p.rewarded |= reward;
        self.note(i, format!("{}影响力升至 {value}", ORGS[f]));
        if reward {
            match FACTIONS[f] {
                "直系" | "新桂系" => self.spawn(i, "学员", false),
                "江浙商帮" | "立宪派" => self.draw(i, Some(ORGS[f])),
                "革命派" => self.spawn(i, "民兵", false),
                "皖系" => self.spawn(i, "警卫", false),
                "奉系" | "救粤军" => self.spawn(i, "工兵", false),
                "滇系" => self.p[i].wealth += 2,
                "旧桂系" => self.recover_authority(i, 2),
                "学界" => self.pair(i, "学生"),
                _ => unreachable!(),
            }
        }
    }
    fn pair(&mut self, i: usize, c: Card) {
        self.spawn(i, c, false);
        self.spawn(i, c, false);
    }
    fn spawn(&mut self, i: usize, c: Card, temporary: bool) {
        self.deploy(i, c, temporary, token(c));
    }
    fn deploy(&mut self, i: usize, c: Card, temporary: bool, generated: bool) {
        let relief = self.p[i].pending == Some("驰援") && army(c) && !generated;
        if relief {
            self.p[i].pending = None;
            self.note(i, format!("驰援 · {c}获得迅捷与铁蹄"));
        }
        let mut unit = Unit {
            id: self.next,
            card: c,
            breakthrough: relief,
            temporary,
            generated,
            ..Unit::default()
        };
        unit.fresh = !unit.innate_haste();
        if temporary || relief {
            unit.grant_haste();
        }
        self.p[i].units.push(unit);
        self.next += 1;
        if c == "筑路工程师" {
            self.p[i].wealth += 1;
            self.note(i, "筑路工程师获得 1 枚财富");
        }
        let colleges = self.p[i].count("广西大学");
        if colleges > 0 && legend(c) {
            self.p[i].wealth += colleges;
            self.note(i, format!("广西大学 · {c}登场，获得 {colleges} 枚财富"));
        }
        if match FACTIONS[self.p[i].faction] {
            "直系" => !generated && army(c),
            "新桂系" => legend(c),
            "革命派" => c == "革命军",
            "奉系" => matches!(c, "奉军步兵" | "装甲车队" | "张作霖" | "张宗昌"),
            "滇系" => !generated && army(c) && stats(c).0 >= 3,
            _ => false,
        } {
            self.grow(i, 1);
        }
    }
    fn pay(&mut self, i: usize, fee: Card) {
        let plan = self.p[i].plan(fee).unwrap();
        self.pay_plan(i, plan);
    }
    fn pay_plan(&mut self, i: usize, (lands, gold): (Vec<usize>, usize)) {
        for k in lands {
            self.p[i].lands[k].1 = true
        }
        self.spend_gold(i, gold);
    }
    fn spend_gold(&mut self, i: usize, gold: usize) {
        self.p[i].wealth -= gold;
        if i == self.active && gold > 0 && !self.p[i].spent_wealth {
            self.p[i].spent_wealth = true;
            for _ in 0..self.p[i].count("大生纱厂") {
                self.draw(i, Some("大生纱厂"));
            }
        }
        if self.p[i].faction == 1 {
            self.grow(i, gold as i32);
        }
    }
    fn begin(&mut self) {
        self.turn += 1;
        self.actor = self.active;
        self.phase = Main;
        let i = self.active;
        self.note(i, format!("第 {} 回合", self.turn));
        let p = &mut self.p[i];
        p.org_used = false;
        p.placed = false;
        p.governed = false;
        p.sites_used = 0;
        p.used_sites_this_turn = 0;
        p.commanded = false;
        p.attacked = false;
        p.growth = 0;
        p.used_abilities.clear();
        p.spent_wealth = false;
        p.policy = false;
        p.facility = false;
        p.event_played = false;
        for l in &mut p.lands {
            l.1 = false
        }
        for u in &mut p.units {
            u.tapped = false;
            u.fresh = false
        }
        if self.turn != 1 && !self.p[i].skip {
            self.draw(i, None);
        }
        self.p[i].skip = false;
        if self.winner.is_some() {
            return;
        }
        if FACTIONS[self.p[i].faction] == "立宪派" && self.p[i].org >= 4 {
            self.recover_authority(i, 1)
        }
        let grants = self.p[i].count("临时拨款");
        self.p[i].assets.retain(|&c| c != "临时拨款");
        for _ in 0..grants {
            self.p[i].discard("临时拨款");
            self.draw(i, Some("临时拨款"));
        }
        if self.winner.is_some() {
            return;
        }
        self.p[i].wealth += self.p[i].count("钱庄");
        self.recover_authority(i, self.p[i].count("临时约法") as i32);
        if self.p[i].has("溥仪") {
            if self.p[i].has("警卫") {
                self.p[i].wealth += 2;
                self.note(i, "溥仪 · 清室优待，获得 2 枚财富");
            } else {
                self.spawn(i, "警卫", false);
                self.note(i, "溥仪 · 清室优待，警卫登场");
            }
        }
        for _ in 0..self.p[i].count("全民动员") {
            self.spawn(i, "民兵", true)
        }
        if self.winner.is_none() {
            self.development(i);
        }
    }
    /// Would ending the active player's turn now trigger 保境安民?
    pub fn peace_bonus(&self) -> bool {
        let p = &self.p[self.active];
        self.rules_version >= 9
            && self.phase != Discard
            && p.sites_used == 2
            && !p.attacked
            && p.has("陈炯明")
    }
    fn end(&mut self) {
        let i = self.active;
        // Draw before enforcing the hand limit. The final discard calls
        // end() again, but it must not trigger a second reward.
        if self.peace_bonus() {
            self.note(i, "陈炯明 · 保境安民，发动两座城市且未进攻");
            self.draw(i, Some("陈炯明"));
            if self.winner.is_some() {
                return;
            }
        }
        if self.p[i].hand.len() > 7 {
            self.return_to = Discard;
            self.phase = Discard;
            return;
        }
        if !self.p[i].attacked && self.p[i].has("徐世昌") {
            self.recover_authority(i, 2);
            self.p[i].wealth += 1;
            self.note(i, "徐世昌 · 偃武修文，恢复 2 点统治力，获得 1 枚财富");
        }
        for p in &mut self.p {
            p.pending = None;
            p.units.retain(|u| !u.temporary);
            for u in &mut p.units {
                u.granted_haste = false;
                u.sortie = false;
                u.safe = false;
                u.boost = 0;
                u.breakthrough = false;
                u.joint = false;
                u.flanking = false;
                u.guard(0);
                u.damage = 0;
                u.attack = 0;
                u.blocked = false;
            }
        }
        self.active = 1 - self.active;
        self.begin();
    }

    fn target(&self, id: usize) -> Option<usize> {
        (0..2).find(|&i| self.p[i].unit(id).is_some())
    }
    fn instant(&mut self, i: usize, c: Card, id: usize) {
        let Some(t) = self.target(id) else {
            self.note(i, format!("{c}失去目标"));
            return;
        };
        let u = self.p[t].get(id).unwrap();
        let name = u.card;
        if t != i && u.safe {
            self.note(i, format!("目标受保护，{c}失效"));
            return;
        }
        match c {
            "穿插突击" => {
                u.boost += 2;
                u.breakthrough = true
            }
            "严明军纪" => u.safe = true,
            "撤军" => self.recall_unit(t, id),
            _ => unreachable!(),
        }
        self.note(i, format!("{c} → {name}"));
    }

    fn build(&mut self, i: usize, c: Card) {
        self.p[i].assets.push(c);
        self.p[i].facility = true;
        if self.p[i].has("张謇") {
            self.draw(i, Some("张謇"));
        }
        if c == "兵工厂" {
            self.p[i].wealth += 1;
        }
        if matches!(FACTIONS[self.p[i].faction], "奉系" | "救粤军") {
            self.grow(i, 1)
        }
    }
    fn enact(&mut self, i: usize, c: Card) {
        self.p[i].assets.push(c);
        let first = !self.p[i].policy;
        self.p[i].policy = true;
        let f = FACTIONS[self.p[i].faction];
        if self.p[i].has("孙文") || matches!(f, "皖系" | "立宪派" | "旧桂系") {
            self.grow(i, 1)
        }
        match c {
            "临时拨款" => self.p[i].wealth += 1,
            "教育章程" => self.draw(i, Some(c)),
            "乡团公约" => self.spawn(i, "民团", false),
            _ => {}
        }
        if self.p[i].has("梁启超") {
            self.recover_authority(i, 2)
        }
        if first {
            if self.p[i].has("段祺瑞") {
                self.p[i].wealth += 1
            }
            if f == "皖系" && self.p[i].org >= 4 {
                self.draw(i, Some("安福俱乐部"))
            }
            if self.p[i].has("宋教仁") {
                self.draw(i, Some("宋教仁"));
                if !self.p[i].hand.is_empty() && self.winner.is_none() {
                    self.return_to = self.phase;
                    self.phase = Discard;
                }
            }
        }
    }
    fn after_event(&mut self, i: usize) {
        if self.p[i].pending == Some("联署") {
            self.p[i].pending = None;
            self.pair(i, "学生");
            self.note(i, "联署 · 2 名学生登场");
        }
        if FACTIONS[self.p[i].faction] == "学界" {
            self.grow(i, 1);
            if !self.p[i].event_played {
                if self.p[i].has("胡适") {
                    self.draw(i, Some("胡适"));
                }
                if self.p[i].has("蔡元培") {
                    self.spawn(i, "学生", false)
                }
                if self.p[i].org >= 4 {
                    self.draw(i, Some("北京大学"))
                }
            }
        }
        if !self.p[i].event_played {
            if self.p[1 - i].has("戴笠") {
                self.p[1 - i].wealth += 1;
                self.note(1 - i, "戴笠 · 情报网，获得 1 枚财富");
            }
            for _ in 0..self.p[i].count("商务印书馆") {
                self.spawn(i, "学生", false);
            }
        }
        self.p[i].event_played = true;
        self.p[i].events_played += 1;
    }

    fn play(&mut self, k: usize, id: usize, extra: bool) {
        let i = self.actor;
        let c = self.p[i].hand.remove(k);
        self.note(i, format!("打出{c}"));
        if land(c) {
            self.p[i].placed = true;
            let tapped = multicolor(c) && !self.p[i].has("林徽因");
            self.p[i].lands.push((c, tapped));
            if FACTIONS[self.p[i].faction] == "旧桂系" {
                self.grow(i, 1)
            }
            return;
        }
        let fee = if extra {
            self.note(i, "支付增援费用");
            alternative(c).unwrap().fee
        } else {
            self.p[i].fee(c)
        };
        self.pay(i, fee);
        if self.winner.is_none() {
            self.resolve(i, c, id, extra);
        }
    }
    fn resolve(&mut self, i: usize, c: Card, id: usize, extra: bool) {
        if stats(c).0 > 0 {
            self.spawn(i, c, false);
        }
        match c {
            "孙文" => self.overseas(i),
            "黄兴" => {
                for _ in 0..2 {
                    self.spawn(i, "民兵", false);
                    self.p[i].units.last_mut().unwrap().grant_haste();
                }
                self.note(i, "黄兴召集了 2 支迅捷民兵");
            }
            "报社记者" | "戴笠" => {
                if i == 0 {
                    let hand = self.p[1].hand.clone();
                    let summary = if hand.is_empty() {
                        "对方没有手牌".to_owned()
                    } else {
                        format!("对方手牌 · {}", hand.join("、"))
                    };
                    self.note(i, format!("第 {} 回合 · {c} · {summary}", self.turn));
                    self.revealed = Some((c, hand));
                } else {
                    self.note(i, format!("{c}查看了我方手牌"));
                }
                if c == "报社记者" {
                    self.draw(i, Some(c));
                }
            }
            c if ORGS.contains(&c) => {
                self.p[i].org = 1;
                self.p[i].rewarded = false;
                self.p[i].org_used = false;
                self.p[i].growth = 0;
            }
            c if facility(c) => self.build(i, c),
            c if policy(c) => self.enact(i, c),
            "张作霖" => self.build(i, "兵工厂"),
            "唐继尧" => {
                self.spawn(i, "民兵", false);
                self.p[i].units.last_mut().unwrap().grant_haste();
            }
            "陆荣廷" => self.pair(i, "民团"),
            c if legend(c) => self.arrival(i, c),
            "公开讲演" => {
                self.pair(i, "学生");
                self.draw(i, Some(c))
            }
            "号外" => self.draw(i, Some(c)),
            "街头募捐" => {
                self.p[i].wealth += 1;
                self.spawn(i, "学生", false)
            }
            "侨界联络" => {
                self.p[i].diplomacy = true;
                self.overseas(i);
                self.recover_authority(i, 1);
                if self.p[i].plan_name() == "海外筹款" {
                    self.draw(i, Some("海外筹款"));
                }
            }
            "护国运动" => {
                let extra = if let Some(j) = self.p[1 - i].assets.iter().position(|&a| policy(a)) {
                    let removed = self.p[1 - i].assets.remove(j);
                    self.p[1 - i].discard(removed);
                    1
                } else {
                    0
                };
                for _ in 0..2 + extra {
                    self.spawn(i, "护国军", false)
                }
            }
            "招商募股" => {
                self.p[i].wealth += 2;
                self.draw(i, Some(c));
            }
            "撤军" | "严明军纪" | "穿插突击" => {
                if self.phase == React || c == "撤军" {
                    if self.phase != React {
                        self.return_to = self.phase;
                        self.phase = React;
                    }
                    self.stack.push((i, c, id));
                    self.actor = 1 - i;
                    self.passed = false
                } else {
                    self.instant(i, c, id);
                }
            }
            _ => {}
        }
        self.campaign(i, c, extra);
        if event(c) {
            self.after_event(i)
        }
    }
    fn deal_damage_step(&mut self) {
        let i = self.active;
        let j = 1 - i;
        let mut hit = 0;
        let mut political = 0;
        let mut plunder = [0; 2];
        let mut casualties = vec![];
        let mut losses = vec![];
        if self.damage_step != DamageStep::Single && !self.splits.is_empty() {
            self.note(
                i,
                if self.damage_step == DamageStep::First {
                    "先攻伤害"
                } else {
                    "普通伤害"
                },
            );
        }
        for split in std::mem::take(&mut self.splits) {
            let u = self.p[i].unit(split.attacker).unwrap();
            let mut report = Vec::new();
            let mut dealt = split.direct;
            for &(id, amount) in &split.guards {
                let v = self.p[j].unit(id).unwrap();
                let counter = self.damage_step.power(&self.p[j], v);
                if amount == 0 && counter == 0 {
                    continue;
                }
                self.strikes.push(if split.power == 0 {
                    [id, u.id, 0]
                } else {
                    [u.id, id, u.attack]
                });
                if self.rules_version >= 11 && v.plunders() && !self.prevents_damage(u) {
                    plunder[j] += counter;
                }
                if amount > 0 && self.prevents_damage(v) {
                    report.push(format!("{}#{} 防止 {} 点伤害", v.card, id, amount));
                    continue;
                }
                dealt += amount;
                if split.guards.len() > 1 || self.damage_step != DamageStep::Single {
                    report.push(format!("{}#{} 受 {} 点", v.card, id, amount));
                }
                if amount >= v.health() {
                    casualties.push((j, v.id));
                } else if amount > 0 {
                    losses.push((j, v.id, amount));
                }
            }
            if self.rules_version >= 11 && u.plunders() {
                plunder[i] += dealt;
            }
            if split.direct > 0 {
                self.strikes.push([u.id, 0, u.attack]);
            }
            if u.attack == 1 {
                hit += split.direct
            } else {
                political += split.direct
            }
            if split.trample && split.direct > 0 && u.blocked {
                report.push(format!(
                    "铁蹄 · {}受 {} 点",
                    if u.attack == 1 { "政权" } else { "组织" },
                    split.direct
                ));
            }
            if split.counter > 0 && self.prevents_damage(u) {
                report.push(format!("防止 {} 点反击伤害", split.counter));
            } else {
                if split.counter >= u.health() {
                    casualties.push((i, u.id));
                } else if split.counter > 0 {
                    losses.push((i, u.id, split.counter));
                }
                if !report.is_empty() {
                    report.push(format!("反击 {} 点", split.counter));
                }
            }
            if !report.is_empty() {
                self.note(i, format!("{}#{} · {}", u.card, u.id, report.join("，")));
            }
        }
        // The gains and losses are simultaneous. A plundering blocker can
        // save its government even when the blocker itself falls.
        for (owner, amount) in plunder.into_iter().enumerate() {
            if amount > 0 {
                self.recover_authority(owner, amount);
                self.note(owner, format!("掠夺 · 恢复 {amount} 点统治力"));
            }
        }
        self.lose_authority(j, hit);
        if political > 0 {
            self.weaken(j, political);
        }
        if self.damage_step == DamageStep::Single || hit > 0 || political > 0 {
            self.note(
                i,
                format!("造成 {hit} 点政权伤害，削减 {political} 点影响力"),
            );
        }
        for (owner, id, dmg) in losses {
            self.p[owner].get(id).unwrap().damage += dmg;
        }
        for (owner, id) in casualties {
            let card = self.p[owner].unit(id).unwrap().card;
            self.p[owner].units.retain(|u| u.id != id);
            if card == "黄兴" || card == "蔡锷" {
                let unit = if card == "黄兴" {
                    "民兵"
                } else {
                    "护国军"
                };
                self.spawn(owner, unit, false);
                self.note(owner, format!("{card} · 遗志，{unit}登场"));
            }
            if card == "孙文" && self.p[owner].plan("2").is_some() {
                self.pay(owner, "2");
                self.p[owner].hand.push(card);
                self.note(owner, "孙文发动屡败屡起，回到手牌");
            } else {
                self.note(owner, format!("{card}离场"))
            }
        }
    }

    fn combat(&mut self) {
        self.deal_damage_step();
        if self.damage_step == DamageStep::First {
            self.first_strikes = self.strikes.len();
            if self.winner.is_none() {
                // Rebuild assignments for survivors without unlocking blocks.
                self.damage_step = DamageStep::Normal;
                if self.pause_for_assignment() {
                    return;
                }
                self.deal_damage_step();
            }
        }
        self.damage_step = DamageStep::Single;
        for p in &mut self.p {
            for u in &mut p.units {
                u.attack = 0;
                u.rallied = false;
                u.blocked = false;
                u.guarding = 0;
            }
        }
        self.phase = Second;
        self.actor = self.active;
    }

    fn pass(&mut self) {
        if !self.passed {
            self.passed = true;
            self.actor = 1 - self.actor;
            return;
        }
        self.passed = false;
        self.actor = self.active;
        if let Some((i, c, t)) = self.stack.pop() {
            self.instant(i, c, t);
        }
        if self.stack.is_empty() {
            if self.return_to == Block {
                self.begin_damage()
            } else {
                self.phase = self.return_to
            }
        }
    }

    pub fn apply(&mut self, m: &Choice) {
        self.strikes.clear();
        self.first_strikes = 0;
        self.revealed = None;
        self.ability_draws.clear();
        let i = self.actor;
        let j = 1 - i;
        let Choice(action, a, b, ..) = *m;
        match action {
            "swap" => {
                if self.swaps.contains(&a) {
                    self.swaps.retain(|x| *x != a)
                } else {
                    self.swaps.push(a)
                }
            }
            "keep" => {
                self.swap(0, self.swaps.clone());
                self.swaps.clear();
                self.swap(1, mulligan(&self.p[1].hand));
                self.begin()
            }
            "play" | "reinforce" => self.play(a, b, action == "reinforce"),
            "prepare" => self.prepare(a),
            "route" => self.choose_route(a),
            "site" | "govern" => self.execute_order(action == "site", a, b, &m.3),
            "command" => self.command(a, b),
            "influence" => self.use_influence(a, b),
            "activate" | "suppress" => self.activate(m),
            "discard" => {
                let lost = self.p[i].hand.remove(a);
                self.p[i].discard(lost);
                if self.return_to == Discard {
                    self.end()
                } else {
                    self.phase = self.return_to
                }
            }
            "money" => {
                self.p[i].get(a).unwrap().tapped = true;
                self.p[i].wealth += 1;
                self.note(i, "上海商人筹得 1 枚财富")
            }
            "skill" => {
                self.p[i].skill = true;
                self.note(i, &m.3);
                let p = &mut self.p[i];
                match FACTIONS[p.faction] {
                    "直系" => {
                        for u in p
                            .units
                            .iter_mut()
                            .filter(|u| u.tapped && army(u.card))
                            .take(2)
                        {
                            u.tapped = false
                        }
                    }
                    "江浙商帮" => {
                        p.wealth += 2;
                        p.skip = true
                    }
                    "革命派" => {
                        let c = p.assets.remove(a);
                        p.hand.push(c);
                        p.wealth += 1
                    }
                    "皖系" => {
                        let policy = p.discarded_policies.remove(b);
                        let cost = p.hand.remove(a);
                        p.discard(cost);
                        p.hand.push(policy);
                        self.grow(i, 1);
                    }
                    "奉系" => {
                        p.assets.remove(a);
                        self.spawn(i, "新编旅", false)
                    }
                    "滇系" => p.pending = Some("驰援"),
                    "旧桂系" => self.pair(i, "民团"),
                    "立宪派" => {
                        let policy = self.p[b].assets.remove(a);
                        self.p[b].hand.push(policy);
                        self.grow(i, 1);
                    }
                    "学界" => p.pending = Some("联署"),
                    "新桂系" => p.pending = Some("分进合击"),
                    "救粤军" => {
                        p.lands[a].1 = false;
                        if p.spent(a) {
                            self.draw(i, Some("市政改良"));
                        }
                    }
                    _ => unreachable!(),
                }
            }
            "combat" => self.phase = Attack,
            "aim" => self.p[i].assign_attack(a, b),
            "charge" => {
                self.p[i].commanded = false;
                self.p[i].attacked = self.p[i].units.iter().any(|u| u.attack > 0);
                if !self.p[i].attacked {
                    if self.p[i].pending == Some("分进合击") {
                        self.p[i].pending = None;
                    }
                    self.phase = Second;
                    return;
                }
                for u in self.p[i].units.iter_mut().filter(|u| u.attack > 0) {
                    u.tapped = !u.vigilant();
                }
                self.note(i, "发起进攻");
                self.attack_triggers(i);
                self.actor = j;
                self.phase = Block;
            }
            "guard" => self.p[i].get(a).unwrap().guard(b),
            "defend" => self.declare_blocks(),
            "take" => self.adjust_damage(a, b, -1),
            "assign" => self.adjust_damage(a, b, 1),
            "suggest" => self.recommend_damage(),
            "damage" => self.combat(),
            "pass" => self.pass(),
            "end" => self.end(),
            _ => unreachable!(),
        }
    }

    fn skills(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let i = self.actor;
        let p = &self.p[i];
        match FACTIONS[p.faction] {
            "直系" if p.units.iter().any(|u| u.tapped && army(u.card)) => add(
                "skill",
                0,
                0,
                "整军".into(),
                if self.phase == Second { 40 } else { -1 },
            ),
            "江浙商帮" => add(
                "skill",
                0,
                0,
                "拆借".into(),
                if p.org > 0 || (p.lands.len() >= 2 && p.hand.contains(&"上海总商会")) {
                    65
                } else {
                    -1
                },
            ),
            "革命派" => {
                for (k, &c) in p.assets.iter().enumerate().filter(|(_, c)| policy(c)) {
                    add(
                        "skill",
                        k,
                        0,
                        format!("改组 · {c}"),
                        if c == "教育章程" {
                            35
                        } else if p.has("孙文") {
                            14
                        } else {
                            -1
                        },
                    )
                }
            }
            "皖系" => {
                for (b, &c) in p.discarded_policies.iter().enumerate() {
                    if p.discarded_policies[..b].contains(&c) {
                        continue;
                    }
                    for (a, &lost) in p.hand.iter().enumerate() {
                        if p.hand[..a].contains(&lost) {
                            continue;
                        }
                        let spare = (land(lost) && p.lands.len() >= 4)
                            || (ORGS.contains(&lost) && p.org > 0);
                        // Do not disclose the computer's hand in the legal move labels.
                        let label = if i == 0 {
                            format!("弃《{lost}》取回《{c}》")
                        } else {
                            format!("组阁 · 取回《{c}》")
                        };
                        add(
                            "skill",
                            a,
                            b,
                            label,
                            if spare {
                                64
                            } else if p.org >= 6 {
                                12
                            } else {
                                -1
                            },
                        )
                    }
                }
            }
            "奉系" => {
                for (k, &c) in p.assets.iter().enumerate() {
                    if facility(c) {
                        add(
                            "skill",
                            k,
                            0,
                            format!("扩军 · 牺牲{c}"),
                            if p.keep_factory(c) {
                                -1
                            } else if c == "兵工厂" {
                                31
                            } else {
                                9
                            },
                        )
                    }
                }
            }
            "滇系" => {
                let ready = p
                    .hand
                    .iter()
                    .any(|&c| army(c) && stats(c).0 >= 3 && p.payment(c).is_some());
                add(
                    "skill",
                    0,
                    0,
                    "驰援".into(),
                    if ready && self.phase == Main { 78 } else { -1 },
                )
            }
            "旧桂系" => add(
                "skill",
                0,
                0,
                "联防".into(),
                if self.turn >= 3 { 55 } else { -1 },
            ),
            "立宪派" => {
                for (owner, side) in self.p.iter().enumerate() {
                    for (k, &c) in side.assets.iter().enumerate() {
                        if policy(c) {
                            let label = format!(
                                "复议 · 收回{}《{c}》",
                                if i == owner { "己方" } else { "敌方" }
                            );
                            let score = if i != owner {
                                40
                            } else if c == "教育章程" || p.org >= 6 {
                                10
                            } else {
                                -1
                            };
                            add("skill", k, owner, label, score)
                        }
                    }
                }
            }
            "学界" => {
                let ready = p.hand.iter().any(|&c| event(c) && p.payment(c).is_some());
                add("skill", 0, 0, "联署".into(), if ready { 75 } else { -1 })
            }
            "新桂系" if self.phase == Main => {
                let ready = p
                    .units
                    .iter()
                    .filter(|u| u.can_attack(self.rules_version, p.org) && army(u.card))
                    .count();
                if ready >= 2 {
                    add(
                        "skill",
                        0,
                        0,
                        "分进合击 · 合攻的军队力量 +1，获得铁蹄".into(),
                        if ready >= 3 || self.p[1 - i].life <= 9 {
                            23
                        } else {
                            2
                        },
                    );
                }
            }
            "救粤军" => {
                for (k, &(city, tapped)) in p.lands.iter().enumerate() {
                    if !tapped {
                        continue;
                    }
                    let draw = p.spent(k);
                    let bonus = if draw { "，抽 1 张牌" } else { "" };
                    let score = if draw && !p.pile.is_empty() { 55 } else { -1 };
                    add(
                        "skill",
                        k,
                        0,
                        format!("市政改良 · 重置《{city}》{bonus}"),
                        score,
                    );
                }
            }
            _ => {}
        }
    }

    pub fn choices(&self) -> Vec<Choice> {
        let mut out = vec![];
        if self.winner.is_some() {
            return out;
        }
        let i = self.actor;
        let p = &self.p[i];
        let e = &self.p[1 - i];
        let mut add =
            |kind, a, b, label: String, score| out.push(Choice(kind, a, b, label, score, None));
        match self.phase {
            Mulligan => {
                for k in 0..p.hand.len() {
                    add("swap", k, 0, "换牌".into(), -1)
                }
                add(
                    "keep",
                    0,
                    0,
                    format!(
                        "{}开局",
                        if self.swaps.is_empty() {
                            "保留手牌 · "
                        } else {
                            "换牌 · "
                        }
                    ),
                    1,
                );
            }
            Discard => {
                for (k, &c) in p.hand.iter().enumerate() {
                    let score = if land(c) && p.lands.len() >= 5 || ORGS.contains(&c) && p.org > 0 {
                        20
                    } else {
                        1
                    };
                    add("discard", k, 0, "弃置".into(), score);
                }
            }
            Attack => {
                let incoming: i32 = e
                    .units
                    .iter()
                    .filter(|u| !u.tapped && (self.rules_version < 12 || !u.defender(e.org)))
                    .map(|u| u.total_damage(e.power(u)))
                    .sum();
                let danger = incoming >= p.life;
                let pressure: i32 = p
                    .units
                    .iter()
                    .filter(|u| u.attack == 2)
                    .map(|u| u.total_damage(p.power(u)))
                    .sum();
                let threat = e.org >= 6 && e.org - pressure >= 5;
                let attack: i32 = p
                    .units
                    .iter()
                    .filter(|u| u.can_attack(self.rules_version, p.org))
                    .map(|u| u.total_damage(p.power(u)))
                    .sum();
                let flank = p.pending == Some("分进合击");
                let rally_target = if flank {
                    p.units
                        .iter()
                        .find(|u| u.attack != 0 && army(u.card))
                        .map(|u| u.attack)
                } else {
                    None
                };
                for u in p
                    .units
                    .iter()
                    .filter(|u| u.can_attack(self.rules_version, p.org))
                {
                    if u.attack != 0 {
                        add("aim", u.id, 0, "取消进攻".into(), -1);
                        continue;
                    }
                    let power = p.power_for(u, true, false);
                    let blocked = e.stops_without_loss(u, power, u.airborne(self.rules_version));
                    let join = flank && army(u.card);
                    let hold = !join
                        && (u.card == "上海商人"
                            || (!u.vigilant() && (danger || self.needs_air_cover(u)))
                            || blocked);
                    let score = if hold && !threat && attack < e.life {
                        0
                    } else {
                        10 + power
                    };
                    add("aim", u.id, 1, "攻击政权".into(), score);
                    if e.org > 0 {
                        add(
                            "aim",
                            u.id,
                            2,
                            "攻击组织".into(),
                            if join && rally_target == Some(2)
                                || threat
                                    && attack < e.life + 2
                                    && !(join && rally_target == Some(1))
                            {
                                40 + power
                            } else {
                                0
                            },
                        );
                    }
                }
                add(
                    "charge",
                    0,
                    0,
                    if p.units.iter().any(|u| u.attack != 0) {
                        "确认进攻"
                    } else if self.peace_bonus() {
                        "跳过进攻 · 保境安民"
                    } else {
                        "跳过进攻"
                    }
                    .into(),
                    1,
                )
            }
            Block => self.offer_blocks(&mut add),
            Assign => self.offer_damage(&mut add),
            Main | Second | React => {
                let main = self.phase != React;
                for (k, &c) in p.hand.iter().enumerate() {
                    if land(c) {
                        if main && !p.placed {
                            let new_color = cost(c).chars().any(|color| {
                                !p.lands.iter().any(|l| cost(l.0).contains(color))
                                    && p.hand.iter().any(|&h| !land(h) && cost(h).contains(color))
                            });
                            add(
                                "play",
                                k,
                                0,
                                "部署地牌".into(),
                                100 + if new_color { 20 } else { 0 }
                                    + if cost(c).chars().count() == 1 { 3 } else { 0 },
                            );
                        }
                        continue;
                    }
                    if main {
                        self.offer_alternative(k, c, &mut add);
                    }
                    if p.payment(c).is_none() {
                        continue;
                    }
                    match c {
                        "穿插突击" if !main => {
                            for u in p.units.iter().filter(|u| u.attack != 0) {
                                let score = if u.blocked { 20 + p.power(u) } else { 10 };
                                add("play", k, u.id, format!("铁蹄 · {}", u.card), score)
                            }
                        }
                        "严明军纪" if !main => {
                            for u in p.units.iter().filter(|u| !u.safe) {
                                add(
                                    "play",
                                    k,
                                    u.id,
                                    format!("保护 · {}", u.card),
                                    self.protection_score(u),
                                )
                            }
                        }
                        "穿插突击" | "严明军纪" => {}
                        "撤军" => {
                            for u in e.units.iter().chain(&p.units) {
                                let foe = e.unit(u.id).is_some();
                                if foe && u.safe {
                                    continue;
                                }
                                let score = if !foe {
                                    -1
                                } else if u.attack > 0 {
                                    30 + e.power(u)
                                } else if self.phase == Main && !u.tapped {
                                    5 + e.power(u)
                                } else {
                                    -1
                                };
                                add("play", k, u.id, format!("撤回 · {}", u.card), score);
                            }
                        }
                        _ if main => {
                            if (ORGS.contains(&c) && p.org > 0)
                                || (matches!(c, "张宗昌" | "西原借款") && p.life <= 2)
                            {
                                continue;
                            }
                            let score = if ORGS.contains(&c) {
                                85
                            } else if (p.pending == Some("驰援") && army(c))
                                || (p.pending == Some("联署") && event(c))
                            {
                                70 + stats(c).0
                            } else if let Some(priority) = p.campaign_priority(c, self.phase) {
                                priority
                            } else if stats(c).0 > 0 {
                                35 + stats(c).0
                            } else {
                                25
                            };
                            add("play", k, 0, "打出".into(), score)
                        }
                        _ => {}
                    }
                }
                if main {
                    for u in p
                        .units
                        .iter()
                        .filter(|u| u.card == "上海商人" && !u.tapped && !u.fresh)
                    {
                        add("money", u.id, 0, "横置筹款".into(), 79)
                    }
                    self.strategy_choices(&mut add);
                    self.command_choices(&mut add);
                    self.activation_choices(&mut out);
                    let mut add = |kind, a, b, label: String, score| {
                        out.push(Choice(kind, a, b, label, score, None))
                    };
                    if !p.skill {
                        self.skills(&mut add);
                    }
                    if self.phase == Main {
                        add("combat", 0, 0, "部署进攻".into(), 1)
                    }
                    let end = if !self.peace_bonus() {
                        "结束回合".into()
                    } else if p.pile.is_empty() {
                        format!("结束回合 · 空库失去 {} 统治力", p.fatigue + 1)
                    } else {
                        "结束回合 · 抽 1 张".into()
                    };
                    add("end", 0, 0, end, 0);
                    // Append actions so existing replay indices stay valid.
                    self.influence_choices(&mut add);
                } else {
                    add(
                        "pass",
                        0,
                        0,
                        if self.stack.is_empty() {
                            "确认战斗"
                        } else {
                            "让其结算"
                        }
                        .into(),
                        1,
                    )
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    mod campaigns;
    mod combat;
    mod development;
    mod influence;
    mod keywords;
    mod leaders;
    mod new_guangxi;
    mod notables;
    mod yue;
    use super::*;

    fn scenario(f: usize, hand: Vec<Card>) -> Duel {
        let mut g = Duel::new(f, 0, 132, starter(f));
        g.phase = Main;
        g.active = 0;
        g.actor = 0;
        g.p[0].hand = hand;
        g.p[0].wealth = 20;
        g
    }
    fn act(g: &mut Duel, kind: Card, a: usize, b: usize) {
        let choice = g
            .choices()
            .into_iter()
            .find(|m| m.0 == kind && m.1 == a && m.2 == b)
            .unwrap_or_else(|| panic!("illegal {kind} {a} {b}"));
        g.apply(&choice);
    }
    #[test]
    fn flexible_sites_enter_tapped_and_can_cover_overlapping_colours() {
        let mut g = scenario(7, vec!["兰州", "南宁", "梁启超"]);
        g.p[0].wealth = 0;
        act(&mut g, "play", 0, 0);
        assert!(g.p[0].lands[0].1);
        assert!(!g.choices().iter().any(|m| m.0 == "play"));
        act(&mut g, "end", 0, 0);
        act(&mut g, "end", 0, 0);
        assert!(!g.p[0].lands[0].1);
        act(&mut g, "play", 0, 0);
        assert_eq!(g.p[0].payment("梁启超"), None);
        g.p[0].lands[1].1 = false;
        g.p[0].lands.push(("烟台", true));
        g.p[0].lands.push(("信阳", false));
        act(&mut g, "play", 0, 0);
        assert!(g.p[0].has("梁启超"));
        assert!(g.p[0].lands.iter().all(|(_, tap)| *tap));
    }
    #[test]
    fn cabinet_trades_a_hand_card_for_an_expired_policy_once() {
        let mut g = scenario(3, vec!["临时拨款", "安福俱乐部", "卫戍营"]);
        assert!(!g.choices().iter().any(|m| m.0 == "skill"));
        act(&mut g, "play", 0, 0);
        act(&mut g, "end", 0, 0);
        act(&mut g, "end", 0, 0);
        assert!(!g.p[0].assets.contains(&"临时拨款"));
        act(&mut g, "play", 0, 0);
        let size = g.p[0].hand.len();
        act(&mut g, "skill", 0, 0);
        assert_eq!(g.p[0].hand.len(), size);
        assert_eq!(g.p[0].hand.last(), Some(&"临时拨款"));
        assert_eq!(g.p[0].org, 2);
        assert!(g.p[0].has("警卫"));
        assert!(!g.choices().iter().any(|m| m.0 == "skill"));
    }
    #[test]
    fn mobilization_consumes_only_the_chosen_facility() {
        let mut g = scenario(4, vec!["张作霖", "教育章程", "钱庄"]);
        for _ in 0..3 {
            act(&mut g, "play", 0, 0)
        }
        assert!(!g.choices().iter().any(|m| m.0 == "skill" && m.1 == 1));
        act(&mut g, "skill", 0, 0);
        assert!(g.p[0].has("新编旅"));
        assert_eq!(g.p[0].assets, ["教育章程", "钱庄"]);
        assert!(!g.choices().iter().any(|m| m.0 == "skill"));
    }
    #[test]
    fn relief_grants_only_the_next_army_haste_and_overflow_damage() {
        let mut g = scenario(5, vec!["地方民团", "滇军劲旅", "山地炮队"]);
        act(&mut g, "skill", 0, 0);
        for _ in 0..3 {
            act(&mut g, "play", 0, 0)
        }
        let units = &g.p[0].units;
        assert!(units[0].fresh && !units[1].fresh && units[2].fresh);
        assert!(!g.p[0].breaks_through(&units[2]));
        let id = units[1].id;
        g.spawn(1, "民兵", false);
        let defender = g.p[1].units[0].id;
        act(&mut g, "combat", 0, 0);
        act(&mut g, "aim", id, 1);
        act(&mut g, "charge", 0, 0);
        act(&mut g, "guard", defender, id);
        act(&mut g, "defend", 0, 0);
        act(&mut g, "pass", 0, 0);
        act(&mut g, "pass", 0, 0);
        act(&mut g, "damage", 0, 0);
        assert_eq!(g.p[1].life, 17);
    }
    #[test]
    fn militia_can_defend_and_the_council_rewards_land_and_policy() {
        let mut g = scenario(6, vec!["地方议会", "南宁", "乡团公约"]);
        act(&mut g, "skill", 0, 0);
        assert_eq!(g.p[0].units.len(), 2);
        for _ in 0..3 {
            act(&mut g, "play", 0, 0)
        }
        assert_eq!((g.p[0].org, g.p[0].life), (3, 22));
        g.p[0].org = 4;
        let id = g.p[0].units[0].id;
        g.spawn(1, "北洋步兵", false);
        let attacker = g.p[1].units[0].id;
        act(&mut g, "end", 0, 0);
        act(&mut g, "combat", 0, 0);
        act(&mut g, "aim", attacker, 1);
        act(&mut g, "charge", 0, 0);
        act(&mut g, "guard", id, attacker);
        assert_eq!(g.p[0].power(&g.p[0].units[0]), 2);
    }
    #[test]
    fn reconsideration_returns_a_policy_to_its_owner_not_a_facility() {
        let mut g = scenario(7, vec!["国会"]);
        act(&mut g, "play", 0, 0);
        g.p[1].assets = vec!["兵工厂", "全民动员"];
        assert_eq!(g.choices().iter().filter(|m| m.0 == "skill").count(), 1);
        act(&mut g, "skill", 1, 1);
        assert_eq!(g.p[1].assets, ["兵工厂"]);
        assert_eq!(g.p[1].hand.last(), Some(&"全民动员"));
        assert_eq!(g.p[0].org, 2);
        assert_eq!(g.p[0].hand.len(), 1);
    }
    #[test]
    fn petition_waits_for_one_event_and_expires_at_end_of_turn() {
        let mut g = scenario(8, vec!["北京大学", "蔡元培", "号外", "号外"]);
        act(&mut g, "skill", 0, 0);
        for _ in 0..3 {
            act(&mut g, "play", 0, 0)
        }
        let students = |g: &Duel| g.p[0].units.iter().filter(|u| u.card == "学生").count();
        assert_eq!(students(&g), 5);
        act(&mut g, "play", 0, 0);
        assert_eq!(students(&g), 5);
        assert_eq!(g.p[0].org, 3);
        let mut expired = scenario(8, vec!["号外"]);
        act(&mut expired, "skill", 0, 0);
        act(&mut expired, "end", 0, 0);
        act(&mut expired, "end", 0, 0);
        act(&mut expired, "play", 0, 0);
        assert_eq!(students(&expired), 0);
    }
    fn play_reporter(g: &mut Duel, owner: usize) {
        g.phase = Main;
        g.active = owner;
        g.actor = owner;
        g.p[owner].hand = vec!["报社记者"];
        g.p[owner].wealth = 3;
        let play = g.choices().into_iter().find(|m| m.0 == "play").unwrap();
        g.apply(&play);
    }

    #[test]
    fn reporter_shows_every_copy_and_draws_one_even_against_an_empty_hand() {
        for hand in [vec!["侦骑", "侦骑", "撤军"], vec![]] {
            let mut g = Duel::new(1, 0, 4, starter(1));
            g.p[1].hand = hand.clone();
            g.p[0].pile = vec!["重庆", "上海商人"];
            play_reporter(&mut g, 0);
            assert_eq!(g.revealed, Some(("报社记者", hand.clone())));
            assert_eq!(g.p[1].hand, hand);
            assert_eq!(g.p[0].hand, ["上海商人"]);
            assert_eq!(g.p[0].pile, ["重庆"]);
            assert_eq!(g.ability_draws, [["报社记者", "上海商人"]]);
            let end = g.choices().into_iter().find(|m| m.0 == "end").unwrap();
            g.apply(&end);
            assert!(g.revealed.is_none());
            assert!(g.ability_draws.is_empty());
        }
    }

    #[test]
    fn reporter_and_chamber_draws_are_attributed_separately() {
        let mut g = Duel::new(1, 0, 4, starter(1));
        g.p[0].org = 1;
        g.p[0].pile = vec!["上海商人", "钱庄"];
        play_reporter(&mut g, 0);
        assert_eq!(g.p[0].hand, ["钱庄", "上海商人"]);
        assert_eq!(
            g.ability_draws,
            [["上海总商会", "钱庄"], ["报社记者", "上海商人"]]
        );
    }

    #[test]
    fn opposing_reporter_does_not_reveal_the_computers_cards() {
        let mut g = Duel::new(0, 1, 4, starter(0));
        g.p[1].pile = vec!["护商队"];
        play_reporter(&mut g, 1);
        assert_eq!(g.p[1].hand, ["护商队"]);
        assert!(g.revealed.is_none());
        assert!(g.ability_draws.is_empty());
        assert!(!g.log.join("").contains("护商队"));
    }

    #[test]
    fn payment_preview_matches_a_discounted_purchase_with_wealth() {
        let mut g = Duel::new(1, 0, 4, starter(1));
        g.active = 0;
        g.phase = Main;
        let p = &mut g.p[0];
        p.hand = vec!["钱庄", "钱庄"];
        p.org = 4;
        p.wealth = 1;
        p.lands = vec![("重庆", true), ("信阳", false)];
        let preview = p.payment("钱庄").unwrap();
        assert_eq!(preview, (vec![1], 1));
        let purchase = g.choices().into_iter().find(|m| m.0 == "play").unwrap();
        g.apply(&purchase);
        assert!(g.p[0].lands[1].1);
        assert_eq!(g.p[0].wealth, 0);
        assert_eq!(g.p[0].payment("钱庄"), None);
    }

    #[test]
    fn all_starters_are_legal() {
        for deck in DECKS.into_iter().chain(VARIANTS.iter().map(|v| v.list)) {
            let report = crate::deck::check(deck).unwrap();
            assert!(!report.contains("地无法"), "{report}");
        }
    }

    #[test]
    fn every_starter_pair_can_finish_without_illegal_moves() {
        let mut wins = [0; FACTIONS.len()];
        for a in 0..PRESETS {
            for e in 0..PRESETS {
                for seed in 1..=20 {
                    let (f, cards) = preset(a);
                    let mut g = Duel::new(f, e, seed * 7919, cards);
                    for _ in 0..2500 {
                        if g.winner.is_some() {
                            break;
                        }
                        let m = g.choices().into_iter().max_by_key(|m| m.4).unwrap();
                        g.apply(&m);
                    }
                    assert!(g.winner.is_some(), "stalled {a} {e} {seed} {:?}", g.phase);
                    wins[g.p[g.winner.unwrap()].faction] += 1;
                }
            }
        }
        println!("Wins by faction {wins:?}");
    }
    #[test]
    fn intervention_can_save_an_attacker_from_recall() {
        let mut g = Duel::new(0, 1, 99, starter(0));
        g.active = 0;
        g.actor = 1;
        g.phase = React;
        g.return_to = Block;
        g.spawn(0, "北洋步兵", false);
        g.p[0].units[0].attack = 1;
        g.p[1].hand = vec!["撤军"];
        g.p[0].hand = vec!["严明军纪"];
        for p in &mut g.p {
            p.wealth = 2
        }
        for key in ["play", "play", "pass", "pass", "pass", "pass"] {
            let m = g.choices().into_iter().find(|m| m.0 == key).unwrap();
            g.apply(&m);
        }
        assert_eq!(g.p[1].life, 18);
        assert_eq!(g.p[0].units.len(), 1);
    }
    #[test]
    fn maximum_influence_is_a_resource_and_does_not_win_at_upkeep() {
        let mut g = Duel::new(1, 0, 4, starter(1));
        g.active = 0;
        g.p[0].org = 6;
        g.grow(0, 3);
        assert_eq!(g.p[0].org, 8);
        assert_eq!(g.winner, None);
        g.begin();
        assert_eq!(g.winner, None);
        assert_eq!(g.p[0].org, 8);
        assert!(g.choices().iter().any(|m| m.0 == "influence" && m.1 == 2));
    }
}
