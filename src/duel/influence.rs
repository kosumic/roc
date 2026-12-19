//! Organizations remain attackable. The signed cost belongs to the
//! organization, not the player. A paid effect survives its source.
use super::*;

#[derive(Clone, Copy)]
pub struct OrgSkill {
    pub change: i32,
    pub name: Card,
    pub text: Card,
    effect: Effect,
}

#[derive(Clone, Copy, PartialEq)]
enum Effect {
    Drill,
    Infantry,
    Offensive,
    Capital,
    Escort,
    Embargo,
    Rally,
    Uprising,
    Revolution,
    Lobby,
    Recall,
    Cabinet,
    Labor,
    Brigade,
    Invasion,
    Supplies,
    Raid,
    Manifesto,
    Relief,
    Militia,
    Federation,
    Budget,
    Parliament,
    Censure,
    Lecture,
    Telegram,
    Protest,
    Commerce,
    Patrol,
    Guangdong,
    Treasury,
    Seventh,
    NorthernExpedition,
}
use Effect::*;

pub fn org_skills(f: usize) -> [OrgSkill; 3] {
    let plus = |name, text, effect| OrgSkill {
        change: 1,
        name,
        text,
        effect,
    };
    let minus = |name, text, effect| OrgSkill {
        change: -3,
        name,
        text,
        effect,
    };
    let ultimate = |name, text, effect| OrgSkill {
        change: -7,
        name,
        text,
        effect,
    };
    match ORGS[f] {
        "保定军校" => [
            plus(
                "操练新兵",
                "己方学员本回合力量 +1 并获得迅捷。若没有学员，改为生成一名 1/1 学员。",
                Drill,
            ),
            minus("编练步兵", "生成两支 2/2 迅捷警戒北洋步兵。", Infantry),
            ultimate(
                "全线总攻",
                "生成两支 2/2 警戒北洋步兵。己方军队本回合力量 +2，获得迅捷与铁蹄。",
                Offensive,
            ),
        ],
        "上海总商会" => [
            plus("同业集资", "获得 1 枚财富。", Capital),
            minus("护商公约", "生成两支 2/2 警卫，获得 2 枚财富。", Escort),
            ultimate(
                "金融封锁",
                "对方失去 6 点统治力，己方恢复 6 点统治力。",
                Embargo,
            ),
        ],
        "革命党支部" => [
            plus("街头动员", "生成一支 1/1 临时迅捷民兵。", Rally),
            minus("举旗起义", "生成一支 2/2 革命军和两支 1/1 民兵。", Uprising),
            ultimate(
                "各省响应",
                "生成三支 2/2 革命军。己方革命军本回合获得迅捷与铁蹄。",
                Revolution,
            ),
        ],
        "安福俱乐部" => [
            plus("幕后施压", "对方失去 1 点统治力。", Lobby),
            minus(
                "撤换督军",
                "将一个敌方单位移回手牌，生成一支 3/3 参战军。",
                Recall,
            ),
            ultimate(
                "内阁总辞",
                "将全部敌方单位移回手牌，生成两支 3/3 参战军。衍生单位直接离场。",
                Cabinet,
            ),
        ],
        "东三省督军署" => [
            plus("征调工役", "生成一名 1/1 工兵。", Labor),
            minus(
                "编组混成旅",
                "生成一支 3/3 新编旅。有兵工厂时，它获得迅捷与铁蹄。",
                Brigade,
            ),
            ultimate(
                "奉军入关",
                "生成三支 3/3 迅捷新编旅。有兵工厂时，它们还获得铁蹄。",
                Invasion,
            ),
        ],
        "护国军政府" => [
            plus(
                "筹集军饷",
                "获得 1 枚财富。增加影响力后若对方影响力仍较高，改为 2 枚。",
                Supplies,
            ),
            minus(
                "千里驰援",
                "重置一支己方军队。它本回合力量 +3，获得迅捷与铁蹄。生成一支 2/2 护国军。",
                Raid,
            ),
            ultimate(
                "讨逆檄文",
                "横置全部敌方单位。对方失去 5 点统治力。",
                Manifesto,
            ),
        ],
        "地方议会" => [
            plus("安抚乡里", "恢复 1 点统治力。", Relief),
            minus("联乡自保", "生成三支 1/1 民团，恢复 1 点统治力。", Militia),
            ultimate(
                "八桂出师",
                "生成四支 1/1 民团。本回合己方民团与地方民团力量 +2，获得迅捷与铁蹄，地方民团失去守军。",
                Federation,
            ),
        ],
        "国会" => [
            plus(
                "预算审议",
                "恢复 1 点统治力。若有己方政策，改为抽 1 张牌。",
                Budget,
            ),
            minus(
                "护宪议决",
                "生成两支 2/3 议会卫队。有己方政策时，它们各有 3 点力量。",
                Parliament,
            ),
            ultimate("不信任案", "解散对方组织。对方失去 7 点统治力。", Censure),
        ],
        "北京大学" => [
            plus(
                "开设讲坛",
                "影响力升至 3 点或以上时，生成一名 1/1 学生。",
                Lecture,
            ),
            minus("联名通电", "对方失去 2 点统治力，抽 1 张牌。", Telegram),
            ultimate(
                "全国学潮",
                "对方失去 5 点统治力，每名己方学生再使其失去 1 点。",
                Protest,
            ),
        ],
        "广州市政厅" => [
            plus(
                "开辟商埠",
                "恢复 1 点统治力。本回合发动过城市能力时，改为抽 1 张牌。",
                Commerce,
            ),
            minus(
                "维持治安",
                "生成一支 2/2 警卫。本回合发动过城市能力时，改为两支。",
                Patrol,
            ),
            ultimate(
                "全粤动员",
                "生成两支 4/4 警戒粤军第一师。己方每有一座已发动过能力的城市，对方失去 1 统治力，最多 5 点。",
                Guangdong,
            ),
        ],
        "广西省政府" => [
            plus("筹集军费", "获得 1 枚财富。", Treasury),
            minus("整编第七军", "生成一支 3/4 第七军。", Seventh),
            ultimate(
                "挥师北伐",
                "生成两支 3/4 第七军。它们本回合获得迅捷与铁蹄。",
                NorthernExpedition,
            ),
        ],
        _ => unreachable!(),
    }
}

