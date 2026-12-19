//! Public development paths and locations. The same rules provide the card text,
//! disabled reasons, legal targets and effects to both human and AI players.
use super::*;
use Effect::*;
use Gate::*;
use Price::*;

pub(crate) const CHOOSE_AT: usize = 3;
pub(crate) const GOVERN_AT: usize = 5;

#[derive(Clone, Copy)]
enum Gate {
    Always,
    Lands(usize),
    Influence(i32),
    Have(Card),
    HasLaw,
    PublicSupport,
    HasWorks,
    HasArmy,
    HasHero,
    HasToken,
    HasColor,
    AtWar,
    Peace,
    Fewer,
    LowHand,
    Injured,
    Rich,
    PassedLaw,
    Published,
    UsedCity,
    Minority,
    Fortified,
}
#[derive(Clone, Copy)]
enum Price {
    Free,
    Funds(Card),
    Coins(usize),
    Authority(i32),
    DiscardOne,
    Enlist,
    Scrap,
}
#[derive(Clone, Copy, PartialEq)]
enum Effect {
    Gold(usize),
    Life(i32),
    Grow,
    Draw(usize),
    Troops(Card, usize),
    Raid,
    Recover,
    Oppose,
    Forge,
    Academy,
    Surge,
    Drill(i32),
    Haste,
    Ready,
    Pin,
    Rally,
    Escort,
    Expedition,
    Relay,
    Workshop,
    Arsenal,
    Petition,
    Levy,
    Tithe,
    Canvass,
    Remit,
    Overseas,
    Transit,
    Debate,
    Mandate,
    Teach,
    Headline,
}
#[derive(Clone, Copy)]
pub(crate) struct Order {
    pub title: Card,
    gate: Gate,
    price: Price,
    effect: Effect,
}

#[derive(Clone, Copy)]
pub(crate) struct Route {
    pub name: Card,
    pub art: Card,
    opening: Effect,
    pub order: Order,
}
impl Route {
    pub fn reward(self) -> String {
        self.opening.text()
    }
}
const fn order(title: Card, gate: Gate, price: Price, effect: Effect) -> Order {
    Order {
        title,
        gate,
        price,
        effect,
    }
}
const fn path(name: Card, art: Card, opening: Effect, order: Order) -> Route {
    Route {
        name,
        art,
        opening,
        order,
    }
}

// Each commitment supplies an immediate change of position. Its second tier
// stays available once per own turn, but competes for cards, time or funds.
pub(crate) fn routes(f: usize) -> [Route; 3] {
    match FACTIONS[f] {
        "直系" => [
            path(
                "精兵强军",
                "北洋步兵",
                Troops("学员", 1),
                order("协同突击", HasArmy, Free, Surge),
            ),
            path(
                "控制中央",
                "北京",
                Mandate,
                order("委任", Influence(1), Funds("2"), Academy),
            ),
            path(
                "联省结盟",
                "天津",
                Transit,
                order("客军", HasColor, Funds("3"), Troops("警卫", 1)),
            ),
        ],
        "江浙商帮" => [
            path(
                "金融资本",
                "上海",
                Gold(2),
                order("放款", Rich, Coins(1), Draw(1)),
            ),
            path(
                "实业救国",
                "张謇",
                Arsenal,
                order("设厂", Always, Funds("2"), Workshop),
            ),
            path(
                "商会自治",
                "上海总商会",
                Troops("民团", 1),
                order("商团", Influence(1), Coins(1), Troops("民团", 1)),
            ),
        ],
        "革命派" => [
            path(
                "武装起义",
                "黄兴",
                Troops("民兵", 2),
                order("举旗", Always, Authority(1), Troops("护国军", 1)),
            ),
            path(
                "议会政治",
                "宋教仁",
                Levy,
                order("议案", HasLaw, Free, Canvass),
            ),
            path(
                "海外筹款",
                "泉州",
                Overseas,
                order("侨汇", Always, DiscardOne, Remit),
            ),
        ],
        "皖系" => [
            path(
                "督军政治",
                "参战军",
                Troops("学员", 1),
                order("戒严", HasArmy, Funds("1"), Pin),
            ),
            path(
                "借款扩军",
                "天津",
                Gold(1),
                order("借饷", Fewer, Authority(2), Troops("警卫", 1)),
            ),
            path(
                "国会运作",
                "安福俱乐部",
                Draw(1),
                order("旧案重提", Always, Funds("2"), Recover),
            ),
        ],
        "奉系" => [
            path(
                "重工业建设",
                "奉天",
                Arsenal,
                order("实业兴省", Fortified, Coins(1), Grow),
            ),
            path(
                "大规模扩军",
                "张宗昌",
                Forge,
                order("转产", Always, Scrap, Troops("新编旅", 1)),
            ),
            path(
                "东北自治",
                "秦皇岛",
                Mandate,
                order("固守关外", Peace, Free, Canvass),
            ),
        ],
        "滇系" => [
            path(
                "护国战争",
                "蔡锷",
                Life(2),
                order("出师", AtWar, Funds("2"), Troops("护国军", 1)),
            ),
            path(
                "军校建设",
                "昆明",
                Gold(1),
                order("讲武", AtWar, Funds("3"), Teach),
            ),
            path(
                "西南联盟",
                "蒙自",
                Transit,
                order("联运", HasColor, Funds("1"), Relay),
            ),
        ],
        "旧桂系" => [
            path(
                "地方割据",
                "柳州",
                Gold(1),
                order("征粮", Have("民团"), Enlist, Tithe),
            ),
            path(
                "民团防御",
                "桂林",
                Troops("民团", 2),
                order("结寨", Peace, Free, Escort),
            ),
            path(
                "跨省扩张",
                "南宁",
                Troops("民团", 1),
                order("出桂", HasToken, Free, Rally),
            ),
        ],
        "立宪派" => [
            path(
                "君主立宪",
                "康有为",
                Troops("民兵", 1),
                order("上书", HasLaw, Funds("2"), Canvass),
            ),
            path(
                "责任内阁",
                "国会",
                Tithe,
                order("质询", HasLaw, Funds("1"), Debate),
            ),
            path(
                "地方自治",
                "杭州",
                Troops("警卫", 1),
                order("地方议事", Peace, Free, Teach),
            ),
        ],
        "学界" => [
            path(
                "教育救国",
                "蔡元培",
                Draw(1),
                order("开课", Have("学生"), Enlist, Teach),
            ),
            path(
                "舆论动员",
                "报社记者",
                Tithe,
                order("社论", Published, Funds("2"), Headline),
            ),
            path(
                "学生运动",
                "北京大学",
                Troops("学生", 1),
                order("上街", Have("学生"), Funds("1"), Rally),
            ),
        ],
        "救粤军" => [
            path(
                "县政自治",
                "陈炯明",
                Mandate,
                order("联县议事", UsedCity, Funds("2"), Teach),
            ),
            path(
                "兴办省营",
                "海珠桥",
                Forge,
                order("筹办实业", HasWorks, Funds("2"), Levy),
            ),
            path(
                "铁军先遣",
                "第四军",
                Troops("警卫", 1),
                order("前线增援", HasArmy, Funds("1"), Surge),
            ),
        ],
        "新桂系" => [
            path(
                "两广统一",
                "白崇禧",
                Transit,
                order("两广联防", HasColor, Funds("1"), Relay),
            ),
            path(
                "桂省建设",
                "广西大学",
                Mandate,
                order("延揽人才", HasHero, Funds("2"), Teach),
            ),
            path(
                "北伐先锋",
                "第七军",
                Troops("民兵", 1),
                order("接防", AtWar, Funds("2"), Troops("警卫", 1)),
            ),
        ],
        _ => unreachable!(),
    }
}

