use super::*;

fn offered(g: &Duel, index: usize) -> bool {
    g.choices()
        .iter()
        .any(|c| c.0 == "influence" && c.1 == index)
}

#[test]
fn only_zero_authority_loses_even_if_the_library_is_empty_or_an_organization_is_full() {
    let mut g = scenario(0, vec![]);
    g.p[0].org = 8;
    g.p[0].pile.clear();
    g.p[0].life = 6;
    g.p[1].hand.clear();
    for (turn, expected) in [(1, 5), (2, 3), (3, 0)] {
        act(&mut g, "end", 0, 0);
        act(&mut g, "end", 0, 0);
        assert_eq!(g.p[0].life, expected);
        assert_eq!(g.p[0].fatigue, turn);
        assert_eq!(g.winner, (expected == 0).then_some(1));
    }
    assert!(g.choices().is_empty());
}

#[test]
fn a_skipped_draw_does_not_cost_authority_and_lethal_exhaustion_precedes_healing() {
    let mut g = scenario(7, vec![]);
    g.p[0].pile.clear();
    g.p[0].life = 1;
    g.p[0].skip = true;
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    assert_eq!((g.p[0].life, g.p[0].fatigue), (1, 0));
    g.p[0].org = 8;
    g.p[0].assets.push("临时约法");
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    assert_eq!(g.winner, Some(1));
    assert_eq!(g.p[0].life, 0);
}

#[test]
fn two_failed_draws_from_one_effect_have_separate_costs() {
    let mut g = scenario(3, vec!["西原借款"]);
    g.p[0].pile.clear();
    act(&mut g, "play", 0, 0);
    assert_eq!((g.p[0].life, g.p[0].fatigue), (15, 2));
    assert_eq!(g.winner, None);
}

#[test]
fn organization_acts_on_entry_and_shares_one_use_across_both_main_phases() {
    let mut g = scenario(1, vec!["上海总商会"]);
    act(&mut g, "play", 0, 0);
    let wealth = g.p[0].wealth;
    let hand = g.p[0].hand.len();
    assert!(offered(&g, 0) && !offered(&g, 1) && !offered(&g, 2));
    act(&mut g, "influence", 0, 0);
    assert_eq!(
        (g.p[0].org, g.p[0].wealth, g.p[0].hand.len()),
        (2, wealth + 1, hand + 1)
    );
    assert!(!offered(&g, 0));
    act(&mut g, "combat", 0, 0);
    act(&mut g, "charge", 0, 0);
    assert_eq!(g.phase, Second);
    assert!(!offered(&g, 0));
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.weaken(0, 1);
    act(&mut g, "combat", 0, 0);
    act(&mut g, "charge", 0, 0);
    assert!(offered(&g, 0));
    act(&mut g, "influence", 0, 0);
    assert_eq!(g.p[0].org, 2);
    assert_eq!(g.p[0].hand.len(), hand + 2); // No second reward.
}

#[test]
fn plus_cost_is_independent_of_passive_growth_and_cannot_exceed_eight() {
    let mut g = scenario(0, vec![]);
    g.p[0].org = 5;
    for _ in 0..3 {
        g.spawn(0, "北洋步兵", false)
    }
    assert_eq!(g.p[0].org, 7);
    act(&mut g, "influence", 0, 0);
    assert_eq!(g.p[0].org, 8);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    assert!(!offered(&g, 0) && offered(&g, 1) && offered(&g, 2));
    assert_eq!(g.winner, None);
}

#[test]
fn exact_payment_dissolves_only_the_source_and_an_eighth_point_preserves_it() {
    for value in [7, 8] {
        let mut g = scenario(1, vec![]);
        g.p[0].org = value;
        g.p[1].life = 7;
        let wealth = g.p[0].wealth;
        act(&mut g, "influence", 2, 0);
        assert_eq!((g.p[0].org, g.p[0].life, g.p[1].life), (value - 7, 26, 1));
        assert_eq!(g.p[0].wealth, wealth);
        assert_eq!(g.winner, None);
        assert!(!offered(&g, 0));
    }
    let mut g = scenario(1, vec![]);
    g.p[0].org = 7;
    g.p[1].life = 4;
    act(&mut g, "influence", 2, 0);
    assert_eq!((g.winner, g.p[1].life), (Some(0), 0));
}