impl Duel {
    pub(crate) fn influence_block(&self, i: usize, skill: OrgSkill) -> Option<Card> {
        let p = &self.p[i];
        if p.org == 0 {
            return Some("组织尚未成立");
        }
        if p.org_used {
            return Some("本回合已发动组织技能");
        }
        if p.org + skill.change < 0 {
            return Some("影响力不足");
        }
        if p.org + skill.change > 8 {
            return Some("影响力已满");
        }
        if i != self.active
            || i != self.actor
            || !matches!(self.phase, Main | Second)
            || !self.stack.is_empty()
        {
            return Some("仅限己方主阶段");
        }
        match skill.effect {
            Recall if self.p[1 - i].units.is_empty() => Some("没有敌方单位"),
            Raid if !p.units.iter().any(|u| army(u.card)) => Some("没有己方军队"),
            _ => None,
        }
    }

    pub(super) fn influence_choices(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let p = &self.p[self.actor];
        if p.org == 0 || p.org_used {
            return;
        }
        let e = &self.p[1 - self.actor];
        for (k, s) in org_skills(p.faction).into_iter().enumerate() {
            if self.influence_block(self.actor, s).is_some() {
                continue;
            }
            let mut offer = |v: Option<&Unit>| {
                let target = v.map_or_else(String::new, |v| format!(" → {} #{}", v.card, v.id));
                let label = format!("{} · {} {:+}{}", ORGS[p.faction], s.name, s.change, target);
                add(
                    "influence",
                    k,
                    v.map_or(0, |u| u.id),
                    label,
                    self.influence_priority(s, v),
                )
            };
            match s.effect {
                Recall => e.units.iter().for_each(|v| offer(Some(v))),
                Raid => p
                    .units
                    .iter()
                    .filter(|v| army(v.card))
                    .for_each(|v| offer(Some(v))),
                _ => offer(None),
            }
        }
    }