// A site has one special use per game. It still produces its printed colours
// after that use. These are locations, so the ability follows the name even
// when a player changes the distribution of colours in the deck editor.
pub(crate) fn site(c: Card) -> Order {
    match c {
        "北京" => order("联名呈请", PublicSupport, Free, Grow),
        "西安" => order("城门换防", Always, Free, Ready),
        "保定" => order("军校点名", Always, Free, Academy),
        "太原" => order("招募晋军", Lands(4), Free, Troops("警卫", 1)),
        "长沙" => order("长沙光复", Always, Authority(1), Raid),
        "佛山" => order("武馆操练", Always, Free, Haste),
        "柳州" => order("柳江乡约", Peace, Free, Escort),
        "曲阜" => order("孔庙讲经", HasLaw, Free, Draw(1)),
        "襄阳" => order("古城固守", Fewer, Free, Troops("警卫", 1)),
        "杭州" => order("西湖休养", Always, Free, Life(2)),

        "本溪" => order("铁厂轧钢", Always, Free, Surge),
        "福州" => order("马尾造船", HasColor, Free, Forge),
        "威海" => order("炮台封锁", HasArmy, Free, Pin),
        "秦皇岛" => order("扼守山海关", Fewer, Free, Pin),
        "唐山" => order("机厂调车", AtWar, Free, Ready),
        "郑州" => order("铁路运兵", HasArmy, Free, Troops("民兵", 1)),
        "九江" => order("江上水操", HasColor, Free, Drill(2)),
        "昆明" => order("讲武授衔", HasArmy, Free, Troops("学员", 1)),
        "东莞" => order("虎门岸防", Minority, Free, Oppose),
        "奉天" => order("兵工扩产", HasWorks, Free, Troops("新编旅", 1)),

        "上海" => order("外滩押汇", Always, Authority(1), Gold(2)),
        "重庆" => order("山城转运", Always, DiscardOne, Tithe),
        "烟台" => order("海口封港", Rich, Free, Pin),
        "镇江" => order("运河漕运", Lands(4), Free, Draw(1)),
        "宁波" => order("钱庄汇兑", HasColor, Free, Gold(2)),
        "宜昌" => order("川江集散", LowHand, Free, Draw(1)),
        "汕头" => order("商埠交涉", HasHero, Free, Oppose),
        "泉州" => order("南洋侨款", HasHero, Free, Gold(2)),
        "南通" => order("创办报刊", PublicSupport, Free, Draw(1)),
        "成都" => order("华西游学", Always, Free, Troops("学生", 1)),
        "青岛" => order("栈桥卸货", Always, Free, Gold(1)),
        "厦门" => order("海岛义演", Always, Enlist, Tithe),

        "扬州" => order("两淮盐税", Influence(2), Free, Gold(2)),
        "湖州" => order("水乡缫丝", Always, Enlist, Gold(2)),
        "苏州" => order("虎丘会市", Rich, Free, Draw(1)),
        "无锡" => order("纱厂开工", Always, Free, Troops("工兵", 1)),
        "信阳" => order("毛尖春茶", Injured, Free, Life(4)),
        "嘉兴" => order("南湖行船", AtWar, Free, Gold(2)),
        "绍兴" => order("东湖修志", Always, Free, Recover),
        "梧州" => order("山口设防", Injured, Free, Escort),
        "贵阳" => order("山货圩市", HasToken, Free, Gold(2)),
        "桂林" => order("乡勇团练", Always, Free, Troops("民团", 1)),
        "大理" => order("三塔安民", HasHero, Free, Life(4)),
        "玉溪" => order("丰年积谷", Peace, Free, Gold(2)),

        "开封" => order("典当周转", Always, DiscardOne, Gold(3)),
        "哈尔滨" => order("跨境借款", Always, Authority(2), Gold(3)),
        "芜湖" => order("米市调粮", Fewer, Free, Gold(2)),
        "安庆" => order("江城议和", Peace, Free, Life(3)),
        "合肥" => order("逍遥津伏击", Fewer, Free, Drill(3)),
        "蚌埠" => order("淮河截运", AtWar, Free, Oppose),
        "抚顺" => order("煤矿开采", HasWorks, Free, Gold(2)),
        "鞍山" => order("铁厂炼钢", Lands(3), Free, Forge),

        "广州" => order("长堤集资", HasLaw, Free, Tithe),
        "武汉" => order("武昌首义", HasArmy, Free, Raid),
        "南京" => order("下关议事", PassedLaw, Free, Petition),
        "济南" => order("泺口抢渡", HasToken, Free, Rally),
        "大连" => order("港口购械", Always, Coins(1), Troops("警卫", 1)),
        "满洲里" => order("边城远运", HasWorks, Free, Expedition),
        "蒙自" => order("滇越驰援", Lands(4), Free, Expedition),
        "南宁" => order("邕江联防", HasToken, Free, Troops("民团", 2)),
        "江门" => order("侨乡行商", Rich, Free, Tithe),
        "兰州" => order("铁桥调停", Peace, Free, Oppose),
        "天津" => order("车站调度", Always, Coins(1), Draw(2)),
        "南昌" => order("书坊付梓", Published, Free, Troops("学生", 2)),
        _ => unreachable!("missing ability for {c}"),
    }
}

