use super::*;

fn id(g: &Duel, name: Card) -> usize {
    g.p[0].units.iter().find(|u| u.card == name).unwrap().id
}

fn options(g: &Duel, source: usize) -> Vec<Choice> {
    g.choices()
        .into_iter()
        .filter(|m| matches!(m.0, "activate" | "suppress") && m.1 == source)
        .collect()
}

#[test]
fn sun_can_spend_any_affordable_mix_and_keeps_his_attack() {
    let mut game = scenario(2, vec!["孙文"]);
    act(&mut game, "play", 0, 0);
    let source = id(&game, "孙文");
    game.p[0].lands = vec![
        ("北京", false),
        ("上海", false),
        ("昆明", false),
        ("武汉", true),
    ];
    game.p[0].wealth = 3;
    let plans = options(&game, source);
    assert_eq!(plans.len(), 4);
    for coins in 0..=3 {
        let mut g = game.clone();
        let m = plans.iter().find(|m| m.2 == coins).unwrap();
        let (lands, gold) = g.activation_payment(m).unwrap();
        assert_eq!((lands.len(), gold), (3 - coins, coins));
        if coins == 0 {
            assert!(lands.contains(&2));
        }
        g.apply(m);
        assert_eq!(g.p[0].wealth, 3 - gold);
        for (k, (_, tapped)) in g.p[0].lands.iter().enumerate() {
            assert_eq!(*tapped, k == 3 || lands.contains(&k));
        }
        assert!(!g.p[0].unit(source).unwrap().tapped);
        assert_eq!(g.p[0].units.len(), 2);
        let troop = g.p[0].unit(id(&g, "革命军")).unwrap();
        assert!(troop.fresh && troop.generated);
        assert_eq!((g.p[0].power(troop), stats(troop.card).1), (2, 2));
        // Enough to activate again, but both main phases share one use.
        assert!(options(&g, source).is_empty());
        act(&mut g, "combat", 0, 0);
        assert!(!g.choices().iter().any(|m| m.0 == "aim"));
        act(&mut g, "charge", 0, 0);
        assert!(options(&g, source).is_empty());
        act(&mut g, "end", 0, 0);
        assert!(options(&g, source).is_empty());
        act(&mut g, "end", 0, 0);
        assert!(!options(&g, source).is_empty());
        act(&mut g, "combat", 0, 0);
        assert!(g.choices().iter().any(|m| m.0 == "aim" && m.1 == source));
        act(&mut g, "charge", 0, 0);
        act(&mut g, "activate", source, 0);
    }
}

#[test]
fn a_coin_can_cover_missing_red_but_three_off_colour_cities_cannot() {
    let mut g = scenario(2, vec!["孙文"]);
    act(&mut g, "play", 0, 0);
    let sun = id(&g, "孙文");
    g.p[0].lands = vec![
        ("北京", false),
        ("上海", false),
        ("宜昌", false),
        ("奉天", true),
    ];
    g.p[0].wealth = 0;
    assert!(options(&g, sun).is_empty());
    g.p[0].wealth = 1;
    assert_eq!(options(&g, sun).len(), 1);
    act(&mut g, "activate", sun, 1);
    assert_eq!(g.p[0].wealth, 0);
    assert_eq!(g.p[0].lands.iter().filter(|l| !l.1).count(), 1);
}

#[test]
fn recruiting_grows_the_branch_and_a_recalled_token_is_never_a_hand_card() {
    let mut g = scenario(2, vec!["孙文"]);
    act(&mut g, "play", 0, 0);
    let sun = id(&g, "孙文");
    g.p[0].assets.push("临时约法");
    g.p[0].org = 1;
    act(&mut g, "activate", sun, 3);
    let troop = id(&g, "革命军");
    assert_eq!(g.p[0].org, 2);
    assert!(g.p[0].has("民兵"));
    assert_eq!(g.p[0].power(g.p[0].unit(troop).unwrap()), 3);
    act(&mut g, "end", 0, 0);
    g.p[1].hand = vec!["撤军"];
    g.p[1].wealth = 2;
    act(&mut g, "play", 0, troop);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert!(!g.p[0].has("革命军"));
    assert!(!g.p[0].hand.contains(&"革命军"));
}

