use super::*;

fn attacking(attackers: &[Card], defenders: &[Card]) -> (Duel, Vec<usize>, Vec<usize>) {
    let mut g = scenario(0, vec![]);
    g.p[1].hand.clear();
    for &card in attackers {
        g.spawn(0, card, false);
    }
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    // Fresh defenders are eligible. Tapped defenders and 敢死队 are not.
    for &card in defenders {
        g.spawn(1, card, false);
    }
    let a = g.p[0].units.iter().map(|u| u.id).collect::<Vec<_>>();
    let d = g.p[1].units.iter().map(|u| u.id).collect::<Vec<_>>();
    act(&mut g, "combat", 0, 0);
    for &id in &a {
        act(&mut g, "aim", id, 1);
    }
    act(&mut g, "charge", 0, 0);
    (g, a, d)
}

fn offered(g: &Duel, kind: Card, from: usize, to: usize) -> bool {
    g.choices()
        .iter()
        .any(|m| m.0 == kind && m.1 == from && m.2 == to)
}
fn both_pass(g: &mut Duel) {
    act(g, "pass", 0, 0);
    act(g, "pass", 0, 0);
}
fn ai_move(g: &mut Duel) {
    let moves = g.choices();
    g.apply(&moves[recommended(&moves).unwrap()]);
}
fn reclaim(g: &mut Duel, a: usize, d: usize) {
    while offered(g, "take", a, d) {
        act(g, "take", a, d);
    }
}

fn battle(name: Card) -> Duel {
    let lesson = BATTLES.iter().position(|b| b.name == name).unwrap();
    Duel::practice(PRESETS + lesson).unwrap()
}

#[test]
fn only_aircraft_and_ready_anti_air_can_intercept_an_air_raid() {
    let (mut g, a, d) = attacking(
        &["东北航空队", "野战炮队"],
        &["北洋步兵", "东北航空队", "野战炮队", "山地炮队", "敢死队"],
    );
    g.p[1].get(d[2]).unwrap().tapped = true;
    for &id in &[d[1], d[3]] {
        assert!(offered(&g, "guard", id, a[0]));
        assert!(offered(&g, "guard", id, a[1]));
    }
    for &id in &[d[0], d[2], d[4]] {
        assert!(!offered(&g, "guard", id, a[0]));
    }
    // Reach neither grants evasion nor lets a ground unit join an aerial block.
    act(&mut g, "guard", d[0], a[1]);
    act(&mut g, "guard", d[3], a[1]);
    act(&mut g, "guard", d[3], a[0]);
    assert!(!offered(&g, "guard", d[0], a[0]));
    act(&mut g, "guard", d[1], a[0]);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    assert!(g.p[0].unit(a[0]).is_none());
    assert_eq!(g.p[1].life, 19); // The attack trigger happens before blocks.
}

#[test]
fn the_last_gun_stays_ready_for_a_lethal_raid_even_if_the_plane_is_tapped() {
    let mut g = scenario(0, vec![]);
    g.spawn(0, "山地炮队", false);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.spawn(1, "东北航空队", false);
    g.p[1].units[0].tapped = true;
    g.p[0].life = 6; // One on declaration and five in combat.
    act(&mut g, "combat", 0, 0);
    ai_move(&mut g);
    assert_eq!(g.p[0].units[0].attack, 0);
    assert!(!g.p[0].units[0].tapped);
}

#[test]
fn aircraft_can_attack_an_organization_over_ground_units_and_still_be_recalled() {
    let mut g = scenario(4, vec![]);
    g.spawn(0, "东北航空队", false);
    g.spawn(1, "护国第一军", false);
    g.spawn(1, "直系混成旅", false);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.p[1].org = 8;
    let air = g.p[0].units[0].id;
    act(&mut g, "combat", 0, 0);
    ai_move(&mut g);
    assert_eq!(g.p[0].unit(air).unwrap().attack, 2);
    act(&mut g, "charge", 0, 0);
    assert_eq!(g.p[1].org, 7);
    assert!(!g.choices().iter().any(|m| m.0 == "guard"));
    act(&mut g, "defend", 0, 0);
    let mut recalled = g.clone();
    both_pass(&mut g);
    assert_eq!((g.p[1].org, g.p[1].life), (2, 20));

    recalled.p[1].hand = vec!["撤军"];
    recalled.p[1].wealth = 2;
    act(&mut recalled, "pass", 0, 0);
    act(&mut recalled, "play", 0, air);
    both_pass(&mut recalled);
    assert!(recalled.p[0].hand.contains(&"东北航空队"));
    assert_eq!((recalled.p[1].org, recalled.p[1].life), (7, 20));
}