impl Gate {
    fn text(self) -> String {
        match self {
            Always => return String::new(),
            Lands(n) => return format!("至少有 {n} 座城市"),
            Have(c) => return format!("有《{c}》"),
            Influence(n) => return format!("影响力至少 {n} 点"),
            HasLaw => "有政策",
            PublicSupport => "有政策或学生",
            HasWorks => "有设施",
            HasArmy => "有军队",
            HasHero => "有传奇人物",
            HasToken => "有衍生单位",
            HasColor => "有多色地",
            AtWar => "本回合已进攻",
            Peace => "跳过进攻后",
            Fewer => "单位少于对方",
            LowHand => "手牌不超过 2 张",
            Injured => "统治力不超过 12",
            Rich => "有至少 2 枚财富",
            PassedLaw => "本回合已打出政策",
            Published => "本回合已结算事件",
            UsedCity => "本回合已发动城市能力",
            Minority => "己方影响力低于对方",
            Fortified => "跳过进攻后，有兵工厂且影响力至少 4 点",
        }
        .into()
    }

    fn met(self, g: &Duel) -> bool {
        let p = &g.p[g.actor];
        let e = &g.p[1 - g.actor];
        let peaceful = g.phase == Second && !p.attacked;
        match self {
            Always => true,
            Lands(n) => p.lands.len() >= n,
            Have(c) => p.has(c),
            Influence(n) => p.org >= n,
            PublicSupport => p.has("学生") || HasLaw.met(g),
            HasLaw => p.assets.iter().any(|&c| policy(c)),
            HasWorks => p.assets.iter().any(|&c| facility(c)),
            HasArmy => p.units.iter().any(|u| army(u.card)),
            HasHero => p.units.iter().any(|u| legend(u.card)),
            HasToken => p.units.iter().any(|u| u.generated),
            HasColor => p.lands.iter().any(|&(c, _)| cost(c).chars().count() > 1),
            AtWar => p.attacked,
            Peace => peaceful,
            Fewer => p.units.len() < e.units.len(),
            LowHand => p.hand.len() <= 2,
            Injured => p.life <= 12,
            Rich => p.wealth >= 2,
            PassedLaw => p.policy,
            Published => p.event_played,
            UsedCity => p.sites_used > 0,
            Minority => p.org < e.org,
            Fortified => peaceful && p.org >= 4 && p.assets.contains(&"兵工厂"),
        }
    }
}

impl Price {
    fn text(self) -> String {
        match self {
            Free => String::new(),
            Funds(n) => format!("支付 {n} 点通用费用"),
            Coins(n) => format!("花费 {n} 枚财富"),
            Authority(n) => format!("失去 {n} 统治力（须留 1 点）"),
            DiscardOne => "弃 1 张手牌".to_owned(),
            Enlist => "横置 1 个可行动的己方单位".to_owned(),
            Scrap => "牺牲 1 座设施".to_owned(),
        }
    }
}

