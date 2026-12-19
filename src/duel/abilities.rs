//! Repeatable battlefield actions. The source is always a unit id, never its
//! position in the lineup. The engine quotes the same payment that it applies.
use super::*;

pub(crate) struct Ability {
    pub name: Card,
    pub fee: Card,
    pub text: Card,
}

pub(crate) fn unit_ability(c: Card) -> Option<Ability> {
    let (name, fee, text) = match c {
        "上海商人" => ("筹款", "", "己方主阶段，横置此单位，获得 1 枚财富"),
        "蒋介石" => (
            "指挥",
            "",
            "每个己方主阶段限一次，牺牲另一支己方军队，重置一支存活的己方军队并令其本回合获得铁蹄",
        ),
        "孙文" => (
            "号召革命",
            "2红",
            "生成一支 2/2 革命军，享受政策与革命党支部的加成",
        ),
        "张作霖" => (
            "整编奉军",
            "3黑",
            "生成一支 2/2 奉军步兵。有兵工厂时改为一支 3/3 新编旅",
        ),
        "吴佩孚" => ("练兵", "2白", "生成一支 2/2 警戒北洋步兵"),
        "张謇" => (
            "兴办实业",
            "2蓝",
            "生成一名 1/1 工兵。若有设施，再生成一名工兵并抽 1 张牌",
        ),
        "段祺瑞" => (
            "督办参战",
            "4黑",
            "生成一支 2/2 警卫。有政策时改为一支 3/3 参战军",
        ),
        "唐继尧" => (
            "滇军驰援",
            "2绿",
            "生成一支 2/2 护国军。若对方影响力更高，它获得迅捷",
        ),
        "陆荣廷" => ("联保", "3绿", "生成两支 1/1 民团"),
        "梁启超" => (
            "倡议立法",
            "2蓝",
            "从牌库顶起找第一张政策加入手牌，生成一支 2/2 警卫",
        ),
        "蔡元培" => (
            "延聘师资",
            "3蓝",
            "生成一名 1/1 学生，从牌库顶起找第一张事件加入手牌",
        ),
        "陈济棠" => (
            "粤军募兵",
            "1红",
            "生成一支 2/2 警卫。若本回合用过城市能力，再生成一名 1/1 工兵",
        ),
        "陈炯明" => (
            "民选县长",
            "2绿",
            "重置一座未自治的己方城市，使其永久自治。该城的能力每回合可发动一次",
        ),
        "黄绍竑" => (
            "招考学员",
            "1白",
            "生成一名 1/1 学员。若己方有广西大学、李宗仁或白崇禧，改为两名",
        ),
        "李济深" => (
            "整编第四军",
            "2白",
            "生成一支 2/3 迅捷第四军。己方有李济深或张发奎时，其力量 +1",
        ),
        "张发奎" => (
            "铁军突击",
            "1红",
            "己方军队本回合力量 +1。若己方有第四军或李济深，这些军队再获得铁蹄",
        ),
        "黄兴" => ("举义", "2红", "生成两支 1/1 临时迅捷民兵"),
        "袁世凯" => (
            "拱卫京师",
            "4黑",
            "消耗己方组织 1 点影响力，生成两支 2/2 警卫",
        ),
        "张宗昌" => (
            "招编",
            "2黑",
            "失去 2 统治力，生成一支 3/3 新编旅。统治力须超过 2",
        ),
        "蔡锷" => ("督战", "2红", "己方力量至少为 3 的军队本回合获得铁蹄"),
        "陈廉伯" => (
            "商团联防",
            "1绿",
            "生成一支 1/1 民团。若本次支付了财富，改为生成一支 2/4 护商队",
        ),
        "宋子文" => (
            "中央银行",
            "1蓝",
            "全用城市支付时，获得 3 枚财富。若本次支付了财富，改为抽 1 张牌",
        ),
        "黎元洪" => (
            "鄂军起义",
            "2白",
            "生成一支 1/1 迅捷民兵。若己方已部署武汉，改为生成两支",
        ),
        "汪精卫" => (
            "改组国府",
            "1蓝",
            "收回己方最近登场的一张政策，令对方组织影响力 −1。若对方没有组织，改为收回该政策并抽 1 张牌",
        ),
        "李宗仁" => (
            "第七军北上",
            "2红",
            "生成一支 2/2 临时迅捷革命军。己方革命军与第七军本回合力量 +1 并获得铁蹄",
        ),
        "张勋" => (
            "丁巳复辟",
            "2白",
            "生成一支 2/2 警卫。若己方溥仪在场，所有己方警卫本回合力量 +2 并获得迅捷",
        ),
        "冯玉祥" => (
            "回师北京",
            "1白",
            "须本回合进攻过。重置所有己方军队，令对方组织影响力 −2",
        ),
        "阎锡山" => (
            "晋造军械",
            "2红",
            "生成一名 1/1 工兵。若己方已部署太原或有兵工厂，改为生成一支 3/3 野战炮队",
        ),
        "孙传芳" => (
            "五省联军",
            "3白",
            "生成一支 2/2 警卫。若己方已部署至少五座城市，改为生成两支",
        ),
        "龙云" => (
            "滇缅公路",
            "3绿",
            "生成一名 2/2 筑路工程师，获得其登场的 1 枚财富。若己方已部署昆明，再抽 1 张牌",
        ),
        "野战炮队" => ("火力压制", "3红", "横置本单位，横置两个未横置的敌方单位"),
        "山地炮队" => ("山炮掩护", "2红", "横置本单位，横置一个未横置的敌方单位"),
        "桂军巡防营" => ("征募乡勇", "2白", "横置本单位，生成一支 1/1 民团"),
        _ => return None,
    };
    Some(Ability { name, fee, text })
}

