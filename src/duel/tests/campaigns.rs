use super::*;

#[test]
fn development_can_start_early_only_one_at_a_time_and_never_charges_twice() {
    let mut g = scenario(4, vec!["东北航空队", "东北航空队"]);
    g.p[0].wealth = 4;
    assert!(!g.choices().iter().any(|m| m.0 == "play"));
    act(&mut g, "prepare", 0, 0);
    assert_eq!(g.p[0].wealth, 0);
    assert_eq!(g.p[0].hand, ["东北航空队"]);
    assert!(!g.p[0].has("东北航空队"));
    g.p[0].wealth = 4;
    assert!(!g.choices().iter().any(|m| m.0 == "prepare"));
    for _ in 0..3 {
        act(&mut g, "end", 0, 0);
        assert!(!g.p[0].has("东北航空队"));
    }
    act(&mut g, "end", 0, 0);
    assert!(g.p[0].has("东北航空队"));
    assert_eq!((g.p[0].wealth, g.p[1].life), (4, 19));
    act(&mut g, "prepare", 0, 0);
}

#[test]
fn full_price_is_immediate_and_preparing_never_double_dips() {
    let mut g = scenario(1, vec!["招商局船队"]);
    g.p[0].wealth = 9;
    let mut slow = g.clone();
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 2);
    assert!(g.p[0].has("招商局船队"));
    act(&mut slow, "prepare", 0, 0);
    assert_eq!(slow.p[0].wealth, 4);
    for _ in 0..4 {
        act(&mut slow, "end", 0, 0);
    }
    assert_eq!(slow.p[0].wealth, 6);
    assert_eq!(slow.p[0].units.len(), 1);
    assert!(slow.p[0].units[0].fresh);
}

#[test]
fn fixed_reinforcement_is_an_alternative_total_and_not_a_second_event() {
    let mut g = scenario(5, vec!["棉花坡之战"]);
    g.p[0].wealth = 7;
    let mut standard = g.clone();
    act(&mut standard, "play", 0, 0);
    act(&mut g, "reinforce", 0, 0);
    assert_eq!(standard.p[0].wealth, 2);
    assert_eq!(g.p[0].wealth, 0);
    assert_eq!(standard.p[0].units.len(), 1);
    assert_eq!(g.p[0].units.len(), 2);
    for game in [g, standard] {
        assert_eq!(game.p[0].hand.len(), 1);
        assert_eq!(game.p[0].events_played, 1);
    }
}

#[test]
fn armour_counts_up_to_two_facilities_but_only_an_arsenal_confers_breakthrough() {
    let mut g = scenario(4, vec!["装甲车队"]);
    g.p[0].wealth = 5;
    assert!(g.p[0].payment("装甲车队").is_none());
    g.p[0].assets = vec!["钱庄", "钱庄"];
    let mut plain = g.clone();
    act(&mut plain, "play", 0, 0);
    assert!(!plain.p[0].breaks_through(&plain.p[0].units[0]));
    assert_eq!(plain.p[0].units.len(), 1);
    g.p[0].assets.insert(0, "兵工厂");
    assert_eq!(g.p[0].payment("装甲车队"), Some((vec![], 5)));
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 0);
    assert!(g.p[0].breaks_through(&g.p[0].units[0]));
    assert!(g.p[0].has("工兵"));
    act(&mut g, "skill", 0, 0);
    assert!(!g.p[0].breaks_through(&g.p[0].units[0]));
}

#[test]
fn expedition_counts_recruits_and_can_be_cast_the_same_turn() {
    let mut g = scenario(2, vec!["孙文", "北伐誓师"]);
    act(&mut g, "play", 0, 0);
    g.p[0].wealth = 7;
    let sun = g.p[0].units[0].id;
    act(&mut g, "activate", sun, 3);
    assert_eq!(g.p[0].payment("北伐誓师"), Some((vec![], 4)));
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 0);
    let ready = g.p[0].units.iter().filter(|u| !u.fresh).collect::<Vec<_>>();
    assert_eq!(ready.len(), 3);
    assert!(
        ready
            .iter()
            .all(|u| u.card == "民兵" && g.p[0].power(u) == 2)
    );
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[0].units.iter().filter(|u| u.card == "民兵").count(), 3);
    assert!(
        g.p[0]
            .units
            .iter()
            .filter(|u| u.card == "民兵")
            .all(|u| g.p[0].power(u) == 1)
    );
}