impl Effect {
    fn text(self) -> String {
        match self {
            Gold(n) => return format!("获得 {n} 枚财富"),
            Life(n) => return format!("恢复 {n} 统治力"),
            Draw(n) => return format!("抽 {n} 张牌"),
            Troops(name, n) => {
                let (a, h) = stats(name);
                let unit = if matches!(name, "学生" | "学员" | "工兵") { "名" } else { "支" };
                return format!("生成 {n} {unit} {a}/{h} {name}");
            }
            Drill(n) => return format!("一支可进攻军队本回合力量 +{n}"),
            Grow => "己方组织影响力 +1",
            Raid => "生成一支 1/1 临时迅捷民兵",
            Recover => "从弃牌堆取回最近一张政策",
            Oppose => "对方组织影响力 −1",
            Forge => "获得 1 枚财富并生成一名 1/1 工兵",
            Academy => "生成一名 1/1 学员。若有保定军校，其影响力 +1",
            Surge => "一支可进攻军队本回合力量 +1 并获得铁蹄",
            Haste => "一支未横置的新军队获得迅捷",
            Ready => "重置一个己方已横置单位",
            Pin => "横置一个未横置的敌方单位",
            Rally => "所有可进攻的己方衍生单位本回合力量 +1",
            Escort => "恢复 1 统治力并生成一支 1/1 民团",
            Expedition => "一支未横置的新军队获得迅捷，本回合获得铁蹄",
            Relay => "一支未横置的新军队获得迅捷，本回合力量 +1 并获得铁蹄",
            Arsenal => "建造一座兵工厂，获得其登场的 1 枚财富，并生成一名 1/1 工兵",
            Workshop => "建造一座兵工厂，触发其登场效果",
            Petition => "己方组织影响力 +1，恢复 1 统治力",
            Levy => "获得 1 枚财富并生成一支 2/2 警卫",
            Tithe => "获得 1 枚财富并抽 1 张牌",
            Canvass => "生成一支 1/1 民兵。若有己方组织，其影响力 +1",
            Transit => "从牌库顶向下寻找第一张多色地，加入手牌。未找到则获得 1 枚财富",
            Mandate => "从牌库顶向下寻找第一张本派组织，加入手牌。场上或手中已有组织、或未找到时，改获 2 枚财富",
            Teach => "抽 1 张牌。若有己方组织，其影响力 +1",
            Headline => "生成一名 1/1 学生。对方组织影响力 −1，若无组织则对方统治力 −1",
            Debate => "对方组织影响力 −1，己方组织影响力 +1",
            Remit => "获得 1 枚财富并抽 2 张牌",
            Overseas => "获得 1 枚财富。从牌库顶起找一张《侨界联络》加入手牌。本局打出《侨界联络》时额外抽 1 张牌",
        }
        .into()
    }
}

impl Order {
    fn before_combat(self) -> bool {
        matches!(
            self.effect,
            Haste | Surge | Drill(_) | Rally | Expedition | Relay | Raid | Pin
        )
    }

    // Keep a city's requirements ahead of the tap cost on the printed card.
    // The shorter version is also used in the deck editor and route list.
    pub fn text(self) -> String {
        self.description(false)
    }

    pub fn city_rule(self) -> String {
        self.description(true)
    }

    fn description(self, tap_city: bool) -> String {
        let mut clauses = Vec::new();
        if self.before_combat() {
            clauses.push("第一主阶段".to_owned());
        }
        if !matches!(self.gate, Always) {
            let gate = self.gate.text();
            clauses.push(if tap_city && !matches!(self.gate, Peace) {
                format!("若{gate}")
            } else {
                gate
            });
        }
        if tap_city {
            clauses.push("横置此地".to_owned());
        }
        if !matches!(self.price, Free) {
            clauses.push(self.price.text());
        }
        clauses.push(self.effect.text());
        clauses.join("，")
    }

    // A target is either a cost (a card, an asset or a volunteer) or the
    // recipient of the effect. No order asks for both at once.
    fn targets(self, g: &Duel, mut emit: impl FnMut(usize, Card, i32)) {
        let p = &g.p[g.actor];
        let enemy = &g.p[1 - g.actor];
        match self.price {
            Enlist => {
                // A defender can still volunteer to pay an order's tap cost.
                for u in p.units.iter().filter(|u| !u.tapped && !u.fresh) {
                    emit(u.id, u.card, 3 - p.power(u));
                }
                return;
            }
            DiscardOne => {
                for (k, &c) in p.hand.iter().enumerate() {
                    let spare = (land(c) && p.lands.len() >= 5) || (ORGS.contains(&c) && p.org > 0);
                    emit(
                        k,
                        c,
                        if spare {
                            20
                        } else if land(c) && p.lands.len() < 4 {
                            -70
                        } else {
                            -22
                        },
                    );
                }
                return;
            }
            Scrap => {
                for (k, &c) in p.assets.iter().enumerate().filter(|(_, c)| facility(c)) {
                    emit(
                        k,
                        c,
                        if p.keep_factory(c) {
                            -90
                        } else if c == "钱庄" {
                            -5
                        } else {
                            0
                        },
                    );
                }
                return;
            }
            _ => {}
        }
        match self.effect {
            Pin => {
                // Only opposing instants lose their target to Protection.
                for u in enemy
                    .units
                    .iter()
                    .filter(|v| !v.tapped && (g.rules_version >= 10 || !v.safe))
                {
                    emit(u.id, u.card, enemy.power(u));
                }
            }
            Ready | Haste | Expedition | Relay | Surge | Drill(_) => {
                for u in &p.units {
                    if match self.effect {
                        Ready => u.tapped,
                        Haste | Expedition | Relay => army(u.card) && u.fresh && !u.tapped,
                        _ => army(u.card) && u.can_attack(g.rules_version, p.org),
                    } {
                        // Haste can target a defender, but cannot let it attack.
                        let bonus = if g.rules_version >= 12
                            && u.defender(p.org)
                            && matches!(self.effect, Haste | Expedition | Relay)
                        {
                            -100
                        } else {
                            p.power(u)
                        };
                        emit(u.id, u.card, bonus)
                    }
                }
            }
            _ => emit(0, "", 0),
        }
    }