pub(crate) fn ability_phase(c: Card) -> Option<Phase> {
    match c {
        "黄兴" | "蔡锷" | "野战炮队" | "山地炮队" | "李宗仁" | "张勋" | "张发奎" => {
            Some(Main)
        }
        "冯玉祥" => Some(Second),
        _ => None,
    }
}
fn taps_to_activate(c: Card) -> bool {
    guns(c) || matches!(c, "上海商人" | "桂军巡防营")
}

fn guns(c: Card) -> bool {
    matches!(c, "野战炮队" | "山地炮队")
}

impl Player {
    // Start with a maximum matching of cities to coloured symbols. Any further
    // city can be replaced by one wild coin, including a coloured source.
    fn ability_plan(&self, fee: Card, coins: usize) -> Option<(Vec<usize>, usize)> {
        let (mut cities, min) = self.funding(fee, false)?;
        if coins < min || coins > self.wealth || coins - min > cities.len() {
            return None;
        }
        cities.truncate(cities.len() - (coins - min));
        Some((cities, coins))
    }
}
impl Duel {
    pub(super) fn overseas(&mut self, i: usize) {
        let p = &mut self.p[i];
        if p.diplomacy && p.has("孙文") && !p.overseas_reward {
            p.overseas_reward = true;
            p.wealth += 2;
            self.note(i, "孙文 · 侨援，获得 2 枚财富");
        }
    }

    // A v8 replay used two resources to draw after a city order. Keep those
    // payments and hand changes only for moves that have already happened.
    fn activation(&self, c: Card) -> Option<Ability> {
        let mut a = unit_ability(c)?;
        if self.rules_version < 9 && c == "陈炯明" {
            a.fee = "1绿";
        }
        Some(a)
    }

