//! Development, reinforcements and the top end of each faction's curve.
use super::*;

pub(crate) struct Alternative {
    pub kind: Card,
    pub fee: Card,
    pub text: Card,
}

pub(crate) fn alternative(c: Card) -> Option<Alternative> {
    let (kind, fee, text) = match c {
        "招商局船队" => ("prepare", "3蓝绿", "等两个己方回合后免费登场"),
        "天坛宪草" => ("prepare", "1白蓝", "等两个己方回合后免费施行"),
        "东北航空队" => ("prepare", "2红黑", "等两个己方回合后免费登场"),
        "第一次直奉战争" => ("reinforce", "5白红", "本回合己方军队再获得铁蹄"),
        "棉花坡之战" => ("reinforce", "5红绿", "再生成一支 2/2 护国军"),
        "百色缴械" => ("reinforce", "5白绿", "再抽 2 张牌"),
        "汀泗桥之战" => ("reinforce", "4白红", "改为横置两个敌方单位，并抽 1 张牌"),
        "龙潭之战" => ("reinforce", "5白红", "再生成一支 2/2 警卫，并抽 1 张牌"),
        _ => return None,
    };
    Some(Alternative { kind, fee, text })
}
pub(crate) fn campaign_rule(c: Card) -> Option<Card> {
    Some(match c {
        "粤军第一师" => "军队。动员 · 己方每有一座已发动过能力的城市，费用减 1，最多减 3。",
        "第四军" => "军队。己方有李济深或张发奎时，力量 +1。",
        "第七军" => "军队。合攻 · 本回合力量 +2。",
        "广西大学" => {
            "登场时从牌库顶向下找第一张传奇人物，加入手牌。此后每当己方传奇人物登场，获得 1 枚财富。"
        }
        "龙潭之战" => "生成一支 3/4 第七军。若己方已有军队，它本回合获得迅捷与铁蹄。",
        "海珠桥" => {
            "登场抽 1 张牌。每个己方回合首次发动城市能力后，重置那座城市。重置不会增加发动次数。"
        }
        "粤军回师" => "生成两支 2/2 警卫。若本回合已发动过城市能力，它们本回合获得迅捷与铁蹄。",
        "汀泗桥之战" => "横置对方力量最高的一个未横置单位。己方军队本回合获得铁蹄。",
        "北洋第三师" => "军队。登场生成两名 1/1 学员。与另一支军队同攻一个目标时获得铁蹄。",
        "第一次直奉战争" => "生成两名 1/1 迅捷学员。己方军队本回合力量 +1。",
        "大生纱厂" => "登场生成两名 1/1 工兵并获得 2 枚财富。己方回合首次花费财富时抽 1 张牌。",
        "招商局船队" => "登场获得 2 枚财富。每次进攻时抽 1 张牌。",
        "北伐誓师" => {
            "动员 · 每支己方革命军减 1 费，最多减 2。生成三支 1/1 迅捷民兵，己方军队本回合力量 +1。"
        }
        "讨逆军" => {
            "军队。登场使对方组织失去 2 点影响力。若己方有政策且对方仍有组织，获得迅捷。"
        }
        "西原借款" => "获得 3 枚财富，抽 2 张牌，失去 2 统治力。统治力须超过 2。",
        "装甲车队" => {
            "军队。动员 · 每座己方设施减 1 费，最多减 2。登场时若有兵工厂，生成一名 1/1 工兵。只要有兵工厂，便具有铁蹄。"
        }
        "东北航空队" => {
            "军队。登场和每次进攻时，使对方组织失去 1 点影响力。若对方没有组织，改为使其失去 1 统治力。"
        }
        "护国第一军" => "军队。登场及每次进攻时，生成一支 2/2 护国军。",
        "棉花坡之战" => "重置己方所有军队，生成一支 2/2 护国军。抽 1 张牌。",
        "桂军第一师" => "军队。动员 · 每支己方民团减 1 费，最多减 2。登场生成一支 1/1 民团。",
        "百色缴械" => "横置至多两个力量最高的未横置敌方单位，生成两支 1/1 民团。",
        "重开国会" => {
            "生成两支 2/2 警卫。若场上有国会，其影响力 +1。取回最近弃置的政策，若无则抽 1 张牌。"
        }
        "天坛宪草" => {
            "登场生成两支 2/2 警卫并抽 1 张牌。己方回合开始时，若有另一张政策，组织影响力 +1。"
        }
        "商务印书馆" => "登场抽 2 张牌。每个己方回合首次结算事件时，生成一名 1/1 学生。",
        "白话文运动" => {
            "动员 · 本局每打出一张事件减 1 费，最多减 3。生成一名 1/1 学生，所有己方学生本回合获得迅捷、力量 +1。"
        }
        _ => return None,
    })
}