#[test]
fn the_air_lesson_allows_covering_both_lanes_or_trading_for_the_column() {
    let mut g = battle("空军");
    let id = |side: usize, card| g.p[side].units.iter().find(|u| u.card == card).unwrap().id;
    let (gun, militia) = (id(0, "山地炮队"), id(0, "地方民团"));
    let (air, tank) = (id(1, "东北航空队"), id(1, "装甲车队"));
    assert!(!offered(&g, "guard", militia, air));
    let mut trade = g.clone();
    ai_move(&mut g);
    ai_move(&mut g);
    assert_eq!(g.p[0].unit(gun).unwrap().guarding, air);
    assert_eq!(g.p[0].unit(militia).unwrap().guarding, tank);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert_eq!(g.p[0].life, 17);
    assert_eq!(g.p[1].unit(air).unwrap().health(), 1);

    act(&mut trade, "guard", gun, tank);
    act(&mut trade, "defend", 0, 0);
    both_pass(&mut trade);
    assert_eq!(trade.p[0].life, 12);
    assert!(trade.p[1].unit(tank).is_none() && trade.p[0].unit(militia).is_some());
}

#[test]
fn defenders_cannot_attack_either_target_but_the_garrison_can_intercept() {
    let mut g = scenario(5, vec!["卫戍营"]);
    g.p[1].org = 3;
    act(&mut g, "skill", 0, 0);
    act(&mut g, "play", 0, 0);
    let guard = g.p[0].units[0].id;
    let skills = g.p[0].keywords(g.p[0].unit(guard).unwrap());
    assert!(["迅捷", "守军", "防空"].iter().all(|k| skills.contains(k)));
    act(&mut g, "combat", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "aim"));

    let (mut g, a, d) = attacking(&["东北航空队"], &["卫戍营"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert_eq!(g.p[1].life, 19);
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 2);
}

#[test]
fn the_defender_lesson_rewards_blocking_then_founding_an_organization() {
    let mut g = battle("守军");
    let p = &g.p[0];
    let militia = p.units.iter().find(|u| u.card == "地方民团").unwrap().id;
    let guard = p.units.iter().find(|u| u.card == "警卫").unwrap().id;
    let gun = g.p[1].units.iter().find(|u| u.attack != 0).unwrap().id;
    act(&mut g, "guard", militia, gun);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert_eq!(g.p[0].unit(militia).unwrap().health(), 1);
    assert_eq!(g.p[1].unit(gun).unwrap().health(), 2);
    act(&mut g, "end", 0, 0);
    let mut rush = g.clone();
    act(&mut rush, "combat", 0, 0);
    assert!(offered(&rush, "aim", guard, 1));
    assert!(!offered(&rush, "aim", militia, 1));

    let city_hall = g.p[0].hand.iter().position(|&c| c == "广州市政厅").unwrap();
    act(&mut g, "play", city_hall, 0);
    assert!(
        !g.p[0]
            .keywords(g.p[0].unit(militia).unwrap())
            .contains(&"守军")
    );
    act(&mut g, "combat", 0, 0);
    assert!(offered(&g, "aim", militia, 1));
    assert!(offered(&g, "aim", guard, 1));
}

#[test]
fn mobilization_releases_local_militia_even_when_the_assembly_dissolves() {
    let mut g = scenario(6, vec!["地方民团", "卫戍营"]);
    act(&mut g, "play", 0, 0);
    act(&mut g, "play", 0, 0);
    let (militia, guard) = (g.p[0].units[0].id, g.p[0].units[1].id);
    g.p[0].org = 7;
    act(&mut g, "influence", 2, 0);
    assert_eq!(g.p[0].org, 0);
    act(&mut g, "combat", 0, 0);
    assert!(offered(&g, "aim", militia, 1));
    assert!(!offered(&g, "aim", guard, 1));
    act(&mut g, "charge", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "combat", 0, 0);
    assert!(!offered(&g, "aim", militia, 1));
    assert!(!offered(&g, "aim", guard, 1));
    assert_eq!(
        g.choices()
            .iter()
            .filter(|m| m.0 == "aim" && m.2 == 1)
            .count(),
        4
    );
}