    fn blocked(self, g: &Duel) -> Option<String> {
        let p = &g.p[g.actor];
        if !self.gate.met(g) {
            return Some(format!("需要满足条件 · {}", self.gate.text()));
        }
        let missing = match self.price {
            Funds(fee) => p.plan(fee).is_none(),
            Coins(n) => p.wealth < n,
            Authority(n) => p.life <= n,
            _ => false,
        };
        if missing {
            return Some(format!("费用不足 · {}", self.price.text()));
        }
        if self.before_combat() && g.phase != Main {
            return Some("仅限进攻前的第一主阶段".into());
        }
        let reason = match self.effect {
            Grow | Petition | Debate if p.org == 0 => "尚未建立组织",
            Grow | Petition if p.org >= 8 => "影响力已满",
            Grow | Petition if p.growth >= 2 => "本回合组织已增长 2 点",
            Recover if p.discarded_policies.is_empty() => "弃牌堆没有政策",
            Oppose | Debate if g.p[1 - g.actor].org == 0 => "对方没有组织",
            Rally
                if !p
                    .units
                    .iter()
                    .any(|u| u.generated && u.can_attack(g.rules_version, p.org)) =>
            {
                "没有可进攻的衍生单位"
            }
            _ => "",
        };
        if !reason.is_empty() {
            return Some(reason.into());
        }
        let mut count = 0;
        self.targets(g, |_, _, _| count += 1);
        if count != 0 {
            return None;
        }
        Some(
            match self.price {
                DiscardOne => "没有手牌可弃",
                Enlist => "没有可以主动横置的单位",
                Scrap => "没有可牺牲的设施",
                _ => match self.effect {
                    Pin => "没有可横置的敌方单位",
                    Ready => "没有已横置的己方单位",
                    Haste | Expedition | Relay => "没有未横置的新军队",
                    _ => "没有可以进攻的军队",
                },
            }
            .into(),
        )
    }
}

impl Player {
    pub(super) fn controls_city(&self, city: Card) -> bool {
        self.lands.iter().any(|&(name, _)| name == city)
    }

    pub fn site_limit(&self) -> u8 {
        if self.has("陈炯明") { 2 } else { 1 }
    }
    pub fn spent(&self, k: usize) -> bool {
        self.spent_sites & (1 << k) != 0
    }
    pub fn autonomous(&self, k: usize) -> bool {
        self.autonomous_sites & (1 << k) != 0
    }
    pub fn site_exhausted(&self, k: usize) -> bool {
        if self.autonomous(k) {
            self.used_sites_this_turn & (1 << k) != 0
        } else {
            self.spent(k)
        }
    }
    pub fn plan_name(&self) -> Card {
        self.route.map_or("", |k| routes(self.faction)[k].name)
    }
    /// Use exactly the payment plan that executing the chosen route will use.
    pub(crate) fn route_payment(&self) -> Option<(Vec<usize>, usize)> {
        match routes(self.faction)[self.route?].order.price {
            Funds(fee) => self.plan(fee),
            Coins(n) if self.wealth >= n => Some((vec![], n)),
            _ => None,
        }
    }
    pub(super) fn builds_influence(&self) -> bool {
        matches!(
            self.plan_name(),
            "控制中央"
                | "商会自治"
                | "议会政治"
                | "国会运作"
                | "重工业建设"
                | "东北自治"
                | "民团防御"
                | "君主立宪"
                | "地方自治"
                | "教育救国"
                | "县政自治"
                | "桂省建设"
        )
    }
}

impl Duel {
    pub(super) fn check_main(&self, i: usize) -> Option<String> {
        if self.winner.is_some() {
            return Some("本局已经结束".into());
        }
        if self.actor != i || self.active != i || !matches!(self.phase, Main | Second) {
            return Some("仅限己方主阶段".into());
        }
        None
    }

    pub fn site_block(&self, i: usize, k: usize) -> Option<String> {
        let p = &self.p[i];
        if p.site_exhausted(k) {
            return Some(if p.autonomous(k) {
                "自治城市本回合已发动，下个己方回合可再用".into()
            } else {
                "此地的能力本局已用，仍能正常产色".into()
            });
        }
        if let Some(s) = self.check_main(i) {
            return Some(s);
        }
        if p.sites_used >= p.site_limit() {
            return Some(format!("本回合已发动过 {} 座城市的能力", p.sites_used));
        }
        if p.lands[k].1 {
            return Some("此地已横置，下个己方回合重置".into());
        }
        site(p.lands[k].0).blocked(self)
    }

    pub fn route_block(&self, i: usize) -> Option<String> {
        let p = &self.p[i];
        let threshold = if p.route.is_some() {
            GOVERN_AT
        } else {
            CHOOSE_AT
        };
        if p.lands.len() < threshold {
            return Some(format!("再部署 {} 座城市", threshold - p.lands.len()));
        }
        if let Some(s) = self.check_main(i) {
            return Some(s);
        }
        if let Some(k) = p.route {
            if p.governed {
                return Some("本回合已施行，下个己方回合恢复".into());
            }
            return routes(p.faction)[k].order.blocked(self);
        }
        None
    }