    pub(crate) fn ability_block(&self, i: usize, u: &Unit) -> Option<String> {
        let a = self.activation(u.card)?;
        let p = &self.p[i];
        if let Some(reason) = self.check_main(i) {
            return Some(reason);
        }
        if p.used_abilities.contains(&u.card) {
            return Some("本回合已发动，下个己方回合恢复".into());
        }
        match ability_phase(u.card) {
            Some(Main) if self.phase != Main => return Some("仅限战前主阶段".into()),
            Some(Second) if self.phase != Second => return Some("仅限战后主阶段".into()),
            _ => {}
        }
        if taps_to_activate(u.card) {
            if u.tapped {
                return Some("此单位已横置".into());
            }
            if u.fresh {
                return Some("刚登场，暂时不能横置发动".into());
            }
        }
        if guns(u.card) {
            let needed = if u.card == "野战炮队" { 2 } else { 1 };
            if self.p[1 - i].units.iter().filter(|v| !v.tapped).count() < needed {
                return Some(format!("需要 {needed} 个未横置的敌方单位"));
            }
        }
        let reason = match u.card {
            "陈炯明" if self.rules_version < 9 && p.sites_used == 0 => "本回合尚未发动城市能力",
            "陈炯明" if (0..p.lands.len()).all(|k| p.autonomous(k)) => "没有尚未自治的己方城市",
            "袁世凯" if p.org == 0 => "需要己方组织的 1 点影响力",
            "张宗昌" if p.life <= 2 => "统治力须超过 2",
            "梁启超" if !p.pile.iter().any(|&c| policy(c)) => "牌库中已没有政策",
            "汪精卫" if !p.assets.iter().any(|&c| policy(c)) => "需要一张在场的己方政策",
            "冯玉祥" if !p.attacked => "本回合尚未进攻",
            "冯玉祥"
                if self.p[1 - i].org == 0 && !p.units.iter().any(|v| army(v.card) && v.tapped) =>
            {
                "没有已横置的己方军队或敌方组织"
            }
            "蔡锷"
                if !p
                    .units
                    .iter()
                    .any(|v| army(v.card) && p.power(v) >= 3 && !p.breaks_through(v)) =>
            {
                "没有可获得铁蹄的军队"
            }
            "蒋介石" if p.commanded => "此主阶段已经指挥过",
            "蒋介石" if !p.units.iter().any(|v| v.card != "蒋介石" && army(v.card)) => {
                "需要另一支己方军队"
            }
            _ if !a.fee.is_empty() && p.plan(a.fee).is_none() => "可用城市和财富不足，或产色不符",
            _ => return None,
        };
        Some(reason.into())
    }

