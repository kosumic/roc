//! Each defender guards at most one attacker. Lock the fact of being
//! blocked at declaration, but look up surviving defenders after responses.
//! Damage can then be divided freely. No instant can interrupt assignment.
use super::*;

impl Unit {
    pub(crate) fn health(&self) -> i32 {
        stats(self.card).1 + self.defense_bonus - self.damage
    }
    fn blocking_bonus(&self) -> i32 {
        if self.card == "地方民团" { 2 } else { 0 }
    }
    pub(super) fn guard(&mut self, attacker: usize) {
        self.guarding = attacker;
        self.defense_bonus = if attacker == 0 {
            0
        } else {
            self.blocking_bonus()
        };
    }
}

impl Player {
    fn blockers(&self, attacker: usize) -> impl Iterator<Item = &Unit> {
        self.units.iter().filter(move |v| v.guarding == attacker)
    }

    // Each blocker must survive even if the attacker concentrates every
    // point on it. Only then is a combined kill free of casualties.
    pub(super) fn stops_without_loss(&self, attacker: &Unit, power: i32) -> bool {
        self.units
            .iter()
            .filter(|v| v.can_block())
            .map(|v| self.block_stats(v))
            .filter_map(|[counter, hp]| (hp > power).then_some(counter))
            .sum::<i32>()
            >= attacker.health()
    }