#[test]
fn overseas_aid_works_in_either_order_but_only_once_per_game() {
    for first in [["孙文", "侨界联络"], ["侨界联络", "孙文"]] {
        let mut g = scenario(2, Vec::from(first));
        g.p[0].wealth = 6;
        act(&mut g, "play", 0, 0);
        act(&mut g, "play", 0, 0);
        assert_eq!(g.p[0].wealth, 2);
        act(&mut g, "end", 0, 0);
        act(&mut g, "end", 0, 0);
        g.p[0].hand = vec!["侨界联络"];
        act(&mut g, "play", 0, 0);
        assert_eq!(g.p[0].wealth, 1);
    }
}

#[test]
fn zhang_uses_the_current_arsenal_and_can_pay_entirely_in_cash() {
    let mut g = scenario(4, vec!["张作霖"]);
    act(&mut g, "play", 0, 0);
    let zhang = id(&g, "张作霖");
    assert_eq!(g.p[0].assets, ["兵工厂"]);
    g.p[0].wealth = 4;
    let mut dismantled = g.clone();
    act(&mut g, "activate", zhang, 4);
    assert_eq!(g.p[0].wealth, 0);
    assert!(g.p[0].has("新编旅"));
    assert!(!g.p[0].has("奉军步兵"));
    act(&mut dismantled, "skill", 0, 0);
    act(&mut dismantled, "activate", zhang, 4);
    assert!(dismantled.p[0].has("奉军步兵"));
    assert_eq!(
        dismantled.p[0]
            .units
            .iter()
            .filter(|u| u.card == "新编旅")
            .count(),
        1
    );
}

#[test]
fn suppress_requires_two_distinct_ready_targets_and_costs_the_guns_attack() {
    let mut g = scenario(0, vec!["野战炮队"]);
    act(&mut g, "play", 0, 0);
    let gun = id(&g, "野战炮队");
    for c in ["侦骑", "民兵", "护国军", "新编旅"] {
        g.spawn(1, c, false);
    }
    assert!(options(&g, gun).is_empty());
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.p[1].units[0].tapped = true;
    let choices = options(&g, gun);
    assert_eq!(choices.len(), 3);
    let salvo = choices
        .iter()
        .find(|m| m.3.contains("护国军") && m.3.contains("新编旅"))
        .unwrap();
    let mut late = g.clone();
    act(&mut late, "combat", 0, 0);
    act(&mut late, "charge", 0, 0);
    assert!(options(&late, gun).is_empty());
    let before = g.p[0].wealth;
    g.apply(salvo);
    assert_eq!(g.p[0].wealth, before - 4);
    assert!(g.p[0].unit(gun).unwrap().tapped);
    assert_eq!(
        g.p[1].units.iter().map(|u| u.tapped).collect::<Vec<_>>(),
        [true, false, true, true]
    );
    act(&mut g, "combat", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "aim" && m.1 == gun));
}

#[test]
fn huang_recruits_only_before_combat_and_his_volunteers_leave_at_end_step() {
    let mut g = scenario(2, vec!["黄兴"]);
    act(&mut g, "play", 0, 0);
    let huang = id(&g, "黄兴");
    act(&mut g, "activate", huang, 3);
    assert_eq!(
        g.p[0]
            .units
            .iter()
            .filter(|u| u.card == "民兵" && !u.fresh)
            .count(),
        4
    );
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[0].units.iter().filter(|u| u.card == "民兵").count(), 2);
    act(&mut g, "end", 0, 0);
    act(&mut g, "combat", 0, 0);
    act(&mut g, "charge", 0, 0);
    assert!(options(&g, huang).is_empty());
}