    /// Pairs are offered once, with no distinction between A+B and B+A.
    pub(crate) fn firing_targets(&self, c: Card) -> Vec<[usize; 2]> {
        let enemy = &self.p[1 - self.actor];
        let ready = enemy
            .units
            .iter()
            .filter(|u| !u.tapped)
            .map(|u| u.id)
            .collect::<Vec<_>>();
        let mut targets = Vec::new();
        for (k, &a) in ready.iter().enumerate() {
            if c == "山地炮队" {
                targets.push([a, 0]);
            } else {
                for &b in &ready[k + 1..] {
                    targets.push([a, b]);
                }
            }
        }
        targets
    }
    /// City indices and wealth for an activation returned by `choices`.
    pub fn activation_payment(&self, m: &Choice) -> Option<(Vec<usize>, usize)> {
        if !matches!(m.0, "activate" | "suppress") {
            return None;
        }
        let p = &self.p[self.actor];
        let a = self.activation(p.unit(m.1)?.card)?;
        if m.0 == "suppress" {
            p.plan(a.fee)
        } else {
            p.ability_plan(a.fee, m.2)
        }
    }
    pub(super) fn activation_choices(&self, out: &mut Vec<Choice>) {
        let p = &self.p[self.actor];
        let enemy = &self.p[1 - self.actor];
        for u in &p.units {
            let Some(a) = self.activation(u.card) else {
                continue;
            };
            if a.fee.is_empty() || self.ability_block(self.actor, u).is_some() {
                continue;
            }
            if guns(u.card) {
                let allies = p
                    .units
                    .iter()
                    .filter(|v| v.id != u.id && v.can_attack(self.rules_version, p.org))
                    .count();
                let guards = enemy.units.iter().filter(|v| !v.tapped).count();
                let count = if u.card == "野战炮队" { 2 } else { 1 };
                let hold = self.needs_air_cover(u);
                for (j, ids) in self.firing_targets(u.card).into_iter().enumerate() {
                    let targets = ids
                        .iter()
                        .filter_map(|&id| enemy.unit(id))
                        .collect::<Vec<_>>();
                    let names = targets
                        .iter()
                        .map(|v| format!("{} #{}", v.card, v.id))
                        .collect::<Vec<_>>()
                        .join("、");
                    let value = targets
                        .iter()
                        .map(|v| stats(v.card).1 + enemy.power(v))
                        .sum::<i32>();
                    let score = if !hold && allies > 0 && guards < allies + count {
                        3 + value.min(18)
                    } else {
                        -1
                    };
                    out.push(Choice(
                        "suppress",
                        u.id,
                        j,
                        format!("{} · {names}", a.name),
                        score,
                        None,
                    ));
                }
                continue;
            }
            let (cities, min) = p.funding(a.fee, false).unwrap();
            let max = p.wealth.min(cities.len() + min);
            // Faction-specific preferences only affect the AI. All legal mixes
            // of wealth and cities remain available to a human player.
            let prefer = match u.card {
                "宋子文" if p.pile.is_empty() || p.wealth < 2 && p.hand.len() > 1 => min,
                "宋子文" | "陈廉伯" => 1.clamp(min, max),
                _ if p.faction == 1 && p.org > 0 => max,
                _ => min,
            };
            if u.card == "陈炯明" && self.rules_version >= 9 {
                for (k, &(city, _)) in p.lands.iter().enumerate() {
                    if p.autonomous(k) {
                        continue;
                    }
                    let score = self.autonomy_score(k);
                    for coins in min..=max {
                        out.push(Choice(
                            "activate",
                            u.id,
                            coins,
                            format!("{} · 《{city}》", a.name),
                            if coins == prefer { score } else { -1 },
                            Some(k),
                        ));
                    }
                }
                continue;
            }
            let score = match u.card {
                "黄绍竑"
                    if p.has("李宗仁") || p.has("白崇禧") || p.assets.contains(&"广西大学") =>
                {
                    28
                }
                "李济深" if self.phase == Main => 36,
                "张发奎" => {
                    let attackers = p
                        .units
                        .iter()
                        .filter(|v| army(v.card) && v.can_attack(self.rules_version, p.org))
                        .count();
                    if attackers == 0 {
                        -1
                    } else if attackers >= 3 {
                        43
                    } else {
                        21
                    }
                }
                "张宗昌" if p.life <= 5 => -1,
                "袁世凯" if p.org >= 5 => -1,
                "黄兴" if enemy.units.iter().all(|v| v.tapped) => 32,
                "蔡锷" if !enemy.units.iter().any(|v| !v.tapped) => -1,
                "梁启超" if p.hand.len() >= 6 => -1,
                "孙文" if p.org >= 6 => 48,
                "张作霖" if p.assets.contains(&"兵工厂") => 26,
                "龙云" if p.pile.is_empty() && p.controls_city("昆明") => -1,
                "龙云" if p.controls_city("昆明") => 38,
                "孙传芳" if p.lands.len() >= 5 => 37,
                "阎锡山" if p.has_factory() || p.controls_city("太原") => 36,
                "冯玉祥" if enemy.org >= 5 => 65,
                "冯玉祥" => 40,
                "宋子文" if min > 0 && (p.pile.is_empty() || p.hand.len() >= 7) => -1,
                "陈廉伯" if prefer > 0 => 31,
                "汪精卫" if enemy.org == 0 && (p.pile.is_empty() || p.hand.len() > 5) => -1,
                "汪精卫" if enemy.org >= 5 => 44,
                "李宗仁" if p.has("革命军") || p.has("第七军") => 43,
                "张勋" if p.has("溥仪") => 45,
                "桂军巡防营" => 8,
                _ => 16,
            };
            for coins in min..=max {
                out.push(Choice(
                    "activate",
                    u.id,
                    coins,
                    a.name.into(),
                    if coins == prefer { score } else { -1 },
                    None,
                ));
            }
        }
    }