#[test]
fn resuming_an_unconfirmed_attack_only_withdraws_defenders() {
    let mut g = scenario(0, vec![]);
    for c in ["卫戍营", "北洋步兵", "地方民团"] {
        g.spawn(0, c, false);
    }
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    let ids: Vec<_> = g.p[0].units.iter().map(|u| u.id).collect();
    g.replay_rules(11);
    act(&mut g, "combat", 0, 0);
    for &id in &ids {
        act(&mut g, "aim", id, 1);
    }
    let mut committed = g.clone();
    act(&mut committed, "charge", 0, 0);
    for (game, life) in [(&mut g, 18), (&mut committed, 15)] {
        game.replay_rules(RULES_VERSION);
        if game.phase == Attack {
            act(game, "charge", 0, 0);
        }
        act(game, "defend", 0, 0);
        both_pass(game);
        assert_eq!(game.p[1].life, life);
    }
}

#[test]
fn a_saved_ground_block_is_rechecked_only_before_confirmation() {
    let (mut g, a, d) = attacking(&["东北航空队", "侦骑"], &["北洋步兵", "野战炮队", "民兵"]);
    g.replay_rules(11);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "guard", d[1], a[0]);
    act(&mut g, "guard", d[2], a[1]);
    let mut committed = g.clone();
    act(&mut committed, "defend", 0, 0);
    g.replay_rules(RULES_VERSION);
    assert_eq!(g.p[1].unit(d[0]).unwrap().guarding, 0);
    assert_eq!(g.p[1].unit(d[1]).unwrap().guarding, a[0]);
    assert_eq!(g.p[1].unit(d[2]).unwrap().guarding, a[1]);
    assert!(!offered(&g, "guard", d[0], a[0]));
    committed.replay_rules(RULES_VERSION);
    both_pass(&mut committed);
    act(&mut committed, "damage", 0, 0);
    assert!(committed.p[0].unit(a[0]).is_none());
}