impl Player {
    pub(super) fn keep_factory(&self, c: Card) -> bool {
        c == "兵工厂"
            && self.count(c) == 1
            && (self.builds_influence()
                || ["张作霖", "装甲车队"]
                    .iter()
                    .any(|&name| self.has(name) || self.hand.contains(&name)))
    }

    pub(super) fn has_factory(&self) -> bool {
        self.assets.contains(&"兵工厂")
    }

    /// Single source of truth for affordability, hand preview and actual payment.
    pub fn fee(&self, c: Card) -> Card {
        if facility(c) && self.org >= 4 && self.faction == 1 && !self.facility {
            return if c == "大生纱厂" { "2蓝绿" } else { "2" };
        }
        if !self.policy && policy(c) && self.has("胡汉民") {
            return match c {
                "全民动员" => "1红",
                "临时约法" => "白",
                "教育章程" => "蓝",
                "乡团公约" => "绿",
                _ => cost(c),
            };
        }
        let count = |name| self.units.iter().filter(|u| u.card == name).take(2).count();
        match c {
            "装甲车队" => {
                ["6红", "5红", "4红"][self.assets.iter().filter(|v| facility(v)).take(2).count()]
            }
            "北伐誓师" => ["3白红", "2白红", "1白红"][count("革命军")],
            "桂军第一师" => ["5白绿", "4白绿", "3白绿"][count("民团")],
            "粤军第一师" => {
                ["4白绿", "3白绿", "2白绿", "1白绿"][self.spent_sites.count_ones().min(3) as usize]
            }
            "白话文运动" => ["6蓝红", "5蓝红", "4蓝红", "3蓝红"][self.events_played.min(3)],
            _ => cost(c),
        }
    }
    pub(crate) fn alternative_payment(&self, c: Card) -> Option<(Vec<usize>, usize)> {
        let a = alternative(c)?;
        if a.kind == "prepare" && self.preparing.is_some() {
            return None;
        }
        self.plan(a.fee)
    }

    pub(super) fn campaign_priority(&self, c: Card, phase: Phase) -> Option<i32> {
        Some(match c {
            "第一次直奉战争" | "北伐誓师" | "白话文运动" => {
                if phase == Main {
                    44
                } else {
                    -1
                }
            }
            "汀泗桥之战"
                if !self
                    .units
                    .iter()
                    .any(|v| army(v.card) && !v.fresh && !v.tapped) =>
            {
                -1
            }
            "百色缴械" | "汀泗桥之战" => {
                if phase == Main {
                    34
                } else {
                    -1
                }
            }
            "棉花坡之战" => {
                if phase == Second && self.units.iter().any(|u| u.tapped && army(u.card)) {
                    52
                } else {
                    12
                }
            }
            "西原借款" => {
                if self.life > 5 && self.pile.len() > 3 {
                    41
                } else {
                    -1
                }
            }
            "粤军回师" if self.sites_used > 0 && phase == Main => 46,
            "龙潭之战" if phase == Main && self.units.iter().any(|u| army(u.card)) => 46,
            "龙潭之战" => 24,
            "广西大学" if !self.assets.contains(&c) => 36,
            "粤军回师" => 23,
            "海珠桥" if self.pile.is_empty() => -1,
            "重开国会" | "天坛宪草" | "商务印书馆" | "大生纱厂" | "海珠桥" => {
                39
            }
            _ => return None,
        })
    }
}

