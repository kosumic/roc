//! Each defender guards at most one attacker. Lock the fact of being
//! blocked at declaration, but look up surviving defenders after responses.
//! Damage can then be divided freely. No instant can interrupt assignment.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DamageStep {
    Single,
    First,
    Normal,
}

impl DamageStep {
    pub(super) fn power(self, player: &Player, unit: &Unit) -> i32 {
        let power = player.power(unit).max(0);
        match self {
            Self::Single => power,
            Self::First => unit.strikes(power)[0],
            Self::Normal => unit.strikes(power)[1],
        }
    }
}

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

    // A blocker that can finish the attacker early only needs to survive
    // the first strike. Otherwise it must withstand both hits on its own.
    pub(super) fn stops_without_loss(&self, attacker: &Unit, power: i32, air: bool) -> bool {
        let [first, normal] = attacker.strikes(power);
        let (mut early, mut total) = (0, 0);
        for v in self.units.iter().filter(|v| v.can_block(air)) {
            let [counter, hp] = self.block_stats(v);
            let [a, b] = v.strikes(counter);
            if hp > first {
                early += a;
            }
            if hp > first + normal {
                total += a + b;
            }
        }
        early >= attacker.health() || total >= attacker.health()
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
        self.power > 0 && (self.guards.len() > 1 || (self.guards.len() == 1 && self.trample))
    }

    fn new(game: &Duel, unit: &Unit, step: DamageStep) -> Self {
        let attacking = &game.p[game.active];
        let defending = &game.p[1 - game.active];
        let power = step.power(attacking, unit);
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
            split
                .guards
                .push((v.id, if power > 0 { v.health() } else { 0 }));
            split.counter += step.power(defending, v);
            defense += v.health();
            protected |= game.prevents_damage(v);
        }
        if power == 0 {
            return split; // Surviving blockers can still deal damage this step.
        }
        // An organization lost in the first step is no longer a target.
        let target = unit.attack == 1 || defending.org > 0;
        // Only offer a direct allocation if enough damage exists to deal
        // lethal to every remaining blocker and still have a point left.
        split.trample = target && power > defense && attacking.breaks_through(unit);
        if split.guards.is_empty() {
            if target && (!unit.blocked || split.trample) {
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
    // A replay may stop while declarations are still editable. Withdraw
    // only the now-illegal selections. Confirmed attacks and blocks stand.
    pub(crate) fn replay_rules(&mut self, version: u8) {
        let upgrade = self.rules_version < 12 && version >= 12;
        self.rules_version = version;
        if !upgrade {
            return;
        }
        match self.phase {
            Attack => {
                let p = &mut self.p[self.active];
                let withdraw: Vec<_> = p
                    .units
                    .iter()
                    .filter(|u| u.attack != 0 && u.defender(p.org))
                    .map(|u| u.id)
                    .collect();
                for id in withdraw {
                    p.assign_attack(id, 0);
                }
            }
            Block => {
                let [a, b] = self.p.each_mut();
                let (attacking, defending) = if self.active == 0 { (a, b) } else { (b, a) };
                for v in &mut defending.units {
                    if let Some(u) = attacking.unit(v.guarding)
                        && !v.can_block(u.airborne(version))
                    {
                        v.guard(0);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn prevents_damage(&self, unit: &Unit) -> bool {
        self.rules_version >= 10 && unit.safe
    }

    /// Counterdamage in each step and overflow assuming no more responses.
    /// Use the player's allocation if available, otherwise the recommendation.
    pub(crate) fn strike_preview(&self, attacker: &Unit) -> Option<[i32; 3]> {
        let a = &self.p[self.active];
        let d = &self.p[1 - self.active];
        let [first, normal] = attacker.strikes(a.power(attacker));
        if self.rules_version < 11
            || (first == 0
                && !d
                    .blockers(attacker.id)
                    .any(|v| v.strikes(d.power(v))[0] > 0))
        {
            return None;
        }
        let recommended;
        let s = if self.phase == Assign {
            let s = self.splits.iter().find(|s| s.attacker == attacker.id)?;
            match self.damage_step {
                DamageStep::Single => return None,
                DamageStep::Normal => return Some([0, s.counter, s.direct]),
                DamageStep::First => s,
            }
        } else {
            recommended = Split::new(self, attacker, DamageStep::First);
            &recommended
        };
        let mut counter = 0;
        let mut spill = s.direct;
        if self.prevents_damage(attacker) || s.counter < attacker.health() {
            let mut defense = 0;
            for &(id, amount) in &s.guards {
                let v = d.unit(id).unwrap();
                let hp = v.health() - if self.prevents_damage(v) { 0 } else { amount };
                if hp > 0 {
                    defense += hp;
                    counter += v.strikes(d.power(v))[1];
                }
            }
            if a.breaks_through(attacker) {
                spill += (normal - defense).max(0);
            }
        }
        Some([s.counter, counter, spill])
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
            if let Some([first, normal, _]) = self.strike_preview(unit) {
                first + normal
            } else {
                enemy.blockers(unit.id).map(|v| enemy.power(v)).sum()
            }
        } else if let Some(attacker) = enemy.unit(unit.guarding) {
            // The final instant resolves directly into damage assignment.
            let boosts = self
                .stack
                .iter()
                .filter(|&&(_, card, id)| card == "穿插突击" && id == attacker.id)
                .count();
            let [first, normal] = attacker.strikes(enemy.power(attacker) + 2 * boosts as i32);
            let defenders = &self.p[self.actor];
            let early: i32 = defenders
                .blockers(attacker.id)
                .map(|v| v.strikes(defenders.power(v))[0])
                .sum();
            if early >= attacker.health() && !self.prevents_damage(attacker) {
                first
            } else {
                first + normal
            }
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

    // Do not spend the last ready interceptor before a lethal air raid.
    // A tapped enemy will normally untap before its next attack.
    pub(super) fn needs_air_cover(&self, unit: &Unit) -> bool {
        let p = &self.p[self.actor];
        let enemy = &self.p[1 - self.actor];
        unit.can_block(true)
            && enemy.units.iter().any(|u| {
                let raid = i32::from(u.card == "东北航空队" && p.org == 0);
                u.airborne(self.rules_version)
                    && raid < p.life
                    && raid + u.total_damage(enemy.power_for(u, true, false)) >= p.life
            })
            && !p
                .units
                .iter()
                .any(|v| v.id != unit.id && v.attack == 0 && v.can_block(true))
    }

    pub(super) fn offer_blocks(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let p = &self.p[self.actor];
        let e = &self.p[self.active];
        // Keep the original moves (including confirm) at their old indices
        // so a saved one-on-one game can be replayed without guessing ids.
        let mut extra = Vec::new();
        let available = |air| {
            p.units
                .iter()
                .filter(|v| v.guarding == 0 && v.can_block(air))
                .map(|v| v.total_damage(p.block_stats(v)[0]))
                .sum::<i32>()
        };
        for v in p.units.iter().filter(|v| v.can_block(false)) {
            let [block_power, block_health] = p.block_stats(v);
            if v.guarding != 0 {
                add("guard", v.id, 0, "取消阻挡".into(), -1);
            }
            for u in e
                .units
                .iter()
                .filter(|u| u.attack != 0 && u.id != v.guarding)
            {
                let air = u.airborne(self.rules_version);
                if air && !v.can_block(true) {
                    continue;
                }
                let [first, normal] = u.strikes(e.power(u));
                let power = first + normal;
                let [early, late] = v.strikes(block_power);
                let counter_power = early + if block_health > first { late } else { 0 };
                let can_survive =
                    block_health > first && (early >= u.health() || block_health > power);
                let mut defenders = p.blockers(u.id).peekable();
                let together = defenders.peek().is_some();
                if v.guarding == 0 && !together {
                    // Cover the aircraft first when another blocker can take the ground lane.
                    let scarce = air
                        && p.units
                            .iter()
                            .any(|g| g.guarding == 0 && g.can_block(false) && !g.can_block(true));
                    let score = power * 5
                        + if can_survive { 9 } else { -p.power(v) }
                        + if counter_power >= u.health() { 8 } else { 0 }
                        + if v.plunders() { counter_power } else { 0 }
                        + if scarce { 25 } else { 0 }
                        + if u.attack == 2 && p.org >= 7 { 30 } else { 0 };
                    add("guard", v.id, u.id, format!("阻挡{}", u.card), score);
                    continue;
                }
                let label = if v.guarding != 0 { "改挡" } else { "合挡" };
                let mut score = -1;
                if v.guarding == 0 {
                    let (mut counter, mut defense) = (0, 0);
                    for guard in defenders {
                        counter += guard.total_damage(p.power(guard));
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
                    if (need > 0 && available(air) >= need) || spill > 0 {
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

    pub(super) fn begin_damage(&mut self) {
        let a = &self.p[self.active];
        let d = &self.p[1 - self.active];
        let early = self.rules_version >= 11
            && (a
                .units
                .iter()
                .any(|u| u.attack != 0 && u.strikes(a.power(u))[0] > 0)
                || d.units.iter().any(|v| {
                    v.guarding != 0 && a.unit(v.guarding).is_some() && v.strikes(d.power(v))[0] > 0
                }));
        self.damage_step = if early {
            DamageStep::First
        } else {
            DamageStep::Single
        };
        if !self.pause_for_assignment() {
            self.combat();
        }
    }

    pub(super) fn recommend_damage(&mut self) {
        let a = &self.p[self.active];
        self.splits = a
            .units
            .iter()
            .filter(|u| u.attack != 0)
            .map(|u| Split::new(self, u, self.damage_step))
            .filter(|s| s.direct > 0 || s.counter > 0 || (!s.guards.is_empty() && s.power > 0))
            .collect();
    }

    /// Only stop for input when the current step has a real choice.
    pub(super) fn pause_for_assignment(&mut self) -> bool {
        self.recommend_damage();
        if self.splits.iter().any(Split::adjustable) {
            self.phase = Assign;
            true
        } else {
            false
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