    pub(super) fn strategy_choices(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let i = self.actor;
        let p = &self.p[i];
        if p.lands.len() >= CHOOSE_AT {
            let branches = routes(p.faction);
            if let Some(k) = p.route {
                if self.route_block(i).is_none() {
                    self.offer_order("govern", k, branches[k].order, add);
                }
            } else {
                for (k, path) in branches.iter().enumerate() {
                    add(
                        "route",
                        k,
                        0,
                        format!("选定{}", path.name),
                        self.route_score(*path),
                    );
                }
            }
        }
        if p.sites_used < p.site_limit() {
            for (k, &(c, tapped)) in p.lands.iter().enumerate() {
                if !tapped && self.site_block(i, k).is_none() {
                    self.offer_order("site", k, site(c), add)
                }
            }
        }
    }
    fn offer_order(
        &self,
        kind: Card,
        k: usize,
        order: Order,
        add: &mut impl FnMut(Card, usize, usize, String, i32),
    ) {
        let mut score = self.order_score(order);
        if kind == "site" {
            let p = &self.p[self.actor];
            if p.sites_used == 1 && !p.attacked && self.rules_version >= 9 {
                if p.pile.len() <= 1 {
                    score = -90;
                } else if score > 0 && p.hand.len() < 7 {
                    score += 20;
                }
            }
            if FACTIONS[p.faction] == "救粤军" && score > 0 {
                // A bridge refunds the first activation. Setting up a cheaper
                // division or a charge can also be worth more than one mana.
                let free = p.sites_used == 0 && p.assets.contains(&"海珠桥");
                let combo = p.sites_used == 0
                    && (p.hand.contains(&"粤军回师")
                        || p.hand.contains(&"粤军第一师") && p.spent_sites.count_ones() < 3);
                if free || combo || !p.skill {
                    score += 42;
                } else if p.org > 0 || p.has("陈炯明") {
                    score += 10;
                }
            }
        }
        order.targets(self, |target, name, bonus| {
            let label = if name.is_empty() || matches!(order.price, DiscardOne) && self.actor == 1 {
                order.title.to_owned()
            } else if matches!(order.price, DiscardOne | Scrap) {
                format!("{} · 《{name}》", order.title)
            } else {
                format!("{} · {name} #{target}", order.title)
            };
            add(kind, k, target, label, score + bonus)
        })
    }

    pub(super) fn choose_route(&mut self, k: usize) {
        let i = self.actor;
        let route = routes(self.p[i].faction)[k];
        self.p[i].route = Some(k);
        self.note(
            i,
            format!("定策 · {} · {}", route.name, route.opening.text()),
        );
        self.apply_effect(route.opening, 0, route.name)
    }
    pub(super) fn execute_order(&mut self, is_site: bool, k: usize, target: usize, label: &str) {
        let i = self.actor;
        let p = &mut self.p[i];
        let (source, order) = if is_site {
            let c = p.lands[k].0;
            p.sites_used += 1;
            p.spent_sites |= 1 << k;
            p.used_sites_this_turn |= 1 << k;
            p.lands[k].1 = true;
            (c, site(c))
        } else {
            let r = routes(p.faction)[k];
            p.governed = true;
            (r.name, r.order)
        };
        if is_site && p.sites_used == 2 {
            self.note(i, "陈炯明 · 联省自治，发动第二座城市");
        }
        // Record the price as well as the payoff. A concealed discard stays
        // anonymous in the public report, as in the choice label.
        let paid = match order.price {
            Free => String::new(),
            Authority(n) => format!("失去 {n} 统治力，"),
            price => format!("{}，", price.text()),
        };
        self.note(
            i,
            format!("{source} · {label} · {paid}{}", order.effect.text()),
        );
        match order.price {
            Free => {}
            Authority(n) => self.lose_authority(i, n),
            Coins(n) => self.spend_gold(i, n),
            Funds(fee) => self.pay(i, fee),
            DiscardOne => {
                let c = self.p[i].hand.remove(target);
                self.p[i].discard(c);
            }
            Enlist => self.p[i].get(target).unwrap().tapped = true,
            Scrap => {
                self.p[i].assets.remove(target);
            }
        }
        if self.winner.is_some() {
            return;
        }
        self.apply_effect(order.effect, target, source);
        if !is_site || self.winner.is_some() {
            return;
        }
        if FACTIONS[self.p[i].faction] == "救粤军" {
            self.grow(i, 1);
            if self.p[i].sites_used == 1 && self.p[i].org >= 4 {
                self.p[i].wealth += 1;
                self.note(i, "广州市政厅 · 首次发动城市能力，获得 1 枚财富");
            }
        }
        if self.p[i].sites_used == 1 && self.p[i].assets.contains(&"海珠桥") {
            self.p[i].lands[k].1 = false;
            self.note(i, format!("海珠桥 · 重置《{source}》，仍可产色"));
        }
        if self.p[i].has("韩复榘") {
            let n = if source == "济南" { 2 } else { 1 };
            for _ in 0..n {
                self.spawn(i, "民团", false);
            }
            self.note(i, format!("韩复榘 · 联庄，民团 ×{n} 登场"));
        }
        if self.p[i].has("陈济棠") {
            self.p[i].wealth += 1;
            self.note(i, "陈济棠 · 省营实业获得 1 枚财富");
        }
    }

