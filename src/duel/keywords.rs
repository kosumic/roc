//! Printed abilities and effects currently applying to each unit. Use the
//! same declarations for combat, the public card catalogue and recruitment.
use super::*;

const VIGILANCE: Card = "警戒";
const HASTE: Card = "迅捷";
const NO_BLOCK: Card = "不能阻挡";

pub(crate) fn printed_keywords(card: Card) -> &'static [Card] {
    match card {
        "北洋步兵" | "李宗仁" | "粤军第一师" => &[VIGILANCE],
        "侦骑" | "冯玉祥" | "第四军" => &[HASTE],
        "敢死队" => &[NO_BLOCK],
        _ => &[],
    }
}

impl Unit {
    pub(super) fn vigilant(&self) -> bool {
        self.rallied || printed_keywords(self.card).contains(&VIGILANCE)
    }

    pub(super) fn can_block(&self) -> bool {
        !self.tapped && !printed_keywords(self.card).contains(&NO_BLOCK)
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