    /// Preview only public effects of a legal activation. Simulate it on a
    /// copy so recruitment, policy bonuses and organisation rewards stay in sync.
    /// Never return the names of the cards a search or draw would reveal.
    pub(crate) fn activation_preview(&self, index: usize) -> Option<String> {
        let moves = self.choices();
        let m = moves.get(index)?;
        if self.actor != 0 || !matches!(m.0, "activate" | "influence") {
            return None;
        }
        let before = &self.p[0];
        let mut next = self.clone();
        next.apply(m);
        let after = &next.p[0];
        let mut changes = Vec::new();
        let mut reinforcements: Vec<(String, usize)> = Vec::new();
        for u in &after.units[before.units.len()..] {
            let mut troop = format!("{} {}/{}", u.card, after.power(u), stats(u.card).1);
            for keyword in after.keywords(u) {
                troop.push(' ');
                troop.push_str(keyword);
            }
            if let Some((_, count)) = reinforcements.iter_mut().find(|pair| pair.0 == troop) {
                *count += 1;
            } else {
                reinforcements.push((troop, 1));
            }
        }
        for (mut troop, count) in reinforcements {
            if count > 1 {
                troop.push_str(&format!(" ×{count}"));
            }
            changes.push(troop);
        }
        // A targeted order can both reinforce the field and change an
        // existing unit. Show the selected unit's outcome before the tokens.
        if m.0 == "influence" && m.2 != 0 {
            if let Some(u) = after.unit(m.2) {
                let keyword = after.keywords(u).join(" ");
                changes.insert(
                    0,
                    format!(
                        "{} #{} {}/{} {keyword}",
                        u.card,
                        u.id,
                        after.power(u),
                        u.health()
                    ),
                );
            } else if let Some(u) = self.p[1].unit(m.2) {
                let result = if u.generated {
                    "离场"
                } else {
                    "回到手牌"
                };
                changes.insert(0, format!("{} #{}{result}", u.card, u.id));
            }
        } else {
            let mut pierce = 0;
            let mut boosted = 0;
            for v in &before.units {
                let Some(u) = after.unit(v.id) else { continue };
                if after.breaks_through(u) && !before.breaks_through(v) {
                    pierce += 1;
                }
                if u.boost > v.boost {
                    boosted += 1;
                }
            }
            if boosted > 0 {
                changes.push(format!("原有 {boosted} 个单位力量提升"));
            }
            if pierce > 0 {
                changes.push(format!("原有 {pierce} 个单位获得铁蹄"));
            }
        }
        if m.0 == "activate" {
            let source = before.unit(m.1)?.card;
            if let Some(k) = m.city_target() {
                if !after.autonomous(k) {
                    return Some("支付财富会触发空库抽牌，统治力归零，自治无法生效".into());
                }
                let city = after.lands[k].0;
                let order = site(city);
                let status = if after.site_exhausted(k) || after.sites_used >= after.site_limit() {
                    "仍可产色，下回合恢复发动次数".to_owned()
                } else if let Some(reason) = next.site_block(0, k) {
                    reason
                } else {
                    format!("可立即发动「{}」", order.title)
                };
                changes.push(format!("重置《{city}》并实行自治 · {status}"));
            }
            if source == "汪精卫" {
                let policy = before.assets.iter().rfind(|&&c| policy(c))?;
                changes.push(format!("收回《{policy}》"));
            }
            let reset = before
                .units
                .iter()
                .filter(|v| v.tapped && after.unit(v.id).is_some_and(|u| !u.tapped))
                .count();
            if reset > 0 {
                changes.push(format!("重置 {reset} 支军队"));
            }
            let income = after.wealth + m.2 - before.wealth;
            if income > 0 {
                changes.push(format!("财富 +{income}"));
            }
            let lost = self.p[1].org - next.p[1].org;
            if lost > 0 {
                changes.push(format!("对方影响力 −{lost}"));
            }
        }
        if m.0 == "influence" {
            let paid = before.org + org_skills(before.faction)[m.1].change;
            if after.org != paid {
                changes.push(format!("结算后 {} 点影响力", after.org));
            }
        } else if after.org != before.org {
            changes.push(format!("影响力 {:+}", after.org - before.org));
        }
        for (label, amount) in [
            ("统治力", after.life - before.life),
            ("手牌", after.hand.len() as i32 - before.hand.len() as i32),
        ] {
            if amount != 0 {
                changes.push(format!("{label} {amount:+}"));
            }
        }
        if m.0 == "influence" {
            let enemy = &self.p[1];
            let other = &next.p[1];
            for (label, value) in [
                ("财富", after.wealth as i32 - before.wealth as i32),
                ("对方统治力", other.life - enemy.life),
                ("对方影响力", other.org - enemy.org),
                (
                    "敌方单位",
                    other.units.len() as i32 - enemy.units.len() as i32,
                ),
            ] {
                if value != 0 {
                    changes.push(format!("{label} {value:+}"));
                }
            }
            if after.org == 0 {
                changes.push("组织解散".into());
            } else if before.org >= 4 && after.org < 4 {
                changes.push("4 点常驻效果失效".into());
            } else if before.org < 4 && after.org >= 4 {
                changes.push("4 点常驻效果生效".into());
            }
            if next.winner == Some(0) {
                changes.push("本次发动可获胜".into());
            }
        }
        if next.winner == Some(1) {
            changes.push("抽空牌库后的损失将使统治力归零".into());
        }
        if changes.is_empty() && m.0 == "influence" {
            changes.push(format!("影响力升至 {} 点", after.org));
        }
        Some(changes.join(" · "))
    }

