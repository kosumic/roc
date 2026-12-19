//! Printed abilities and effects currently applying to each unit. Use the
//! same declarations for combat, the public card catalogue and recruitment.
use super::*;

const VIGILANCE: Card = "警戒";
const HASTE: Card = "迅捷";
const LIFELINK: Card = "掠夺";
const FIRST_STRIKE: Card = "先攻";
const DOUBLE_STRIKE: Card = "连击";
const FLYING: Card = "空军";
const REACH: Card = "防空";
const DEFENDER: Card = "守军";
const NO_BLOCK: Card = "不能阻挡";

pub(crate) fn printed_keywords(card: Card) -> &'static [Card] {
    match card {
        "北洋步兵" | "李宗仁" | "粤军第一师" => &[VIGILANCE],
        "侦骑" | "冯玉祥" | "第四军" => &[HASTE],
        "张宗昌" => &[LIFELINK],
        "韩复榘" | "戴笠" => &[FIRST_STRIKE],
        "白崇禧" => &[DOUBLE_STRIKE],
        "东北航空队" => &[FLYING],
        "野战炮队" | "山地炮队" => &[REACH],
        "卫戍营" => &[DEFENDER, REACH],
        "地方民团" => &[DEFENDER],
        "敢死队" => &[NO_BLOCK],
        _ => &[],
    }
}

impl Unit {
    pub(super) fn plunders(&self) -> bool {
        printed_keywords(self.card).contains(&LIFELINK)
    }

    /// Power in the first and normal combat damage steps, if still fighting.
    pub(super) fn strikes(&self, power: i32) -> [i32; 2] {
        let keywords = printed_keywords(self.card);
        if keywords.contains(&DOUBLE_STRIKE) {
            [power, power]
        } else if keywords.contains(&FIRST_STRIKE) {
            [power, 0]
        } else {
            [0, power]
        }
    }

    pub(super) fn total_damage(&self, power: i32) -> i32 {
        self.strikes(power).iter().sum()
    }

    pub(super) fn vigilant(&self) -> bool {
        self.rallied || printed_keywords(self.card).contains(&VIGILANCE)
    }

    pub(super) fn defender(&self, influence: i32) -> bool {
        printed_keywords(self.card).contains(&DEFENDER)
            && !(self.card == "地方民团" && (influence > 0 || self.sortie))
    }

    pub(super) fn can_attack(&self, rules: u8, influence: i32) -> bool {
        !self.tapped && !self.fresh && (rules < 12 || !self.defender(influence))
    }

    pub(super) fn airborne(&self, rules: u8) -> bool {
        rules >= 12 && printed_keywords(self.card).contains(&FLYING)
    }

    pub(super) fn can_block(&self, air: bool) -> bool {
        let keywords = printed_keywords(self.card);
        !self.tapped
            && !keywords.contains(&NO_BLOCK)
            && (!air || keywords.contains(&FLYING) || keywords.contains(&REACH))
    }

    pub(super) fn grant_haste(&mut self) {
        self.fresh = false;
        self.granted_haste = true;
    }

    pub(super) fn innate_haste(&self) -> bool {
        printed_keywords(self.card).contains(&HASTE)
    }
}

impl Player {
    /// Re-evaluate when an attacker is assigned or withdrawn. Once confirmed,
    /// the choice stands even if a response subsequently removes an attacker.
    pub(super) fn assign_attack(&mut self, id: usize, target: usize) {
        self.get(id).unwrap().attack = target;
        let defend = self.has("冯国璋");
        let coordinate = self.has("吴佩孚");
        let flank = self.pending == Some("分进合击");
        if !coordinate
            && !defend
            && !flank
            && FACTIONS[self.faction] != "新桂系"
            && !self.has("第七军")
        {
            return;
        }
        // Resting units (index 0) never contribute to either attack.
        let mut counts = [0; 3];
        for u in &self.units {
            if u.attack != 0 && army(u.card) {
                counts[u.attack] += 1;
            }
        }
        for u in &mut self.units {
            u.joint = counts[u.attack] >= 2 && army(u.card);
            u.flanking = flank && u.joint;
            u.rallied = defend
                && u.attack == 2
                && army(u.card)
                && !printed_keywords(u.card).contains(&VIGILANCE);
        }
        if coordinate && let Some(u) = self.units.iter_mut().find(|u| u.joint && !u.vigilant()) {
            u.rallied = true;
        }
    }

    pub(crate) fn keywords(&self, u: &Unit) -> Vec<Card> {
        let mut names = printed_keywords(u.card).to_vec();
        if !u.defender(self.org) {
            names.retain(|&k| k != DEFENDER);
        }
        if u.rallied {
            names.push(VIGILANCE);
        }
        if u.granted_haste && !u.innate_haste() {
            names.push(HASTE);
        }
        if self.breaks_through(u) {
            names.push("铁蹄");
        }
        if u.safe {
            names.push("保护");
        }
        if u.temporary {
            names.push("临时");
        }
        names
    }
}
