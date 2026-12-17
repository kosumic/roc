use super::*;

fn offered(g: &Duel, action: Card) -> bool {
    g.choices().iter().any(|m| m.0 == action)
}
fn skip_attack(g: &mut Duel) {
    act(g, "combat", 0, 0);
    act(g, "charge", 0, 0);
}
fn next_round(g: &mut Duel) {
    act(g, "end", 0, 0);
    act(g, "end", 0, 0);
}

#[test]
fn the_third_city_unlocks_one_public_commitment_for_every_faction() {
    for f in 0..FACTIONS.len() {
        let mut g = scenario(f, vec!["武汉"]);
        g.p[0].lands = vec![("保定", false), ("昆明", true)];
        assert!(!offered(&g, "route"));
        act(&mut g, "play", 0, 0);
        let choices = g
            .choices()
            .into_iter()
            .filter(|m| m.0 == "route")
            .collect::<Vec<_>>();
        assert_eq!(choices.len(), 3);
        assert!(
            choices
                .iter()
                .all(|m| choices.iter().filter(|c| c.3 == m.3).count() == 1)
        );
        // The player may defer choosing until the second main phase.
        skip_attack(&mut g);
        for chosen in choices {
            let mut fork = g.clone();
            act(&mut fork, "route", chosen.1, 0);
            assert_eq!(fork.p[0].route, Some(chosen.1));
            assert_eq!(fork.p[1].route, None);
            assert!(!offered(&fork, "govern") && !offered(&fork, "route"));
            next_round(&mut fork);
            assert_eq!(fork.p[0].route, Some(chosen.1));
            assert!(!offered(&fork, "route"));
        }
    }
}

#[test]
fn industrial_policy_needs_five_cities_a_factory_influence_gold_and_a_peaceful_turn() {
    let mut g = scenario(4, vec!["济南"]);
    g.p[0].wealth = 0;
    g.p[0].org = 3;
    g.p[0].lands = vec![
        ("奉天", false),
        ("大连", true),
        ("哈尔滨", true),
        ("抚顺", false),
    ];
    act(&mut g, "route", 0, 0);
    assert!(g.p[0].assets.contains(&"兵工厂"));
    assert_eq!((g.p[0].wealth, g.p[0].org), (1, 4));
    let mut early = g.clone();
    skip_attack(&mut early);
    assert!(!offered(&early, "govern"));
    act(&mut g, "play", 0, 0);
    assert!(!offered(&g, "govern"));
    let mut attacked = g.clone();
    attacked.spawn(0, "侦骑", false);
    let id = attacked.p[0].units.last().unwrap().id;
    for (kind, a, b) in [
        ("combat", 0, 0),
        ("aim", id, 1),
        ("charge", 0, 0),
        ("defend", 0, 0),
        ("pass", 0, 0),
        ("pass", 0, 0),
    ] {
        act(&mut attacked, kind, a, b)
    }
    assert_eq!(attacked.phase, Second);
    assert!(!offered(&attacked, "govern"));

    skip_attack(&mut g);
    let mut no_factory = g.clone();
    act(&mut no_factory, "skill", 0, 0);
    assert!(!offered(&no_factory, "govern"));
    let mut insufficient = g.clone();
    insufficient.p[0].org = 3;
    assert!(!offered(&insufficient, "govern"));
    let mut empty = g.clone();
    empty.p[0].wealth = 0;
    assert!(!offered(&empty, "govern"));
    act(&mut g, "govern", 0, 0);
    assert_eq!((g.p[0].wealth, g.p[0].org), (0, 5));
    next_round(&mut g);
    g.p[0].wealth = 2;
    skip_attack(&mut g);
    act(&mut g, "govern", 0, 0);
    assert_eq!((g.p[0].wealth, g.p[0].org), (1, 6));
    assert!(!offered(&g, "govern"));
}