#[test]
fn attacks_trigger_only_on_commit_and_air_raids_can_end_the_game_before_blocks() {
    let mut g = scenario(4, vec!["东北航空队"]);
    g.p[1].org = 1;
    g.p[1].life = 1;
    act(&mut g, "play", 0, 0);
    assert_eq!((g.p[1].org, g.p[1].life), (0, 1));
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    let air = g.p[0].units[0].id;
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", air, 1);
    act(&mut g, "aim", air, 0);
    act(&mut g, "aim", air, 1);
    assert_eq!(g.p[1].life, 1);
    act(&mut g, "charge", 0, 0);
    assert_eq!(g.winner, Some(0));
    assert!(g.choices().is_empty());
}

#[test]
fn spending_money_on_an_order_triggers_the_mill_once_and_the_chamber_at_most_twice() {
    let mut g = scenario(1, vec!["张謇", "大生纱厂", "侦骑"]);
    act(&mut g, "play", 0, 0);
    g.p[0].lands = vec![
        ("上海", false),
        ("苏州", false),
        ("北京", false),
        ("长沙", false),
        ("襄阳", false),
    ];
    g.p[0].wealth = 0;
    act(&mut g, "play", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.p[0].org = 1;
    g.p[0].wealth = 4;
    let before = g.p[0].hand.len();
    let zhang = g.p[0].units[0].id;
    act(&mut g, "activate", zhang, 3);
    // One draw from Zhang, one from the mill, one from the chamber reaching two.
    assert_eq!(g.p[0].hand.len(), before + 3);
    assert_eq!(g.p[0].org, 3);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 0);
    assert_eq!(g.p[0].hand.len(), before + 2);
    assert_eq!(g.p[0].org, 3);
}

#[test]
fn a_delayed_constitution_enacts_once_then_needs_a_second_policy_for_support() {
    let mut g = scenario(7, vec!["天坛宪草", "教育章程"]);
    g.p[1].hand.clear();
    g.p[0].org = 1;
    act(&mut g, "prepare", 0, 0);
    assert_eq!(g.p[0].org, 1);
    for _ in 0..4 {
        act(&mut g, "end", 0, 0);
    }
    assert_eq!(g.p[0].org, 2);
    assert_eq!(g.p[0].units.len(), 2);
    for _ in 0..2 {
        act(&mut g, "end", 0, 0);
    }
    assert_eq!(g.p[0].org, 2);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].org, 3);
    for _ in 0..2 {
        act(&mut g, "end", 0, 0);
    }
    assert_eq!(g.p[0].org, 4);
}

#[test]
fn a_publisher_rewards_the_first_event_and_mobilisation_uses_prior_events() {
    let mut g = scenario(8, vec!["商务印书馆", "号外", "号外", "白话文运动"]);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].fee("白话文运动"), "6蓝红");
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].fee("白话文运动"), "5蓝红");
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].units.len(), 1);
    assert_eq!(g.p[0].fee("白话文运动"), "4蓝红");
    let before = g.p[0].wealth;
    act(&mut g, "play", 0, 0);
    assert_eq!(before - g.p[0].wealth, 6);
    assert_eq!(g.p[0].units.len(), 2);
    assert!(
        g.p[0]
            .units
            .iter()
            .all(|u| u.card == "学生" && !u.fresh && g.p[0].power(u) == 2)
    );
    act(&mut g, "end", 0, 0);
    assert!(g.p[0].units.iter().all(|u| g.p[0].power(u) == 1));
}

#[test]
fn a_joint_attack_requires_the_same_destination() {
    let mut g = scenario(0, vec!["北洋第三师"]);
    act(&mut g, "play", 0, 0);
    g.p[1].org = 3;
    for _ in 0..2 {
        act(&mut g, "end", 0, 0);
    }
    let division = g.p[0]
        .units
        .iter()
        .find(|u| u.card == "北洋第三师")
        .unwrap()
        .id;
    let ally = g.p[0].units.iter().find(|u| u.card == "学员").unwrap().id;
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", division, 2);
    act(&mut g, "aim", ally, 1);
    assert!(!g.p[0].breaks_through(g.p[0].unit(division).unwrap()));
    act(&mut g, "aim", ally, 0);
    act(&mut g, "aim", ally, 2);
    assert!(g.p[0].breaks_through(g.p[0].unit(division).unwrap()));
}