#[test]
fn a_forecast_explains_modified_stats_and_bonus_units_without_drawing_or_spending() {
    let mut g = scenario(2, vec!["孙文"]);
    act(&mut g, "play", 0, 0);
    g.p[0].org = 1;
    g.p[0].assets.push("临时约法");
    let i = g
        .choices()
        .iter()
        .position(|m| m.0 == "activate" && g.p[0].unit(m.1).unwrap().card == "孙文")
        .unwrap();
    let summary = g.activation_preview(i).unwrap();
    assert!(
        summary.contains("革命军 3/2")
            && summary.contains("民兵 1/1")
            && summary.contains("影响力 +1")
    );
    assert_eq!(g.p[0].org, 1);
    let mut tutor = scenario(7, vec!["梁启超"]);
    act(&mut tutor, "play", 0, 0);
    tutor.p[0].pile = vec!["教育章程", "临时约法"];
    let i = tutor
        .choices()
        .iter()
        .position(|m| m.0 == "activate")
        .unwrap();
    let preview = tutor.activation_preview(i).unwrap();
    assert!(preview.contains("手牌 +1"));
    assert!(!preview.contains("临时约法"));
    assert!(tutor.p[0].hand.is_empty());
}

#[test]
fn life_and_influence_costs_cannot_be_substituted_with_money() {
    let mut g = scenario(4, vec!["张宗昌"]);
    g.p[0].life = 4;
    act(&mut g, "play", 0, 0);
    let zhang = id(&g, "张宗昌");
    assert!(options(&g, zhang).is_empty());
    g.p[0].life = 3;
    act(&mut g, "activate", zhang, 3);
    assert_eq!(g.p[0].life, 1);
    assert_eq!(
        g.p[0].units.iter().filter(|u| u.card == "新编旅").count(),
        2
    );
    let mut g = scenario(3, vec!["袁世凯"]);
    act(&mut g, "play", 0, 0);
    let yuan = id(&g, "袁世凯");
    assert!(options(&g, yuan).is_empty());
    g.p[0].org = 1;
    act(&mut g, "activate", yuan, 5);
    assert_eq!(g.p[0].org, 0);
    assert_eq!(g.p[0].units.iter().filter(|u| u.card == "警卫").count(), 3);
}

#[test]
fn two_patrols_share_a_single_muster_and_only_the_source_taps() {
    let mut g = scenario(6, vec!["桂军巡防营", "桂军巡防营"]);
    for _ in 0..2 {
        act(&mut g, "play", 0, 0);
    }
    let first = g.p[0].units[0].id;
    let second = g.p[0].units[1].id;
    assert!(options(&g, first).is_empty());
    for _ in 0..2 {
        act(&mut g, "end", 0, 0);
    }
    assert!(!options(&g, second).is_empty());
    act(&mut g, "activate", first, 3);
    assert!(g.p[0].unit(first).unwrap().tapped);
    assert!(!g.p[0].unit(second).unwrap().tapped);
    assert!(options(&g, second).is_empty());
    assert!(g.p[0].has("民团"));
}

#[test]
fn a_fallen_commander_leaves_a_permanent_unit_once_combat_is_resolved() {
    for (f, leader, recruit) in [(2, "黄兴", "民兵"), (5, "蔡锷", "护国军")] {
        let mut g = scenario(f, vec![leader]);
        act(&mut g, "play", 0, 0);
        g.spawn(1, "直系混成旅", false);
        let enemy = g.p[1].units[0].id;
        let source = id(&g, leader);
        let count = |g: &Duel| g.p[0].units.iter().filter(|u| u.card == recruit).count();
        let n = count(&g);
        for _ in 0..2 {
            act(&mut g, "end", 0, 0);
        }
        act(&mut g, "combat", 0, 0);
        act(&mut g, "aim", source, 1);
        act(&mut g, "charge", 0, 0);
        act(&mut g, "guard", enemy, source);
        act(&mut g, "defend", 0, 0);
        assert_eq!(count(&g), n);
        for _ in 0..2 {
            act(&mut g, "pass", 0, 0);
        }
        assert!(g.p[0].unit(source).is_none());
        assert!(options(&g, source).is_empty());
        assert_eq!(count(&g), n + 1);
        act(&mut g, "end", 0, 0);
        assert_eq!(count(&g), n + 1);
    }
}