#[test]
fn a_city_special_is_once_per_game_and_shares_the_turn_with_other_cities() {
    let mut g = scenario(0, vec!["保定", "北洋步兵"]);
    g.p[0].org = 2;
    g.p[0].wealth = 0;
    g.p[0].lands = vec![("上海", false)];
    act(&mut g, "play", 0, 0);
    act(&mut g, "site", 1, 0);
    assert!(g.p[0].has("学员"));
    assert_eq!(g.p[0].org, 3);
    assert!(!offered(&g, "site"));
    assert!(!offered(&g, "play")); // The city cannot also pay for the army.
    skip_attack(&mut g);
    assert!(!offered(&g, "site"));
    next_round(&mut g);
    assert!(g.choices().iter().any(|m| m.0 == "site" && m.1 == 0));
    assert!(!g.choices().iter().any(|m| m.0 == "site" && m.1 == 1));
    act(&mut g, "play", 0, 0);
    assert!(g.p[0].has("北洋步兵"));
    assert!(g.p[0].lands.iter().all(|&(_, tapped)| tapped));
    assert!(!offered(&g, "site")); // Cities used for payment cannot be tapped again.
}

#[test]
fn city_target_must_be_an_army_ready_to_attack_and_buffs_expire() {
    let mut g = scenario(0, vec!["侦骑", "北洋步兵", "上海商人", "本溪"]);
    for _ in 0..4 {
        act(&mut g, "play", 0, 0)
    }
    let scout = g.p[0].units[0].id;
    let targets = g
        .choices()
        .into_iter()
        .filter(|m| m.0 == "site")
        .map(|m| m.2)
        .collect::<Vec<_>>();
    assert_eq!(targets, [scout]);
    act(&mut g, "site", 0, scout);
    let unit = g.p[0].unit(scout).unwrap();
    assert_eq!(g.p[0].power(unit), 2);
    assert!(g.p[0].breaks_through(unit));
    act(&mut g, "end", 0, 0);
    let unit = g.p[0].unit(scout).unwrap();
    assert_eq!(g.p[0].power(unit), 1);
    assert!(!g.p[0].breaks_through(unit));
}

#[test]
fn chen_rewards_city_activation_but_never_routine_payment() {
    let mut g = scenario(2, vec!["陈济棠", "上海", "侦骑"]);
    g.p[0].wealth = 4;
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 1);
    act(&mut g, "play", 0, 0);
    let mut at_risk = g.clone();
    at_risk.p[0].life = 1;
    assert!(!offered(&at_risk, "site"));
    act(&mut g, "site", 0, 0);
    assert_eq!((g.p[0].life, g.p[0].wealth), (19, 4));
    g.p[0].lands.push(("东莞", false));
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, 4);
}

#[test]
fn zhang_cannot_exhaust_stability_and_his_brigade_stays() {
    let mut g = scenario(4, vec!["张宗昌"]);
    g.p[0].life = 2;
    assert!(!offered(&g, "play"));
    g.p[0].life = 3;
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].life, 1);
    next_round(&mut g);
    assert!(g.p[0].has("张宗昌") && g.p[0].has("新编旅"));
    assert_eq!(stats("新编旅"), (3, 3));
}

#[test]
fn automatic_payment_keeps_a_matching_city_special_ready() {
    let mut g = scenario(1, vec!["上海商人"]);
    g.p[0].wealth = 0;
    g.p[0].lands = vec![("上海", false), ("青岛", false), ("无锡", false)];
    act(&mut g, "site", 1, 0);
    next_round(&mut g);
    act(&mut g, "site", 2, 0);
    next_round(&mut g);
    // Both blue and generic costs can leave Shanghai available. The preview
    // and the actual transaction must choose the same two cities.
    let (mut sources, wealth) = g.p[0].payment("上海商人").unwrap();
    sources.sort_unstable();
    assert_eq!((sources, wealth), (vec![1, 2], 0));
    act(&mut g, "play", 0, 0);
    assert!(g.choices().iter().any(|m| m.0 == "site" && m.1 == 0));
}

#[test]
fn lin_finds_the_nearest_multicolour_city_and_lets_it_enter_ready() {
    let mut g = scenario(8, vec!["林徽因", "侦骑"]);
    g.p[0].pile = vec!["广州", "武汉", "上海"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["侦骑", "武汉"]);
    act(&mut g, "play", 0, 0);
    act(&mut g, "play", 0, 0);
    act(&mut g, "site", 0, 0);
    assert!(g.p[0].has("民兵"));
    act(&mut g, "end", 0, 0);
    assert!(!g.p[0].has("民兵"));
    let mut normal = scenario(8, vec!["侦骑", "武汉"]);
    act(&mut normal, "play", 0, 0);
    act(&mut normal, "play", 0, 0);
    assert!(!offered(&normal, "site"));
}