    fn apply_effect(&mut self, effect: Effect, target: usize, source: Card) {
        let i = self.actor;
        match effect {
            Gold(n) => self.p[i].wealth += n,
            Life(n) => self.recover_authority(i, n),
            Draw(n) => {
                for _ in 0..n {
                    self.draw(i, Some(source));
                    if self.winner.is_some() {
                        break;
                    }
                }
            }
            Grow => self.grow(i, 1),
            Troops(c, n) => {
                for _ in 0..n {
                    self.spawn(i, c, false)
                }
            }
            Raid => self.spawn(i, "民兵", true),
            Recover => self.recover(i),
            Oppose => self.weaken(1 - i, 1),
            Forge | Levy => {
                self.p[i].wealth += 1;
                self.spawn(i, if effect == Forge { "工兵" } else { "警卫" }, false);
            }
            Academy => {
                self.spawn(i, "学员", false);
                if ORGS[self.p[i].faction] == "保定军校" {
                    self.grow(i, 1)
                }
            }
            Surge => {
                let u = self.p[i].get(target).unwrap();
                u.boost += 1;
                u.breakthrough = true;
            }
            Drill(n) => self.p[i].get(target).unwrap().boost += n,
            Ready => self.p[i].get(target).unwrap().tapped = false,
            Haste | Expedition | Relay => {
                let u = self.p[i].get(target).unwrap();
                u.grant_haste();
                u.breakthrough |= matches!(effect, Expedition | Relay);
                if effect == Relay {
                    u.boost += 1;
                }
            }
            Pin => self.p[1 - i].get(target).unwrap().tapped = true,
            Rally => {
                let org = self.p[i].org;
                for u in self.p[i]
                    .units
                    .iter_mut()
                    .filter(|u| u.generated && u.can_attack(self.rules_version, org))
                {
                    u.boost += 1
                }
            }
            Escort => {
                self.recover_authority(i, 1);
                self.spawn(i, "民团", false);
            }
            Arsenal => {
                self.build(i, "兵工厂");
                self.spawn(i, "工兵", false);
            }
            Workshop => self.build(i, "兵工厂"),
            Petition => {
                self.recover_authority(i, 1);
                self.grow(i, 1)
            }
            Transit => {
                if !self.find_card(i, source, "多色地", multicolor) {
                    self.p[i].wealth += 1;
                    self.note(i, format!("{source} · 获得 1 枚财富"));
                }
            }
            Mandate => {
                let p = &self.p[i];
                if p.org > 0
                    || p.hand.contains(&ORGS[p.faction])
                    || !self.find_card(i, source, "本派组织", |c| ORGS.contains(&c))
                {
                    self.p[i].wealth += 2;
                    self.note(i, format!("{source} · 获得 2 枚财富"));
                }
            }
            Teach => {
                self.draw(i, Some(source));
                if self.winner.is_none() {
                    self.grow(i, 1)
                }
            }
            Headline => {
                self.spawn(i, "学生", false);
                if self.p[1 - i].org > 0 {
                    self.weaken(1 - i, 1);
                } else {
                    self.lose_authority(1 - i, 1);
                }
            }
            Debate => {
                self.weaken(1 - i, 1);
                self.grow(i, 1);
            }
            Canvass => {
                self.spawn(i, "民兵", false);
                self.grow(i, 1);
            }
            Overseas => {
                self.p[i].wealth += 1;
                self.find_card(i, source, "《侨界联络》", |c| c == "侨界联络");
            }
            Remit => {
                self.p[i].wealth += 1;
                self.apply_effect(Draw(2), 0, source);
            }
            Tithe => {
                self.p[i].wealth += 1;
                self.draw(i, Some(source))
            }
        }
    }