    fn influence_priority(&self, s: OrgSkill, target: Option<&Unit>) -> i32 {
        let p = &self.p[self.actor];
        let e = &self.p[1 - self.actor];
        if (s.effect == Lobby && e.life <= 1) || (s.effect == Telegram && e.life <= 2) {
            return 140;
        }
        if s.change == -7 {
            return 108;
        }
        // Play ordinary cards before choosing whether to bank influence or
        // spend it. Keep the organization alive unless an emergency calls.
        let danger = p.life <= 7 || e.units.len() > p.units.len() + 1;
        if s.change > 0 {
            if p.pile.is_empty()
                && ((s.effect == Budget && p.assets.iter().any(|&c| policy(c)))
                    || (s.effect == Commerce && p.sites_used > 0))
            {
                return -1;
            }
            return if p.org == 1 {
                76
            } else if p.org >= 5 && !danger {
                30
            } else {
                12
            };
        }

        let value = match s.effect {
            Recall => 2 * e.power(target.unwrap()) + i32::from(target.unwrap().generated) * 2,
            Raid if self.phase == Second => return -1,
            Raid => p.power(target.unwrap()) + if target.unwrap().fresh { 4 } else { 0 },
            Brigade if p.has_factory() => 7,
            Patrol if p.sites_used > 0 => 6,
            Telegram if e.life <= 4 => 10,
            _ => 2,
        };
        if p.org == 3 && !danger {
            return 3;
        }
        if danger {
            return 55 + value;
        }
        if p.org >= 5 || p.builds_influence() {
            return 6 + value;
        }
        14 + value
    }

    pub(super) fn recall_unit(&mut self, i: usize, id: usize) {
        let p = &mut self.p[i];
        let k = p.units.iter().position(|v| v.id == id).unwrap();
        let u = p.units.remove(k);
        if !u.generated {
            p.hand.push(u.card);
        }
    }