#[test]
fn the_student_editorial_removes_influence_before_threatening_the_government() {
    let mut g = scenario(8, vec!["号外", "号外"]);
    g.p[0].lands = vec![
        ("北京", true),
        ("成都", false),
        ("南昌", true),
        ("上海", false),
        ("青岛", false),
    ];
    g.p[1].org = 1;
    g.p[1].life = 1;
    act(&mut g, "route", 1, 0);
    assert!(!offered(&g, "govern"));
    act(&mut g, "play", 0, 0);
    act(&mut g, "govern", 1, 0);
    assert_eq!((g.p[1].life, g.p[1].org), (1, 0));
    assert!(g.p[0].has("学生"));
    next_round(&mut g);
    assert!(!offered(&g, "govern"));
    act(&mut g, "play", 0, 0);
    act(&mut g, "govern", 1, 0);
    assert_eq!(g.winner, Some(0));
}

#[test]
fn a_command_costs_another_army_once_per_main_phase() {
    let mut g = scenario(2, vec!["蒋介石", "侦骑", "革命军", "胡汉民"]);
    for _ in 0..4 {
        act(&mut g, "play", 0, 0)
    }
    let [commander, scout, soldier, civilian] = [0, 1, 2, 3].map(|k| g.p[0].units[k].id);
    for m in g.choices().iter().filter(|m| m.0 == "command") {
        assert_ne!(m.1, m.2);
        assert!(![commander, civilian].contains(&m.1));
        assert_ne!(m.2, civilian);
    }
    g.p[0].get(commander).unwrap().tapped = true;
    act(&mut g, "command", soldier, commander);
    let unit = g.p[0].unit(commander).unwrap();
    assert!(!unit.tapped && g.p[0].breaks_through(unit));
    assert!(g.p[0].unit(soldier).is_none());
    assert!(!offered(&g, "command"));
    skip_attack(&mut g);
    act(&mut g, "command", scout, commander);
    assert!(!offered(&g, "command"));
}

#[test]
fn the_first_policy_discount_keeps_its_coloured_cost() {
    let mut g = scenario(2, vec!["胡汉民", "临时约法", "临时约法"]);
    act(&mut g, "play", 0, 0);
    g.p[0].wealth = 0;
    g.p[0].lands = vec![("上海", false)];
    assert!(!offered(&g, "play"));
    g.p[0].lands.push(("佛山", false));
    act(&mut g, "play", 0, 0);
    assert!(!g.p[0].lands[0].1 && g.p[0].lands[1].1);
    g.p[0].lands.push(("长沙", false));
    act(&mut g, "play", 0, 0);
    assert!(g.p[0].lands.iter().all(|l| l.1));
}

#[test]
fn a_factory_built_by_a_route_also_triggers_zhang_jian() {
    let mut g = scenario(1, vec!["张謇", "钱庄"]);
    act(&mut g, "play", 0, 0);
    assert!(g.p[0].has("工兵"));
    g.p[0].lands = vec![
        ("无锡", false),
        ("苏州", false),
        ("镇江", false),
        ("扬州", false),
        ("上海", false),
    ];
    g.p[0].pile = vec!["青岛", "成都", "南通"];
    act(&mut g, "route", 1, 0);
    assert_eq!(g.p[0].hand, ["钱庄", "南通"]);
    act(&mut g, "govern", 1, 0);
    assert_eq!(g.p[0].count("兵工厂"), 2);
    assert_eq!(g.p[0].hand, ["钱庄", "南通", "成都"]);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["南通", "成都", "青岛"]);
}

#[test]
fn hu_shih_triggers_only_on_the_first_event_of_each_turn() {
    let mut g = scenario(8, vec!["胡适", "号外", "号外", "号外"]);
    act(&mut g, "play", 0, 0);
    let start = g.p[0].pile.len();
    act(&mut g, "play", 0, 0);
    assert_eq!(start - g.p[0].pile.len(), 2);
    act(&mut g, "play", 0, 0);
    assert_eq!(start - g.p[0].pile.len(), 3);
    next_round(&mut g);
    let start = g.p[0].pile.len();
    act(&mut g, "play", 0, 0);
    assert_eq!(start - g.p[0].pile.len(), 2);
}