#[test]
fn no_influence_skills_during_combat_or_the_instant_window() {
    let mut g = scenario(0, vec!["侦骑"]);
    act(&mut g, "play", 0, 0);
    for p in &mut g.p {
        p.org = 7;
    }
    let attacker = g.p[0].units[0].id;
    act(&mut g, "combat", 0, 0);
    assert!(!offered(&g, 0));
    act(&mut g, "aim", attacker, 2);
    act(&mut g, "charge", 0, 0);
    assert!(!offered(&g, 1));
    act(&mut g, "defend", 0, 0);
    assert!(!offered(&g, 2));
    act(&mut g, "pass", 0, 0);
    assert!(!offered(&g, 2));
    act(&mut g, "pass", 0, 0);
    assert_eq!((g.p[1].life, g.p[1].org), (20, 6));
    assert!(offered(&g, 2));
}

#[test]
fn targeting_and_preview_respect_ownership_and_do_not_pay_until_confirmed() {
    let mut g = scenario(3, vec![]);
    g.p[0].org = 3;
    g.spawn(0, "北洋步兵", false);
    assert!(!offered(&g, 1));
    g.spawn(1, "北洋步兵", false);
    g.spawn(1, "民兵", false);
    let target = g.p[1].units[1].id;
    let hand = g.p[1].hand.len();
    let moves = g.choices();
    let valid: Vec<_> = moves
        .iter()
        .filter(|m| m.0 == "influence" && m.1 == 1)
        .collect();
    assert_eq!(valid.len(), 2);
    assert!(valid.iter().all(|m| g.p[1].unit(m.2).is_some()));
    let k = moves
        .iter()
        .position(|m| m.0 == "influence" && m.2 == target)
        .unwrap();
    let forecast = g.activation_preview(k).unwrap();
    assert!(forecast.contains("组织解散") && forecast.contains("参战军"));
    assert_eq!((g.p[0].org, g.p[1].units.len()), (3, 2));
    g.apply(&moves[k]);
    assert_eq!(
        (g.p[0].org, g.p[1].units.len(), g.p[1].hand.len()),
        (0, 1, hand)
    );
    assert!(g.p[0].has("参战军"));
}

#[test]
fn every_organization_lesson_offers_three_working_alternatives() {
    for (f, name) in ORGS.iter().enumerate() {
        let g = Duel::practice(PRESETS + BATTLES.len() + f).expect(name);
        let p = &g.p[0];
        assert_eq!(
            (g.actor, g.phase, p.faction, p.org),
            (0, Main, f, 7),
            "{name}"
        );
        for index in 0..3 {
            let mut trial = g.clone();
            let moves = trial.choices();
            let k = moves
                .iter()
                .position(|m| m.0 == "influence" && m.1 == index)
                .expect(name);
            assert!(trial.activation_preview(k).is_some());
            trial.apply(&moves[k]);
            let after = &trial.p[0];
            assert_eq!(
                after.org,
                match index {
                    0 => 8,
                    1 if f == 2 => 5,
                    1 => 4,
                    _ => 0,
                },
                "{name}"
            );
            assert!(!trial.choices().iter().any(|m| m.0 == "influence"));
            assert_eq!(after.lands, p.lands);
        }
    }
}