impl Duel {
    pub(super) fn offer_alternative(
        &self,
        k: usize,
        c: Card,
        add: &mut impl FnMut(Card, usize, usize, String, i32),
    ) {
        let Some(a) = alternative(c) else { return };
        let p = &self.p[self.actor];
        if p.alternative_payment(c).is_none() {
            return;
        }
        let (label, score) = if a.kind == "prepare" {
            ("筹备", if p.payment(c).is_some() { -1 } else { 32 })
        } else {
            let base = p.campaign_priority(c, self.phase).unwrap_or(25);
            ("增援", if base > 0 { base + 1 } else { -1 })
        };
        add(a.kind, k, 0, label.into(), score);
    }
    pub(super) fn prepare(&mut self, k: usize) {
        let i = self.actor;
        let c = self.p[i].hand.remove(k);
        self.pay(i, alternative(c).unwrap().fee);
        self.p[i].preparing = Some((c, 2));
        self.note(i, format!("筹备《{c}》 · 两个己方回合后完成"));
    }
    pub(super) fn development(&mut self, i: usize) {
        if self.p[i].count("天坛宪草") > 0
            && self.p[i].assets.iter().filter(|c| policy(c)).count() >= 2
        {
            self.grow(i, self.p[i].count("天坛宪草") as i32);
        }
        match self.p[i].preparing {
            Some((c, 1)) => {
                self.p[i].preparing = None;
                self.note(i, format!("筹备完成 · 《{c}》"));
                self.resolve(i, c, 0, false);
            }
            Some((c, n)) => self.p[i].preparing = Some((c, n - 1)),
            None => {}
        }
    }
    fn air_raid(&mut self, i: usize) {
        let j = 1 - i;
        if self.p[j].org > 0 {
            self.weaken(j, 1);
            self.note(i, "东北航空队 · 敌方影响力 −1");
        } else {
            self.note(i, "东北航空队 · 敌方统治力 −1");
            self.lose_authority(j, 1);
        }
    }
    fn tap_strongest(&mut self, j: usize, limit: usize) {
        for _ in 0..limit {
            let enemy = &self.p[j];
            let Some(v) = enemy
                .units
                .iter()
                .filter(|v| !v.tapped)
                .max_by_key(|v| enemy.power(v))
            else {
                break;
            };
            let id = v.id;
            self.p[j].get(id).unwrap().tapped = true;
        }
    }
    pub(super) fn campaign(&mut self, i: usize, c: Card, extra: bool) {
        let j = 1 - i;
        match c {
            "北洋第三师" => self.pair(i, "学员"),
            "第一次直奉战争" | "北伐誓师" => {
                let unit = if c == "北伐誓师" {
                    "民兵"
                } else {
                    "学员"
                };
                let n = if c == "北伐誓师" { 3 } else { 2 };
                for _ in 0..n {
                    self.spawn(i, unit, false);
                    self.p[i].units.last_mut().unwrap().grant_haste();
                }
                for u in &mut self.p[i].units {
                    if army(u.card) {
                        u.boost += 1;
                        u.breakthrough |= extra;
                    }
                }
            }
            "大生纱厂" => {
                self.pair(i, "工兵");
                self.p[i].wealth += 2;
            }
            "招商局船队" => self.p[i].wealth += 2,
            "讨逆军" => {
                self.weaken(j, 2);
                if self.p[j].org > 0 && self.p[i].assets.iter().any(|v| policy(v)) {
                    self.p[i].units.last_mut().unwrap().grant_haste();
                }
            }
            "西原借款" => {
                self.p[i].wealth += 3;
                self.lose_authority(i, 2);
                self.draw(i, Some(c));
                self.draw(i, Some(c));
            }
            "装甲车队" if self.p[i].has_factory() => self.spawn(i, "工兵", false),
            "东北航空队" => self.air_raid(i),
            "护国第一军" => self.spawn(i, "护国军", false),
            "棉花坡之战" => {
                for u in &mut self.p[i].units {
                    if army(u.card) {
                        u.tapped = false;
                    }
                }
                self.spawn(i, "护国军", false);
                if extra {
                    self.spawn(i, "护国军", false);
                }
                self.draw(i, Some(c));
            }
            "桂军第一师" => self.spawn(i, "民团", false),
            "海珠桥" => self.draw(i, Some(c)),
            "粤军回师" => {
                self.pair(i, "警卫");
                if self.p[i].sites_used > 0 {
                    for u in self.p[i].units.iter_mut().rev().take(2) {
                        u.grant_haste();
                        u.breakthrough = true;
                    }
                    self.note(i, "粤军回师 · 两支警卫本回合获得迅捷与铁蹄");
                }
            }
            "百色缴械" => {
                self.tap_strongest(j, 2);
                self.pair(i, "民团");
                if extra {
                    self.draw(i, Some(c));
                    self.draw(i, Some(c));
                }
            }
            "汀泗桥之战" => {
                self.tap_strongest(j, if extra { 2 } else { 1 });
                for u in self.p[i].units.iter_mut().filter(|u| army(u.card)) {
                    u.breakthrough = true;
                }
                self.note(i, "汀泗桥之战 · 己方军队本回合获得铁蹄");
                if extra {
                    self.draw(i, Some(c));
                }
            }
            "广西大学" => {
                self.find_card(i, c, "传奇人物", legend);
            }
            "龙潭之战" => {
                let reinforce = self.p[i].units.iter().any(|u| army(u.card));
                self.deploy(i, "第七军", false, true);
                if reinforce {
                    let u = self.p[i].units.last_mut().unwrap();
                    u.grant_haste();
                    u.breakthrough = true;
                    self.note(i, "龙潭之战 · 第七军本回合获得迅捷与铁蹄");
                }
                if extra {
                    self.spawn(i, "警卫", false);
                    self.draw(i, Some(c));
                }
            }
            "重开国会" => {
                self.pair(i, "警卫");
                if self.p[i].faction == 7 {
                    self.grow(i, 1);
                }
                if self.p[i].discarded_policies.is_empty() {
                    self.draw(i, Some(c));
                } else {
                    self.recover(i);
                }
            }
            "天坛宪草" => {
                self.pair(i, "警卫");
                self.draw(i, Some(c));
            }
            "商务印书馆" => {
                self.draw(i, Some(c));
                self.draw(i, Some(c));
            }
            "白话文运动" => {
                self.spawn(i, "学生", false);
                for u in &mut self.p[i].units {
                    if u.card == "学生" {
                        u.boost += 1;
                        u.grant_haste();
                    }
                }
            }
            _ => {}
        }
    }
    fn joint_attack(&mut self, i: usize) {
        let p = &mut self.p[i];
        let mobilized = p.pending == Some("分进合击");
        if mobilized {
            p.pending = None;
        }
        if !p.units.iter().any(|u| u.joint) {
            if mobilized {
                self.note(i, "分进合击 · 无两支军队进攻同一目标");
            }
            return;
        }
        let seventh = p.units.iter().any(|u| u.joint && u.card == "第七军");
        if mobilized {
            self.note(i, "分进合击 · 合攻军队本回合力量 +1，获得铁蹄");
        }
        if seventh {
            self.note(i, "第七军 · 参与合攻，本回合力量 +2");
        }
        if FACTIONS[self.p[i].faction] == "新桂系" {
            self.grow(i, 1);
            if self.p[i].org >= 4 {
                self.draw(i, Some("广西省政府"));
            }
        }
    }
    pub(super) fn attack_triggers(&mut self, i: usize) {
        self.joint_attack(i);
        if self.winner.is_some() {
            return;
        }
        // Only the attackers actually declared during charge can trigger.
        let n = self.p[i].units.len();
        for k in 0..n {
            let u = &self.p[i].units[k];
            if u.attack == 0 {
                continue;
            }
            match u.card {
                "招商局船队" => self.draw(i, Some(u.card)),
                "护国第一军" => {
                    self.spawn(i, "护国军", false);
                    self.note(i, "护国第一军进攻 · 护国军登场");
                }
                "东北航空队" => self.air_raid(i),
                _ => {}
            }
            if self.winner.is_some() {
                break;
            }
        }
    }
}