#[test]
fn policy_recovery_and_search_use_different_sources() {
    let mut g = scenario(3, vec!["徐树铮"]);
    g.p[0].discarded_policies = vec!["临时约法", "临时拨款"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["临时拨款"]);
    assert_eq!(g.p[0].discarded_policies, ["临时约法"]);
    let mut g = scenario(7, vec!["康有为"]);
    g.p[0].pile = vec!["乡团公约", "教育章程", "成都"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["教育章程"]);
    assert_eq!(g.p[0].pile, ["乡团公约", "成都"]);
}

#[test]
fn the_southwest_and_the_north_react_to_relative_political_strength() {
    let mut g = scenario(5, vec!["蔡锷", "袁世凯"]);
    g.p[1].org = 4;
    act(&mut g, "play", 0, 0);
    let guard = g.p[0].units.iter().find(|u| u.card == "护国军").unwrap().id;
    let mut assault = g.clone();
    act(&mut assault, "combat", 0, 0);
    act(&mut assault, "aim", guard, 1);
    g.p[0].org = 1;
    act(&mut g, "play", 0, 0);
    assert_eq!((g.p[0].org, g.p[1].org), (0, 2));
    assert!(g.p[0].has("警卫"));
}

#[test]
fn mo_rongxin_counts_the_new_militia_and_caps_recovery() {
    for (before, benefit) in [(0, 1), (2, 3), (5, 4)] {
        let mut g = scenario(6, vec!["莫荣新"]);
        for _ in 0..before {
            g.spawn(0, "民团", false);
        }
        act(&mut g, "play", 0, 0);
        assert_eq!(g.p[0].life, 20 + benefit);
        assert_eq!(
            g.p[0].units.iter().filter(|u| u.card == "民团").count(),
            before + 1
        );
    }
}

#[test]
fn overseas_contacts_can_fund_sun_and_trigger_the_route_draw() {
    let mut g = scenario(2, vec!["孙文"]);
    act(&mut g, "play", 0, 0);
    g.p[0].wealth = 0;
    g.p[0].lands = vec![("泉州", false), ("广州", true), ("杭州", false)];
    g.p[0].pile = vec!["上海", "侨界联络", "武汉"];
    act(&mut g, "route", 2, 0);
    assert_eq!(g.p[0].hand, ["侨界联络"]);
    assert_eq!(g.p[0].wealth, 1);
    act(&mut g, "play", 0, 0);
    assert_eq!((g.p[0].wealth, g.p[0].life), (3, 21));
    assert_eq!(g.p[0].hand, ["武汉"]);
}

#[test]
fn a_city_special_with_a_wealth_cost_also_supports_the_chamber() {
    let mut g = scenario(1, vec![]);
    g.p[0].wealth = 1;
    g.p[0].org = 1;
    g.p[0].lands = vec![("天津", false)];
    let old = g.p[0].pile.len();
    act(&mut g, "site", 0, 0);
    assert_eq!((g.p[0].org, g.p[0].wealth), (2, 0));
    // Two from Tianjin and the reward for reaching two influence.
    assert_eq!(old - g.p[0].pile.len(), 3);
}

#[test]
fn a_route_payment_preview_preserves_the_city_promised_to_the_player() {
    let mut g = scenario(0, vec![]);
    g.p[0].wealth = 1;
    g.p[0].lands = vec![
        ("北京", false),
        ("保定", false),
        ("郑州", true),
        ("昆明", true),
        ("济南", true),
    ];
    act(&mut g, "route", 2, 0);
    let (lands, gold) = g.p[0].route_payment().unwrap();
    let before = g.p[0].wealth;
    act(&mut g, "govern", 2, 0);
    assert_eq!(before - g.p[0].wealth, gold);
    assert_eq!(gold, 1);
    assert!(lands.len() == 2 && lands.iter().all(|&i| g.p[0].lands[i].1));
    assert!(g.p[0].has("警卫"));
}