    pub(super) fn use_influence(&mut self, index: usize, target: usize) {
        let i = self.actor;
        let j = 1 - i;
        let f = self.p[i].faction;
        let skill = org_skills(f)[index];
        self.p[i].org_used = true;
        let from = self.p[i].org;
        let to = from + skill.change;
        let target_name = [i, j]
            .iter()
            .find_map(|&side| self.p[side].unit(target))
            .map_or_else(String::new, |v| format!(" → {} #{}", v.card, v.id));
        self.note(
            i,
            format!(
                "{} · {}{target_name}，影响力 {from} → {to}",
                ORGS[f], skill.name
            ),
        );
        if skill.change < 0 {
            self.weaken(i, -skill.change);
        } else {
            self.add_influence(i, skill.change);
        }
        if self.winner.is_some() {
            return;
        }
        match skill.effect {
            Drill if !self.p[i].has("学员") => self.spawn(i, "学员", false),
            Drill => {
                for u in self.p[i].units.iter_mut().filter(|u| u.card == "学员") {
                    u.boost += 1;
                    u.grant_haste();
                }
            }
            Infantry | Offensive => {
                for _ in 0..2 {
                    self.deploy(i, "北洋步兵", false, true);
                    self.p[i].units.last_mut().unwrap().grant_haste();
                }
                if skill.effect == Offensive {
                    for u in self.p[i].units.iter_mut().filter(|u| army(u.card)) {
                        u.boost += 2;
                        u.grant_haste();
                        u.breakthrough = true;
                    }
                }
            }
            Capital => self.p[i].wealth += 1,
            Escort => {
                self.pair(i, "警卫");
                self.p[i].wealth += 2;
            }
            Embargo => {
                self.recover_authority(i, 6);
                self.lose_authority(j, 6);
            }
            Rally => self.spawn(i, "民兵", true),
            Uprising => {
                self.deploy(i, "革命军", false, true);
                self.pair(i, "民兵");
            }
            Revolution => {
                for _ in 0..3 {
                    self.deploy(i, "革命军", false, true);
                }
                for u in self.p[i].units.iter_mut().filter(|u| u.card == "革命军") {
                    u.grant_haste();
                    u.breakthrough = true;
                }
            }
            Lobby => self.lose_authority(j, 1),
            Recall => {
                self.recall_unit(j, target);
                self.deploy(i, "参战军", false, true);
            }
            Cabinet => {
                while let Some(v) = self.p[j].units.last() {
                    self.recall_unit(j, v.id);
                }
                for _ in 0..2 {
                    self.deploy(i, "参战军", false, true);
                }
            }
            Labor => self.spawn(i, "工兵", false),
            Brigade | Invasion => {
                let factory = self.p[i].has_factory();
                for _ in 0..if skill.effect == Invasion { 3 } else { 1 } {
                    self.spawn(i, "新编旅", false);
                    let unit = self.p[i].units.last_mut().unwrap();
                    if skill.effect == Invasion || factory {
                        unit.grant_haste();
                    }
                    unit.breakthrough = factory;
                }
            }
            Supplies => self.p[i].wealth += if self.p[j].org > self.p[i].org { 2 } else { 1 },
            Raid => {
                let u = self.p[i].get(target).unwrap();
                u.tapped = false;
                u.grant_haste();
                u.boost += 3;
                u.breakthrough = true;
                self.spawn(i, "护国军", false);
            }
            Manifesto => {
                for v in &mut self.p[j].units {
                    v.tapped = true
                }
                self.lose_authority(j, 5);
            }
            Relief => self.recover_authority(i, 1),
            Militia => {
                for _ in 0..3 {
                    self.spawn(i, "民团", false)
                }
                self.recover_authority(i, 1);
            }
            Federation => {
                for _ in 0..4 {
                    self.spawn(i, "民团", false)
                }
                for u in self.p[i]
                    .units
                    .iter_mut()
                    .filter(|u| matches!(u.card, "民团" | "地方民团"))
                {
                    u.sortie = u.card == "地方民团";
                    u.grant_haste();
                    u.boost += 2;
                    u.breakthrough = true;
                }
            }
            Budget if self.p[i].assets.iter().any(|&c| policy(c)) => self.draw(i, Some(skill.name)),
            Budget => self.recover_authority(i, 1),
            Parliament => {
                for _ in 0..2 {
                    self.deploy(i, "议会卫队", false, true);
                }
            }
            Censure => {
                self.weaken(j, 8);
                self.lose_authority(j, 7);
            }
            Lecture => {
                if self.p[i].org >= 3 {
                    self.spawn(i, "学生", false)
                }
            }
            Telegram => {
                self.lose_authority(j, 2);
                self.draw(i, Some(skill.name));
            }
            Protest => {
                let students = self.p[i].units.iter().filter(|v| v.card == "学生").count();
                self.lose_authority(j, 5 + students as i32);
            }
            Commerce if self.p[i].sites_used > 0 => self.draw(i, Some(skill.name)),
            Commerce => self.recover_authority(i, 1),
            Patrol if self.p[i].sites_used > 0 => self.pair(i, "警卫"),
            Patrol => self.spawn(i, "警卫", false),
            Treasury => self.p[i].wealth += 1,
            Seventh => self.deploy(i, "第七军", false, true),
            NorthernExpedition => {
                for _ in 0..2 {
                    self.deploy(i, "第七军", false, true);
                    let u = self.p[i].units.last_mut().unwrap();
                    u.grant_haste();
                    u.breakthrough = true;
                }
            }
            Guangdong => {
                for _ in 0..2 {
                    self.deploy(i, "粤军第一师", false, true);
                }
                let damage = self.p[i].spent_sites.count_ones().min(5) as i32;
                self.note(
                    i,
                    format!("全粤动员 · 两支粤军第一师登场，对方失去 {damage} 统治力"),
                );
                self.lose_authority(j, damage);
            }
        }
    }
}