    pub(super) fn activate(&mut self, m: &Choice) {
        let i = self.actor;
        let c = self.p[i].unit(m.1).unwrap().card;
        let a = self.activation(c).unwrap();
        let payment = self.activation_payment(m).unwrap();
        let info = format!("{} 座城市、{} 枚财富", payment.0.len(), payment.1);
        self.pay_plan(i, payment);
        if self.winner.is_some() {
            return;
        }
        self.p[i].used_abilities.push(c);
        self.note(i, format!("{c} · {}，使用{info}", a.name));
        if taps_to_activate(c) {
            self.p[i].get(m.1).unwrap().tapped = true;
        }
        if m.0 == "suppress" {
            for id in self.firing_targets(c)[m.2] {
                if let Some(v) = self.p[1 - i].get(id) {
                    v.tapped = true;
                    let name = v.card;
                    self.note(i, format!("压制{name} #{id}"));
                }
            }
            return;
        }
        let (card, n) = match c {
            "宋子文" => {
                if m.2 == 0 {
                    self.p[i].wealth += 3;
                    self.note(i, "中央银行 · 获得 3 枚财富");
                } else {
                    self.draw(i, Some(c));
                }
                return;
            }
            "汪精卫" => {
                let k = self.p[i].assets.iter().rposition(|&v| policy(v)).unwrap();
                let policy = self.p[i].assets.remove(k);
                self.p[i].hand.push(policy);
                self.note(i, format!("改组国府 · 收回《{policy}》"));
                if self.p[1 - i].org > 0 {
                    self.weaken(1 - i, 1);
                } else {
                    self.draw(i, Some(c));
                }
                return;
            }
            "冯玉祥" => {
                let mut reset = 0;
                for v in &mut self.p[i].units {
                    if army(v.card) && v.tapped {
                        v.tapped = false;
                        reset += 1;
                    }
                }
                self.note(i, format!("回师北京 · 重置 {reset} 支军队"));
                self.weaken(1 - i, 2);
                return;
            }
            "阎锡山" if self.p[i].controls_city("太原") || self.p[i].has_factory() => {
                ("野战炮队", 1)
            }
            "阎锡山" => ("工兵", 1),
            "孙传芳" => ("警卫", if self.p[i].lands.len() >= 5 { 2 } else { 1 }),
            "龙云" => ("筑路工程师", 1),
            "陈廉伯" if m.2 > 0 => ("护商队", 1),
            "陈廉伯" => ("民团", 1),
            "黎元洪" if self.p[i].controls_city("武汉") => ("民兵", 2),
            "黎元洪" => ("民兵", 1),
            "张勋" => ("警卫", 1),
            "李宗仁" | "孙文" => ("革命军", 1),
            "张作霖" if self.p[i].has_factory() => ("新编旅", 1),
            "张作霖" => ("奉军步兵", 1),
            "吴佩孚" => ("北洋步兵", 1),
            "张謇" => {
                if self.p[i].assets.iter().any(|&v| facility(v)) {
                    self.draw(i, Some(c));
                    ("工兵", 2)
                } else {
                    ("工兵", 1)
                }
            }
            "段祺瑞" if self.p[i].assets.iter().any(|&v| policy(v)) => ("参战军", 1),
            "段祺瑞" => ("警卫", 1),
            "唐继尧" => ("护国军", 1),
            "陆荣廷" => ("民团", 2),
            "梁启超" => {
                self.find_card(i, c, "政策", policy);
                ("警卫", 1)
            }
            "蔡元培" => {
                self.find_card(i, c, "事件", event);
                ("学生", 1)
            }
            "陈炯明" if self.rules_version < 9 => {
                self.draw(i, Some(c));
                if self.winner.is_some() || self.p[i].sites_used < 2 {
                    return;
                }
                ("民团", 1)
            }
            "陈炯明" => {
                let k = m.city_target().unwrap();
                let p = &mut self.p[i];
                p.lands[k].1 = false;
                p.autonomous_sites |= 1 << k;
                let city = p.lands[k].0;
                self.note(
                    i,
                    format!("《{city}》实行自治，重置后每回合可发动一次城市能力"),
                );
                return;
            }
            "黄绍竑" => {
                let p = &self.p[i];
                let extra = p.has("李宗仁") || p.has("白崇禧") || p.assets.contains(&"广西大学");
                ("学员", 1 + usize::from(extra))
            }
            "李济深" => ("第四军", 1),
            "张发奎" => {
                let pierce = self.p[i].has("第四军") || self.p[i].has("李济深");
                for u in self.p[i].units.iter_mut().filter(|u| army(u.card)) {
                    u.boost += 1;
                    u.breakthrough |= pierce;
                }
                let bonus = if pierce { "并获得铁蹄" } else { "" };
                self.note(i, format!("铁军突击 · 己方军队本回合力量 +1{bonus}"));
                return;
            }
            "陈济棠" => {
                if self.p[i].sites_used > 0 {
                    self.spawn(i, "工兵", false);
                    self.note(i, "城市动员 · 工兵登场");
                }
                ("警卫", 1)
            }
            "黄兴" => ("民兵", 2),
            "袁世凯" => {
                self.weaken(i, 1);
                ("警卫", 2)
            }
            "张宗昌" => {
                self.lose_authority(i, 2);
                ("新编旅", 1)
            }
            "蔡锷" => {
                let targets: Vec<_> = self.p[i]
                    .units
                    .iter()
                    .filter(|v| {
                        army(v.card) && self.p[i].power(v) >= 3 && !self.p[i].breaks_through(v)
                    })
                    .map(|v| v.id)
                    .collect();
                let count = targets.len();
                for id in targets {
                    self.p[i].get(id).unwrap().breakthrough = true;
                }
                self.note(i, format!("{count} 支军队获得铁蹄"));
                return;
            }
            "桂军巡防营" => ("民团", 1),
            _ => unreachable!(),
        };
        for _ in 0..n {
            self.deploy(i, card, matches!(c, "黄兴" | "李宗仁"), true);
            if c == "黎元洪" || c == "唐继尧" && self.p[1 - i].org > self.p[i].org {
                self.p[i].units.last_mut().unwrap().grant_haste();
            }
        }
        self.note(i, format!("{} · {card} ×{n} 登场", a.name));
        if c == "龙云" && self.p[i].controls_city("昆明") {
            self.draw(i, Some(c));
        } else if c == "李宗仁" {
            for u in self.p[i]
                .units
                .iter_mut()
                .filter(|u| matches!(u.card, "革命军" | "第七军"))
            {
                u.boost += 1;
                u.breakthrough = true;
            }
            self.note(i, "第七军北上 · 革命军与第七军本回合力量 +1 并获得铁蹄");
        } else if c == "张勋" && self.p[i].has("溥仪") {
            for u in self.p[i].units.iter_mut().filter(|u| u.card == "警卫") {
                u.boost += 2;
                u.grant_haste();
            }
            self.note(i, "溥仪 · 警卫本回合力量 +2 并获得迅捷");
        }
    }
}