#[test]
fn a_fallen_blocker_still_plunders_but_only_for_its_own_damage() {
    let g = battle("掠夺");
    assert_eq!(g.p[0].life, 18);
    let attacker = g.p[1].units[0].id;
    for (card, life) in [("张宗昌", 21), ("新编旅", 18)] {
        let mut trial = g.clone();
        let id = g.p[0].units.iter().find(|u| u.card == card).unwrap().id;
        act(&mut trial, "guard", id, attacker);
        act(&mut trial, "defend", 0, 0);
        both_pass(&mut trial);
        assert_eq!(trial.p[0].life, life);
        assert!(trial.p[0].unit(id).is_none() && trial.p[1].unit(attacker).is_none());
    }

    let (mut g, a, d) = attacking(&["直系混成旅", "野战炮队"], &["张宗昌", "警卫"]);
    g.p[1].life = 1;
    for &v in &d {
        act(&mut g, "guard", v, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    // Five counterdamage, of which only three restore Authority. This
    // cancels the unblocked battery's damage before checking for defeat.
    assert_eq!((g.p[1].life, g.winner), (1, None));
}

#[test]
fn plunder_counts_damage_to_units_and_trample_but_excludes_prevented_damage() {
    let (mut g, a, d) = attacking(&["张宗昌"], &["警卫", "民兵"]);
    for &v in &d {
        act(&mut g, "guard", v, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["穿插突击"];
    g.p[1].hand = vec!["严明军纪"];
    g.p[1].wealth = 2;
    act(&mut g, "play", 0, a[0]);
    act(&mut g, "play", 0, d[0]);
    both_pass(&mut g);
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    assert_eq!((g.p[0].life, g.p[1].life), (23, 18)); // 1 to militia, 2 to government
    assert!(g.p[0].units.is_empty() && g.p[1].has("警卫"));

    let (mut g, a, d) = attacking(&["警卫"], &["张宗昌"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["严明军纪"];
    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    assert_eq!(g.p[1].life, 20);
}

#[test]
fn first_strike_kills_before_retaliation_but_survivors_still_hit_back() {
    let mut g = battle("先攻");
    let (gun, target) = (g.p[0].units[0].id, g.p[1].units[0].id);
    act(&mut g, "guard", gun, target);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert!(g.p[1].units.is_empty());
    assert_eq!(g.p[0].unit(gun).unwrap().health(), 2);

    let (mut g, a, d) = attacking(&["韩复榘", "侦骑"], &["直系混成旅"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert!(g.p[0].unit(a[0]).is_none());
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 1);
    assert_eq!(g.p[1].life, 19);
}

#[test]
fn a_first_strike_kill_still_triggers_legacy_and_needs_no_protection() {
    let (mut g, a, d) = attacking(&["韩复榘", "戴笠"], &["黄兴", "警卫"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "guard", d[1], a[1]);
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["严明军纪"];
    ai_move(&mut g);
    act(&mut g, "pass", 0, 0);
    assert_eq!(g.p[0].hand, ["严明军纪"]);
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 2);
    assert_eq!(g.p[0].unit(a[1]).unwrap().health(), 3);
    assert_eq!(g.p[1].units.len(), 1);
    assert!(g.p[1].has("民兵"));
}

#[test]
fn plunder_counts_excess_damage_but_a_unit_killed_before_it_fights_gains_nothing() {
    for (guard, expected) in [("民兵", 23), ("韩复榘", 20)] {
        let (mut g, a, d) = attacking(&["张宗昌"], &[guard]);
        act(&mut g, "guard", d[0], a[0]);
        act(&mut g, "defend", 0, 0);
        both_pass(&mut g);
        assert_eq!(g.p[0].life, expected);
        assert_eq!(g.p[1].life, 20);
    }
}

#[test]
fn first_and_double_strike_are_simultaneous_and_only_survivors_strike_again() {
    for (attacker, guard) in [("白崇禧", "韩复榘"), ("韩复榘", "白崇禧")] {
        let (mut g, a, d) = attacking(&[attacker], &[guard]);
        act(&mut g, "guard", d[0], a[0]);
        act(&mut g, "defend", 0, 0);
        both_pass(&mut g);
        assert!(g.p.iter().all(|p| p.units.is_empty() && p.life == 20));
    }

    let (mut g, a, d) = attacking(&["直系混成旅"], &["白崇禧"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert!(g.p.iter().all(|p| p.units.is_empty()));
}

#[test]
fn double_strike_reassigns_against_survivors_only_and_preserves_marked_damage() {
    let mut g = battle("连击");
    let a = g.p[0].units[0].id;
    let d = g.p[1].units[0].id;
    let other = g.p[1].units[1].id;
    let mut concentrated = g.clone();
    act(&mut concentrated, "damage", 0, 0);
    assert_eq!(concentrated.phase, Second);
    assert!(concentrated.p[1].units.is_empty());
    assert_eq!(concentrated.p[0].unit(a).unwrap().health(), 1);

    reclaim(&mut g, a, d);
    reclaim(&mut g, a, other);
    for guard in [d, other] {
        act(&mut g, "assign", a, guard);
    }
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.phase, Assign);
    assert!(g.p[1].units.iter().all(|v| v.health() == 1));
    assert_eq!(g.p[0].unit(a).unwrap().health(), 3);
    act(&mut g, "take", a, d);
    act(&mut g, "suggest", 0, 0);
    act(&mut g, "damage", 0, 0);
    assert!(g.p.iter().all(|p| p.units.is_empty() && p.life == 20));
}

#[test]
fn a_double_striker_is_still_blocked_after_the_first_hit_unless_it_has_trample() {
    let (mut g, a, d) = attacking(&["白崇禧"], &["警卫"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["穿插突击"];
    let mut plain = g.clone();
    both_pass(&mut plain);
    assert_eq!(plain.p[1].life, 20);
    assert!(plain.p[1].units.is_empty());
    assert_eq!(plain.p[0].unit(a[0]).unwrap().health(), 3);

    act(&mut g, "play", 0, a[0]);
    let mut protected = g.clone();
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.p[1].life, 14); // Two excess, then four through an empty lane.
    protected.p[1].hand = vec!["严明军纪"];
    protected.p[1].wealth = 2;
    act(&mut protected, "play", 0, d[0]);
    for _ in 0..2 {
        both_pass(&mut protected);
    }
    for _ in 0..2 {
        act(&mut protected, "damage", 0, 0);
    }
    assert_eq!(protected.p[1].life, 16);
    assert_eq!(protected.p[1].unit(d[0]).unwrap().health(), 2);
    assert_eq!(protected.p[0].unit(a[0]).unwrap().health(), 1);
}

#[test]
fn a_defeated_government_ends_combat_before_normal_damage_and_plunder() {
    let (mut g, _, _) = attacking(&["白崇禧", "张宗昌", "韩复榘"], &[]);
    let mut legacy = g.clone();
    legacy.rules_version = 10;
    act(&mut legacy, "defend", 0, 0);
    both_pass(&mut legacy);
    assert_eq!((legacy.p[0].life, legacy.p[1].life), (20, 12));

    let mut lethal = g.clone();
    lethal.p[1].life = 5;
    act(&mut lethal, "defend", 0, 0);
    both_pass(&mut lethal);
    assert_eq!((lethal.winner, lethal.p[0].life), (Some(0), 20));
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    assert_eq!((g.p[0].life, g.p[1].life), (23, 10));
}

#[test]
fn plunder_can_hit_an_organization_but_a_dissolved_target_takes_no_second_hit() {
    for (influence, life) in [(7, 23), (2, 20)] {
        let mut g = scenario(0, vec![]);
        g.p[1].org = influence;
        for card in ["白崇禧", "张宗昌"] {
            g.spawn(0, card, false);
        }
        act(&mut g, "end", 0, 0);
        act(&mut g, "end", 0, 0);
        act(&mut g, "combat", 0, 0);
        for id in g.p[0].units.iter().map(|u| u.id).collect::<Vec<_>>() {
            act(&mut g, "aim", id, 2);
        }
        act(&mut g, "charge", 0, 0);
        act(&mut g, "defend", 0, 0);
        both_pass(&mut g);
        assert_eq!((g.p[0].life, g.p[1].life, g.p[1].org), (life, 20, 0));
    }
}

#[test]
fn the_protection_drill_saves_the_attacker_until_end_of_turn() {
    let mut g = battle("保护");
    let mut pass = g.clone();
    both_pass(&mut pass);
    assert!(pass.p.iter().all(|p| p.units.is_empty()));

    ai_move(&mut g);
    let mut legacy = g.clone();
    legacy.rules_version = 9;
    both_pass(&mut legacy);
    assert!(legacy.p.iter().all(|p| p.units.is_empty()));

    both_pass(&mut g);
    let survivor = &g.p[0].units[0];
    assert_eq!((survivor.card, survivor.health()), ("北洋步兵", 2));
    assert!(g.p[1].units.is_empty());
    assert_eq!(g.p[1].life, 20); // A protected attacker is still blocked.
    let id = survivor.id;
    act(&mut g, "end", 0, 0);
    g.p[1].hand = vec!["撤军"];
    g.p[1].wealth = 2;
    act(&mut g, "play", 0, id);
    both_pass(&mut g);
    assert!(g.p[0].units.is_empty());
}

#[test]
fn protection_prevents_nonlethal_damage_without_stopping_the_units_own_strike() {
    let (mut g, a, d) = attacking(&["北洋步兵"], &["民兵"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["严明军纪"];
    let mut hold = g.clone();
    ai_move(&mut hold);
    act(&mut hold, "pass", 0, 0);
    assert_eq!(hold.p[0].unit(a[0]).unwrap().health(), 1);
    assert_eq!(hold.p[0].hand, ["严明军纪"]);

    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 2);
    assert!(g.p[1].units.is_empty());
}

#[test]
fn protection_in_response_to_main_phase_recall_does_not_stop_city_orders() {
    let mut g = scenario(0, vec!["撤军", "威海"]);
    g.spawn(0, "北洋步兵", false);
    g.spawn(1, "警卫", false);
    let guard = g.p[1].units[0].id;
    g.p[1].hand = vec!["严明军纪"];
    g.p[1].wealth = 2;
    act(&mut g, "play", 0, guard);
    act(&mut g, "play", 0, guard);
    both_pass(&mut g);
    both_pass(&mut g);
    act(&mut g, "play", 0, 0);
    act(&mut g, "site", 0, guard);
    assert!(g.p[1].unit(guard).unwrap().tapped);
}

#[test]
fn protection_foils_pending_and_future_enemy_instants_but_allows_friendly_trample() {
    let (mut g, a, d) = attacking(&["直系混成旅"], &["警卫", "北洋步兵"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["严明军纪", "穿插突击"];
    g.p[1].hand = vec!["撤军", "撤军"];
    g.p[1].wealth = 4;
    act(&mut g, "pass", 0, 0);
    act(&mut g, "play", 0, a[0]);
    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    act(&mut g, "play", 0, a[0]); // Friendly 穿插突击 after Protection resolved.
    assert!(!offered(&g, "play", 0, a[0]));
    assert!(offered(&g, "play", 0, d[0]));
    both_pass(&mut g);
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 4);
    assert!(g.p[1].units.is_empty());
    assert_eq!(g.p[1].life, 18);
}

#[test]
fn a_protected_blocker_still_requires_full_assignment_before_trample_and_hits_back() {
    let (mut g, a, d) = attacking(&["新编旅"], &["北洋步兵"]);
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["穿插突击"];
    g.p[1].hand = vec!["严明军纪"];
    g.p[1].wealth = 2;
    act(&mut g, "play", 0, a[0]);
    ai_move(&mut g);
    both_pass(&mut g);
    both_pass(&mut g);
    act(&mut g, "take", a[0], d[0]);
    assert!(!offered(&g, "assign", a[0], 0));
    act(&mut g, "assign", a[0], d[0]);
    for _ in 0..3 {
        act(&mut g, "assign", a[0], 0);
    }
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.p[1].life, 17);
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 2);
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 1);
}

#[test]
fn the_recommended_split_defeats_an_exposed_blocker_beside_a_protected_legend() {
    let (mut g, a, d) = attacking(&["新编旅"], &["黄兴", "警卫"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[1].hand = vec!["严明军纪"];
    g.p[1].wealth = 2;
    act(&mut g, "pass", 0, 0);
    act(&mut g, "play", 0, d[0]);
    both_pass(&mut g);
    ai_move(&mut g);
    assert_eq!(g.p[1].units.len(), 1);
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 3);
    assert!(g.p[0].units.is_empty());
}

#[test]
fn defenders_can_join_switch_or_cancel_but_cannot_cover_two_attackers() {
    let (mut g, a, d) = attacking(
        &["北洋步兵", "直系混成旅"],
        &["民兵", "民兵", "敢死队", "警卫"],
    );
    g.p[1].get(d[3]).unwrap().tapped = true;
    assert!(
        !g.choices()
            .iter()
            .any(|m| m.0 == "guard" && d[2..].contains(&m.1))
    );
    act(&mut g, "guard", d[0], a[0]);
    act(&mut g, "guard", d[1], a[0]);
    act(&mut g, "guard", d[0], a[1]);
    act(&mut g, "guard", d[1], 0);
    act(&mut g, "defend", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "guard"));
    both_pass(&mut g);
    assert_eq!(g.p[1].life, 18);
    assert_eq!(g.p[0].unit(a[0]).unwrap().damage, 0);
    assert_eq!(g.p[0].unit(a[1]).unwrap().damage, 1);
    assert!(!g.p[1].unit(d[1]).unwrap().tapped);
}

#[test]
fn every_split_is_legal_including_overkill_and_a_zero_damage_blocker_still_hits_back() {
    let (mut g, a, d) = attacking(&["直系混成旅"], &["北洋步兵", "议会卫队"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    assert_eq!(g.phase, React);
    both_pass(&mut g);
    assert_eq!((g.phase, g.actor), (Assign, 0));
    assert!(
        g.choices()
            .iter()
            .all(|m| matches!(m.0, "suggest" | "take" | "damage"))
    );
    for &id in &d {
        reclaim(&mut g, a[0], id);
    }
    assert!(!offered(&g, "damage", 0, 0));
    assert!(!offered(&g, "assign", a[0], 0));
    for x in 0..=4 {
        let mut trial = g.clone();
        for n in 0..4 {
            act(&mut trial, "assign", a[0], if n < x { d[0] } else { d[1] });
        }
        assert!(!trial.choices().iter().any(|m| m.0 == "assign"));
        act(&mut trial, "damage", 0, 0);
        assert_eq!(trial.phase, Second);
        assert!(trial.p[0].unit(a[0]).is_none()); // Both deal 2 simultaneously.
        assert_eq!(trial.p[1].life, 20);
        assert_eq!(
            trial.p[1].unit(d[0]).map(|u| u.damage),
            (x < 2).then_some(x)
        );
        assert_eq!(
            trial.p[1].unit(d[1]).map(|u| u.damage),
            (4 - x < 3).then_some(4 - x)
        );
    }
}

#[test]
fn three_guards_and_two_separate_fights_share_one_damage_step_but_not_one_budget() {
    let (mut g, a, d) = attacking(
        &["直系混成旅", "野战炮队", "侦骑"],
        &["民兵", "民兵", "民兵", "民团", "警卫"],
    );
    for (i, &id) in d.iter().enumerate() {
        act(&mut g, "guard", id, a[usize::from(i >= 3)]);
    }
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    act(&mut g, "take", a[1], d[4]);
    assert!(!offered(&g, "assign", a[0], d[0]));
    assert!(!offered(&g, "assign", a[1], d[0]));
    assert!(!offered(&g, "damage", 0, 0));
    assert_eq!(g.p[1].life, 20); // The unblocked attacker also waits.
    act(&mut g, "suggest", 0, 0);
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.p[1].life, 19);
    assert!(g.p[1].units.is_empty());
    assert!(g.p[0].unit(a[1]).is_none());
    assert_eq!(g.p[0].unit(a[0]).unwrap().health(), 1);
}

#[test]
fn trample_requires_lethal_on_every_blocker_and_can_voluntarily_overkill() {
    let (mut g, a, d) = attacking(&["直系混成旅"], &["警卫", "北洋步兵"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["穿插突击"];
    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    assert_eq!(g.phase, Assign);
    let mut max = g.clone();
    act(&mut max, "damage", 0, 0);
    assert_eq!(max.p[1].life, 18);
    assert!(max.p[0].units.is_empty() && max.p[1].units.is_empty());
    act(&mut g, "take", a[0], d[0]);
    assert!(!offered(&g, "assign", a[0], 0));
    assert!(!offered(&g, "damage", 0, 0));
    act(&mut g, "assign", a[0], d[0]);
    act(&mut g, "assign", a[0], 0);
    act(&mut g, "assign", a[0], d[1]);
    act(&mut g, "damage", 0, 0);
    assert_eq!(g.p[1].life, 19);
}

#[test]
fn after_responses_only_remaining_units_assign_damage_and_a_block_stays_a_block() {
    for (remove, iron, life, damage) in [
        (1, false, 20, 1),
        (2, false, 20, 0),
        (1, true, 15, 1),
        (2, true, 14, 0),
    ] {
        let (mut g, a, d) = attacking(&["直系混成旅"], &["民兵", "民兵"]);
        for &id in &d {
            act(&mut g, "guard", id, a[0]);
        }
        act(&mut g, "defend", 0, 0);
        g.p[0].hand = vec!["撤军", "撤军", "穿插突击"];
        if iron {
            act(&mut g, "play", 2, a[0]);
            act(&mut g, "pass", 0, 0);
        }
        for &id in d.iter().take(remove) {
            act(&mut g, "play", 0, id);
            act(&mut g, "pass", 0, 0);
        }
        act(&mut g, "pass", 0, 0);
        while g.phase == React {
            both_pass(&mut g);
        }
        if g.phase == Assign {
            act(&mut g, "damage", 0, 0);
        }
        assert_eq!(g.p[1].life, life);
        assert_eq!(g.p[0].unit(a[0]).unwrap().damage, damage);
    }
}

#[test]
fn recalling_the_attacker_cancels_the_whole_fight() {
    let (mut g, a, d) = attacking(&["直系混成旅"], &["警卫", "警卫"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[1].hand = vec!["撤军"];
    g.p[1].wealth = 2;
    act(&mut g, "pass", 0, 0);
    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    assert_eq!(g.phase, Second);
    assert!(g.p[0].hand.contains(&"直系混成旅"));
    assert_eq!(g.p[1].life, 20);
    assert!(
        g.p[1]
            .units
            .iter()
            .all(|u| u.damage == 0 && !u.tapped && u.guarding == 0)
    );
}

#[test]
fn guard_bonuses_count_in_the_lethal_threshold_and_combined_counterattack() {
    let (mut g, a, d) = attacking(&["滇军劲旅"], &["地方民团", "民团"]);
    g.p[1].faction = 6;
    g.p[1].org = 4;
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 4);
    act(&mut g, "defend", 0, 0);
    both_pass(&mut g);
    for &id in &d {
        reclaim(&mut g, a[0], id);
    }
    for _ in 0..3 {
        act(&mut g, "assign", a[0], d[0]);
    }
    act(&mut g, "assign", a[0], d[1]);
    act(&mut g, "damage", 0, 0);
    assert!(!g.p[0].has("滇军劲旅"));
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 1);
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[1].unit(d[0]).unwrap().health(), 2);
}

#[test]
fn ai_can_assemble_a_lethal_defense_and_finish_without_reassigning() {
    let (mut g, a, _) = attacking(&["直系混成旅"], &["警卫", "警卫", "民兵"]);
    for _ in 0..12 {
        if g.phase == Second {
            break;
        }
        ai_move(&mut g);
    }
    assert_eq!(g.phase, Second);
    assert!(g.p[0].unit(a[0]).is_none());
    assert_eq!(g.p[1].life, 20);
    assert!(!g.p[1].units.is_empty());
}

#[test]
fn ai_holds_a_lone_attacker_facing_a_combined_kill_without_losses() {
    let mut g = scenario(0, vec![]);
    g.spawn(0, "新编旅", false);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    // One 2/4 won't defeat the 3/3. Two of them do, and neither can die.
    g.spawn(1, "段祺瑞", false);
    g.spawn(1, "康有为", false);
    act(&mut g, "combat", 0, 0);
    let choices = g.choices();
    assert!(choices.iter().any(|m| m.0 == "aim"));
    g.apply(&choices[recommended(&choices).unwrap()]);
    assert_eq!(g.phase, Second);
    assert!(!g.p[0].units[0].tapped);
}

#[test]
fn fallen_blockers_each_trigger_their_legacy_after_simultaneous_damage() {
    let (mut g, a, d) = attacking(&["北洋第三师"], &["黄兴", "蔡锷"]);
    for &id in &d {
        act(&mut g, "guard", id, a[0]);
    }
    act(&mut g, "defend", 0, 0);
    g.p[0].hand = vec!["穿插突击"];
    act(&mut g, "play", 0, a[0]);
    both_pass(&mut g);
    act(&mut g, "damage", 0, 0);
    assert!(g.p[0].unit(a[0]).is_none());
    assert_eq!(g.p[1].life, 20);
    assert_eq!(g.p[1].units.len(), 2);
    assert!(g.p[1].has("民兵") && g.p[1].has("护国军"));
    assert!(
        g.p[1]
            .units
            .iter()
            .all(|u| u.damage == 0 && u.guarding == 0)
    );
}

#[test]
fn training_games_open_at_the_promised_choice() {
    let mut defense = Duel::practice(PRESETS).unwrap();
    assert_eq!((defense.actor, defense.phase), (0, Block));
    let guard = defense
        .choices()
        .into_iter()
        .find(|m| m.0 == "guard")
        .unwrap();
    defense.apply(&guard);
    assert!(
        defense
            .choices()
            .iter()
            .any(|m| m.0 == "guard" && m.1 != guard.1 && m.2 == guard.2)
    );
    for (index, trample) in [(1, false), (2, true)] {
        let g = Duel::practice(PRESETS + index).unwrap();
        assert_eq!((g.actor, g.phase), (0, Assign));
        assert!(
            g.splits
                .iter()
                .any(|s| s.guards.len() > 1 && s.trample == trample)
        );
    }
}