    // The defender picker and the AI both need the stats after declaration.
    pub(crate) fn block_stats(&self, unit: &Unit) -> [i32; 2] {
        [
            self.power_for(unit, false, true),
            stats(unit.card).1 + unit.blocking_bonus() - unit.damage,
        ]
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Split {
    pub attacker: usize,
    pub power: i32,
    /// Defender id and assigned damage. Zero is allowed for any blocker.
    pub guards: Vec<(usize, i32)>,
    pub counter: i32,
    pub direct: i32,
    pub trample: bool,
}
impl Split {
    pub(crate) fn remaining(&self) -> i32 {
        if self.guards.is_empty() {
            return 0; // No assignment for a blocked, non-trampling attacker.
        }
        self.power - self.direct - self.guards.iter().map(|x| x.1).sum::<i32>()
    }
    fn can_pass(&self, defending: &Player) -> bool {
        self.trample
            && self
                .guards
                .iter()
                .all(|&(id, n)| n >= defending.unit(id).unwrap().health())
    }
    pub(crate) fn adjustable(&self) -> bool {
        self.guards.len() > 1 || (self.guards.len() == 1 && self.trample)
    }

    fn new(game: &Duel, unit: &Unit) -> Self {
        let attacking = &game.p[game.active];
        let defending = &game.p[1 - game.active];
        let power = attacking.power(unit).max(0);
        let mut split = Split {
            attacker: unit.id,
            power,
            guards: Vec::new(),
            counter: 0,
            direct: 0,
            trample: false,
        };
        // Trample checks the amount assigned, before Protection prevents it.
        let mut defense = 0;
        let mut protected = false;
        for v in defending.blockers(unit.id) {
            split.guards.push((v.id, v.health()));
            split.counter += defending.power(v).max(0);
            defense += v.health();
            protected |= game.prevents_damage(v);
        }
        // Only offer a direct allocation if enough damage exists to deal
        // lethal to every remaining blocker and still have a point left.
        split.trample = power > defense && attacking.breaks_through(unit);
        if split.guards.is_empty() {
            if !unit.blocked || split.trample {
                split.direct = power;
            }
        } else if split.trample {
            split.direct = power - defense;
        } else if split.guards.len() == 1 || (power >= defense && !protected) {
            split.guards[0].1 += power - defense;
        } else {
            split.recommend(game);
        }
        split
    }

    // A small knapsack over the attacker's power avoids enumerating all
    // partitions. Use only public information. The human can change every point.
    fn recommend(&mut self, game: &Duel) {
        let defending = &game.p[1 - game.active];
        let budget = self.power as usize;
        let mut best = vec![(0, Vec::new()); budget + 1];
        let mut fallback = None;
        for (k, &(id, health)) in self.guards.iter().enumerate() {
            let v = defending.unit(id).unwrap();
            if game.prevents_damage(v) {
                continue;
            }
            fallback.get_or_insert(k);
            let value = 2 * defending.power(v)
                + health
                + if legend(v.card) { 6 } else { 0 }
                + if unit_ability(v.card).is_some() { 2 } else { 0 };
            let cost = health as usize;
            for n in (cost..=budget).rev() {
                let score = best[n - cost].0 + value;
                if score > best[n].0 {
                    let mut picks = best[n - cost].1.clone();
                    picks.push(k);
                    best[n] = (score, picks);
                }
            }
        }
        for (k, (_, damage)) in self.guards.iter_mut().enumerate() {
            if !best[budget].1.contains(&k) {
                *damage = 0;
            }
        }
        let rest = self.remaining();
        let extra = self
            .guards
            .iter()
            .position(|&(id, damage)| {
                damage == 0 && !game.prevents_damage(defending.unit(id).unwrap())
            })
            .or(fallback)
            .unwrap_or(0);
        self.guards[extra].1 += rest;
    }
}

impl Duel {
    pub(super) fn prevents_damage(&self, unit: &Unit) -> bool {
        self.rules_version >= 10 && unit.safe
    }

    pub(super) fn protection_score(&self, unit: &Unit) -> i32 {
        // Check the latest response first. Do not spend a second copy unless
        // an opponent has targeted this unit above the pending Protection.
        for &(owner, card, target) in self.stack.iter().rev() {
            if target == unit.id {
                if owner != self.actor {
                    return 50;
                }
                if card == "严明军纪" {
                    return -1;
                }
            }
        }
        if self.return_to != Block || self.rules_version < 10 {
            return -1;
        }
        let enemy = &self.p[1 - self.actor];
        let incoming = if unit.attack != 0 {
            enemy.blockers(unit.id).map(|v| enemy.power(v)).sum()
        } else if let Some(attacker) = enemy.unit(unit.guarding) {
            // The final instant resolves directly into damage assignment.
            let boosts = self
                .stack
                .iter()
                .filter(|&&(_, card, id)| card == "穿插突击" && id == attacker.id)
                .count();
            enemy.power(attacker) + 2 * boosts as i32
        } else {
            return -1;
        };
        if incoming >= unit.health() {
            25 + self.p[self.actor].power(unit)
                + unit.health()
                + if legend(unit.card) { 6 } else { 0 }
        } else {
            -1
        }
    }

    pub(super) fn offer_blocks(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let p = &self.p[self.actor];
        let e = &self.p[self.active];
        // Keep the original moves (including confirm) at their old indices
        // so a saved one-on-one game can be replayed without guessing ids.
        let mut extra = Vec::new();
        let available: i32 = p
            .units
            .iter()
            .filter(|v| v.can_block() && v.guarding == 0)
            .map(|v| p.block_stats(v)[0])
            .sum();
        for v in p.units.iter().filter(|v| v.can_block()) {
            let [block_power, block_health] = p.block_stats(v);
            if v.guarding != 0 {
                add("guard", v.id, 0, "取消阻挡".into(), -1);
            }
            for u in e
                .units
                .iter()
                .filter(|u| u.attack != 0 && u.id != v.guarding)
            {
                let power = e.power(u);
                let can_survive = block_health > power;
                let mut defenders = p.blockers(u.id).peekable();
                let together = defenders.peek().is_some();
                if v.guarding == 0 && !together {
                    let score = power * 5
                        + if can_survive { 9 } else { -p.power(v) }
                        + if block_power >= u.health() { 8 } else { 0 }
                        + if u.attack == 2 && p.org >= 7 { 30 } else { 0 };
                    add("guard", v.id, u.id, format!("阻挡{}", u.card), score);
                    continue;
                }
                let label = if v.guarding != 0 { "改挡" } else { "合挡" };
                let mut score = -1;
                if v.guarding == 0 {
                    let (mut counter, mut defense) = (0, 0);
                    for guard in defenders {
                        counter += p.power(guard);
                        defense += guard.health();
                    }
                    let need = u.health() - counter;
                    let spill = if e.breaks_through(u) {
                        (power - defense).max(0)
                    } else {
                        0
                    };
                    // Cover unblocked attackers first. Commit additional units
                    // for a reachable kill or to absorb overflow, never in a loop.
                    if (need > 0 && available >= need) || spill > 0 {
                        score = 3
                            + block_power.min(need.max(0))
                            + if can_survive { 4 } else { 0 }
                            + if spill > 0 { 4 } else { 0 }
                            - if !can_survive && legend(v.card) && !legend(u.card) {
                                9
                            } else {
                                0
                            };
                    }
                }
                extra.push((v.id, u.id, format!("{label}{}", u.card), score));
            }
        }
        add("defend", 0, 0, "完成阻挡".into(), 0);
        for (guard, attacker, label, score) in extra {
            add("guard", guard, attacker, label, score);
        }
    }

    pub(super) fn declare_blocks(&mut self) {
        let i = self.actor;
        let mut report = Vec::new();
        let [left, right] = self.p.each_mut();
        let (defending, attacking) = if i == 0 { (left, right) } else { (right, left) };
        for u in attacking.units.iter_mut().filter(|u| u.attack != 0) {
            let guards: Vec<_> = defending
                .blockers(u.id)
                .map(|v| format!("{}#{}", v.card, v.id))
                .collect();
            u.blocked = !guards.is_empty();
            if u.blocked {
                report.push(format!(
                    "{}{}{}#{}",
                    guards.join("、"),
                    if guards.len() > 1 { "合挡" } else { "阻挡" },
                    u.card,
                    u.id
                ));
            }
        }
        self.note(
            i,
            if report.is_empty() {
                "放弃阻挡".into()
            } else {
                report.join("，")
            },
        );
        self.phase = React;
        self.return_to = Block;
        self.actor = self.active;
        self.passed = false;
    }

    pub(super) fn prepare_damage(&mut self) {
        let a = &self.p[self.active];
        self.splits = a
            .units
            .iter()
            .filter(|u| u.attack != 0)
            .map(|u| Split::new(self, u))
            .collect();
        if self.splits.iter().any(Split::adjustable) {
            self.phase = Assign;
        } else {
            self.combat();
        }
    }

    pub(super) fn offer_damage(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let defending = &self.p[1 - self.active];
        let mut complete = true;
        for s in self.splits.iter().filter(|s| s.adjustable()) {
            let spare = s.remaining();
            complete &= spare == 0;
            for &(id, n) in &s.guards {
                if n > 0 {
                    add("take", s.attacker, id, "收回 1 点".into(), -1);
                }
                if spare > 0 {
                    add("assign", s.attacker, id, "分配 1 点".into(), -1);
                }
            }
            if s.direct > 0 {
                add("take", s.attacker, 0, "收回 1 点".into(), -1);
            }
            if spare > 0 && s.can_pass(defending) {
                add("assign", s.attacker, 0, "分配 1 点".into(), -1);
            }
        }
        add("suggest", 0, 0, "恢复推荐".into(), 0);
        if complete {
            add("damage", 0, 0, "结算伤害".into(), 1);
        }
    }

    pub(super) fn adjust_damage(&mut self, attacker: usize, target: usize, delta: i32) {
        let s = self
            .splits
            .iter_mut()
            .find(|s| s.attacker == attacker)
            .unwrap();
        if target == 0 {
            s.direct += delta;
        } else {
            s.guards.iter_mut().find(|x| x.0 == target).unwrap().1 += delta;
            // Reclaim all overflow if this edit leaves a blocker alive.
            if s.direct > 0 && !s.can_pass(&self.p[1 - self.active]) {
                s.direct = 0;
            }
        }
    }
}