    // The computer evaluates only its own hand and public commitments.
    // Placing land and starting an organization take precedence over choosing
    // a route. Site orders compete with other uses of the same resource.
    fn route_score(&self, route: Route) -> i32 {
        let p = &self.p[self.actor];
        let e = &self.p[1 - self.actor];
        let held = |test: fn(Card) -> bool| p.hand.iter().filter(|&&c| test(c)).count() as i32;
        let armed = held(army) + p.units.iter().filter(|u| army(u.card)).count() as i32;
        let law = held(policy) + p.assets.iter().filter(|&&c| policy(c)).count() as i32;
        let works = held(facility) + p.assets.iter().filter(|&&c| facility(c)).count() as i32;
        let places = p.lands.iter().any(|&(c, _)| cost(c).chars().count() > 1);
        let defensive = e.units.len() > p.units.len() || p.life < e.life;
        let assembly = p.org > 0 || p.hand.contains(&ORGS[p.faction]);
        let score = match route.name {
            "精兵强军" => 2 * armed,
            "控制中央" => {
                if assembly {
                    4
                } else {
                    8
                }
            }
            "联省结盟" => {
                if places || defensive {
                    6
                } else {
                    1
                }
            }
            "金融资本" => {
                if p.wealth >= 2
                    || p.has("上海商人")
                    || p.hand.contains(&"上海商人")
                    || p.hand.contains(&"招商募股")
                {
                    7
                } else {
                    3
                }
            }
            "实业救国" => {
                if p.has("张謇") || p.hand.contains(&"张謇") || works > 0 {
                    9
                } else if !defensive {
                    6
                } else {
                    1
                }
            }
            "商会自治" => {
                if assembly && defensive {
                    10
                } else {
                    4
                }
            }
            "武装起义" => 2 * armed + i32::from(p.units.len() < e.units.len()),
            "议会政治" => law * 2 + if assembly { 4 } else { 0 },
            "海外筹款" => {
                if p.hand.iter().any(|&c| legend(c)) || p.wealth == 0 && !assembly {
                    5
                } else {
                    1
                }
            }
            "督军政治" => 3 * armed,
            "借款扩军" => {
                if p.life >= 17 && p.hand.len() < 5 {
                    5
                } else {
                    2
                }
            }
            "国会运作" => law * 2 + p.discarded_policies.len() as i32 * 3,
            "重工业建设" => {
                if assembly {
                    7 + works
                } else {
                    2
                }
            }
            "大规模扩军" => works * 4 + if !defensive { 3 } else { 0 },
            "东北自治" => {
                if (assembly && defensive) || FACTIONS[e.faction] == "旧桂系" {
                    8
                } else {
                    1
                }
            }
            "护国战争" => {
                if !defensive || (armed >= 3 && !places) {
                    7
                } else {
                    2
                }
            }
            "军校建设" => {
                if p.hand.len() < 4 || defensive {
                    6
                } else {
                    1
                }
            }
            "西南联盟" => {
                if (places || (p.lands.len() == 3 && armed >= 3 && p.hand.len() <= 3)) && armed > 0
                {
                    9
                } else {
                    0
                }
            }
            "地方割据" => {
                if p.hand.len() >= 5 || held(|c| cost(c).starts_with('3')) > 0 {
                    8
                } else {
                    1
                }
            }
            "民团防御" => {
                if defensive || assembly {
                    7
                } else {
                    1
                }
            }
            "跨省扩张" => p.units.len() as i32 + 3,
            "君主立宪" => {
                if assembly {
                    5 + 2 * law
                } else {
                    1
                }
            }
            "责任内阁" => {
                if e.org > 0 {
                    7 + law
                } else {
                    2 * law
                }
            }
            "地方自治" => {
                if defensive {
                    6
                } else {
                    4
                }
            }
            "教育救国" => {
                if p.hand.len() <= 4 {
                    6
                } else {
                    2
                }
            }
            "舆论动员" => held(event) + if e.org > 0 { 7 } else { 1 },
            "学生运动" => 3 + p.units.iter().filter(|u| u.generated).count() as i32,
            "县政自治" => {
                if p.has("陈炯明") || p.hand.contains(&"陈炯明") {
                    9
                } else if !assembly {
                    7
                } else {
                    3
                }
            }
            "兴办省营" => {
                if works > 0 {
                    7 + works
                } else {
                    1
                }
            }
            "铁军先遣" => (2 * armed).min(8) + if defensive { 2 } else { 0 },
            "两广统一" => {
                if !places {
                    9
                } else if armed >= 3 {
                    7
                } else {
                    3
                }
            }
            "桂省建设" => {
                if !assembly || held(legend) > 0 {
                    8
                } else {
                    3
                }
            }
            "北伐先锋" => {
                if defensive || armed <= 2 {
                    7
                } else {
                    5
                }
            }
            _ => unreachable!(),
        };
        56 + score.min(15)
    }
    // Restore a useful order now in preference to speculative future income.
    pub(super) fn autonomy_score(&self, k: usize) -> i32 {
        let p = &self.p[self.actor];
        let (city, tapped) = p.lands[k];
        let order = site(city);
        let available = p.used_sites_this_turn & (1 << k) == 0
            && p.sites_used < p.site_limit()
            && order.blocked(self).is_none();
        let value = self.order_score(order).clamp(0, 42);
        if available && (p.spent(k) || tapped) {
            20 + value / 2
                + if p.sites_used == 1 && !p.attacked {
                    12
                } else {
                    0
                }
        } else if p.spent(k) {
            10 + value / 2
        } else {
            5 + value / 3
        }
    }
    fn order_score(&self, order: Order) -> i32 {
        let p = &self.p[self.actor];
        let e = &self.p[1 - self.actor];
        if let Authority(n) = order.price
            && p.life <= n + 4
        {
            return -90;
        }
        if matches!(order.effect, Draw(_) | Tithe | Remit | Teach) && p.pile.len() <= 2 {
            return -90;
        }
        if matches!(order.price, Enlist) && self.phase == Main && !p.builds_influence() {
            return -15;
        }
        let value = match order.effect {
            Oppose | Debate | Headline if e.org >= 6 => 88,
            Debate | Canvass | Teach | Mandate | Headline => 44,
            Remit | Transit | Overseas => 43,
            Oppose => 28,
            Grow | Petition if p.org >= 6 => 90,
            Grow | Petition => 43,
            Raid | Haste | Expedition | Relay | Drill(_) | Surge | Rally => {
                if p.org >= 7 && e.org < 6 { 2 } else { 22 }
            }
            Pin if !p
                .units
                .iter()
                .any(|u| u.can_attack(self.rules_version, p.org)) =>
            {
                -30
            }
            Pin => 25,
            Ready => 18,
            Troops("新编旅", _) | Workshop | Arsenal | Levy => 41,
            Troops(_, _) | Forge | Academy | Escort => 29,
            Gold(n) if n >= 2 && p.wealth < 2 => 46,
            Gold(_) => 11,
            Life(_) if p.life <= 8 => 42,
            Life(_) => 3,
            Recover | Tithe | Draw(_) => 19,
        };
        value + if p.has("陈济棠") { 4 } else { 0 }
    }
}
