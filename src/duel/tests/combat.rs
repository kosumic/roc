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

#[test]
fn the_protection_drill_saves_the_attacker_until_end_of_turn() {
    let lesson = BATTLES.iter().position(|b| b.name == "保护").unwrap();
    let mut g = Duel::practice(PRESETS + lesson).unwrap();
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