#[test]
fn song_only_asks_for_a_discard_if_a_card_is_available_after_exhaustion() {
    for has_card in [false, true] {
        let mut g = scenario(2, vec!["教育章程"]);
        if has_card {
            g.p[0].hand.push("革命军");
        }
        g.spawn(0, "宋教仁", false);
        g.p[0].pile.clear();
        act(&mut g, "play", 0, 0);
        assert_eq!((g.p[0].life, g.p[0].fatigue), (17, 2));
        if has_card {
            act(&mut g, "discard", 0, 0);
        }
        assert_eq!(g.phase, Main);
        assert!(g.p[0].hand.is_empty());
        act(&mut g, "end", 0, 0);
        assert_eq!(g.actor, 1);
    }
}

#[test]
fn a_rebuilt_organization_has_its_own_activation_and_joining_reward() {
    let mut g = scenario(1, vec!["上海总商会"]);
    g.p[0].org = 3;
    act(&mut g, "influence", 1, 0);
    assert_eq!(g.p[0].org, 0);
    assert_eq!(g.p[0].units.iter().filter(|u| u.card == "警卫").count(), 2);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].org, 1);
    act(&mut g, "influence", 0, 0);
    assert_eq!((g.p[0].org, g.p[0].hand.len()), (2, 1));
    assert!(!offered(&g, 0));
}

#[test]
fn the_academy_trains_its_first_reward_but_does_not_create_an_extra_cadet() {
    let mut g = scenario(0, vec!["保定军校"]);
    act(&mut g, "play", 0, 0);
    act(&mut g, "influence", 0, 0);
    let p = &g.p[0];
    assert_eq!(p.org, 2);
    assert_eq!(p.units.len(), 1);
    let cadet = &p.units[0];
    assert_eq!(
        (cadet.card, p.power(cadet), cadet.fresh),
        ("学员", 2, false)
    );
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[0].power(&g.p[0].units[0]), 1);
}

#[test]
fn a_relief_column_can_only_target_an_army_and_the_preview_matches_its_attack() {
    let mut g = scenario(5, vec![]);
    g.p[0].org = 3;
    g.spawn(0, "学生", false);
    assert!(!offered(&g, 1));
    g.spawn(0, "滇军劲旅", false);
    assert_eq!(g.p[0].org, 4); // A regular army with base power 4 joined.
    let id = g.p[0].units[1].id;
    g.p[0].units[1].tapped = true;
    let choices = g.choices();
    let targets: Vec<_> = choices
        .iter()
        .enumerate()
        .filter(|(_, m)| m.0 == "influence" && m.1 == 1)
        .collect();
    assert_eq!(targets.len(), 1);
    let (k, action) = targets[0];
    assert_eq!(action.2, id);
    let preview = g.activation_preview(k).unwrap();
    assert!(
        preview.contains("滇军劲旅")
            && preview.contains("7/3")
            && preview.contains("铁蹄")
            && preview.contains("护国军")
    );
    assert!(g.p[0].unit(id).unwrap().tapped);
    g.apply(action);
    let p = &g.p[0];
    let unit = p.unit(id).unwrap();
    assert_eq!(
        (p.org, p.power(unit), unit.tapped, unit.fresh),
        (1, 7, false, false)
    );
    assert!(p.breaks_through(unit) && p.has("护国军"));
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", id, 1);
}

#[test]
fn a_spent_branch_cannot_gain_influence_from_its_final_recruits() {
    let mut g = scenario(2, vec![]);
    g.p[0].org = 7;
    g.p[0].assets.push("临时约法");
    g.p[1].life = 9;
    act(&mut g, "influence", 2, 0);
    let p = &g.p[0];
    assert_eq!(p.org, 0);
    assert_eq!(p.units.len(), 3);
    assert!(
        p.units
            .iter()
            .all(|u| u.card == "革命军" && p.power(u) == 3 && p.breaks_through(u))
    );
    let attackers: Vec<_> = p.units.iter().map(|u| u.id).collect();
    act(&mut g, "combat", 0, 0);
    for id in attackers {
        act(&mut g, "aim", id, 1);
    }
    act(&mut g, "charge", 0, 0);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert_eq!(g.winner, Some(0));
    assert_eq!(g.p[1].life, 0);
}
