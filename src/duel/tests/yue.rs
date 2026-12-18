use super::*;

const YUE: usize = 9;

fn units(g: &Duel, name: Card) -> usize {
    g.p[0].units.iter().filter(|u| u.card == name).count()
}

#[test]
fn city_improvement_restores_production_but_not_the_once_only_order() {
    let mut g = scenario(YUE, vec![]);
    g.p[0].lands = vec![("杭州", false), ("佛山", true)];
    let mut ordinary = g.clone();
    act(&mut ordinary, "skill", 1, 0);
    assert!(ordinary.p[0].hand.is_empty());
    assert!(!ordinary.p[0].lands[1].1);

    act(&mut g, "site", 0, 0);
    assert!(g.p[0].lands[0].1);
    act(&mut g, "skill", 0, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    assert!(!g.p[0].lands[0].1);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    assert!(
        !g.choices()
            .iter()
            .any(|m| m.0 == "skill" || m.0 == "site" && m.1 == 0)
    );
}

#[test]
fn two_city_orders_fund_the_first_division_and_reward_a_peaceful_turn() {
    let mut g = scenario(YUE, vec!["广州市政厅", "海珠桥", "陈炯明", "粤军第一师"]);
    g.p[0].lands = vec![("杭州", true), ("无锡", true)];
    for _ in 0..3 {
        act(&mut g, "play", 0, 0);
    }
    assert_eq!(g.p[0].org, 2);
    assert_eq!(units(&g, "工兵"), 1);
    assert!(g.choices().iter().any(|m| m.city_target() == Some(1)));
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "influence", 0, 0);
    let coin = g.p[0].wealth;
    act(&mut g, "site", 0, 0);
    assert_eq!(g.p[0].wealth, coin + 1);
    assert!(!g.p[0].lands[0].1);
    assert_eq!(g.p[0].fee("粤军第一师"), "3白绿");
    act(&mut g, "site", 1, 0);
    assert!(g.p[0].lands[1].1);
    assert_eq!(g.p[0].wealth, coin + 1);
    assert_eq!(g.p[0].fee("粤军第一师"), "2白绿");
    let hand = g.p[0].hand.len();
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[0].hand.len(), hand + 1);
}

fn elect(g: &mut Duel, city: usize, coins: usize) {
    let order = g
        .choices()
        .into_iter()
        .find(|m| m.city_target() == Some(city) && m.2 == coins)
        .unwrap();
    g.apply(&order);
}

#[test]
fn voters_choose_one_city_independently_of_payment_even_before_its_first_order() {
    let mut g = scenario(YUE, vec!["陈炯明"]);
    act(&mut g, "play", 0, 0);
    assert!(!g.choices().iter().any(|m| m.city_target().is_some()));
    g.p[0].lands = vec![
        ("杭州", false),
        ("桂林", false),
        ("长沙", false),
        ("南宁", true),
    ];
    g.p[0].wealth = 3;
    for coins in 0..=3 {
        let mut game = g.clone();
        elect(&mut game, 3, coins);
        let p = &game.p[0];
        assert_eq!(p.wealth, 3 - coins);
        assert_eq!(p.lands.iter().filter(|l| l.1).count(), 3 - coins);
        assert!(p.autonomous(3) && !p.lands[3].1 && !p.autonomous(1));
        assert!(!game.choices().iter().any(|m| m.city_target().is_some()));
        // Election doesn't bypass Nanning's requirement for a token.
        assert!(game.site_block(0, 3).is_some());
        game.spawn(0, "工兵", false);
        act(&mut game, "site", 3, 0);
        assert_eq!(units(&game, "民团"), 2);
    }
}

#[test]
fn an_election_cannot_resolve_if_paying_wealth_ends_the_game() {
    let mut g = scenario(1, vec![]);
    g.spawn(0, "陈炯明", false);
    g.p[0].assets.push("大生纱厂");
    g.p[0].lands = vec![("桂林", true)];
    g.p[0].pile.clear();
    g.p[0].life = 1;
    let moves = g.choices();
    let k = moves
        .iter()
        .position(|m| m.city_target() == Some(0))
        .unwrap();
    let preview = g.activation_preview(k).unwrap();
    assert!(preview.contains("统治力归零") && preview.contains("自治无法生效"));
    assert_eq!(g.winner, None);
    g.apply(&moves[k]);
    assert_eq!(g.winner, Some(1));
    assert!(!g.p[0].autonomous(0));
}

#[test]
fn autonomy_restores_a_spent_order_each_turn_and_survives_chen() {
    let mut g = scenario(YUE, vec![]);
    g.p[0].lands = vec![("杭州", false), ("桂林", false)];
    act(&mut g, "site", 1, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.spawn(0, "陈炯明", false);
    let chen = g.p[0].units.iter().find(|u| u.card == "陈炯明").unwrap().id;
    assert!(g.site_block(0, 1).is_some());
    elect(&mut g, 1, 3);
    act(&mut g, "site", 1, 0);
    assert_eq!(units(&g, "民团"), 2);
    assert_eq!(g.p[0].fee("粤军第一师"), "3白绿");
    act(&mut g, "skill", 1, 0);
    assert!(!g.p[0].lands[1].1);
    assert!(g.site_block(0, 1).is_some());
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    assert!(!g.choices().iter().any(|m| m.city_target() == Some(1)));
    g.recall_unit(0, chen);
    act(&mut g, "site", 1, 0);
    assert_eq!(units(&g, "民团"), 3);
    assert!(g.site_block(0, 0).is_some());
}

#[test]
fn election_cannot_repeat_todays_order_and_peace_requires_no_attack() {
    let mut g = scenario(YUE, vec![]);
    g.spawn(0, "陈炯明", false);
    let chen = g.p[0].units[0].id;
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.p[0].lands = vec![("杭州", false), ("桂林", false)];
    act(&mut g, "site", 0, 0);
    elect(&mut g, 0, 3);
    assert!(!g.p[0].lands[0].1);
    assert!(g.site_block(0, 0).is_some());
    let hand = g.p[0].hand.len();
    let mut one = g.clone();
    act(&mut one, "end", 0, 0);
    assert_eq!(one.p[0].hand.len(), hand);
    act(&mut g, "combat", 0, 0);
    let mut attack = g.clone();
    act(&mut attack, "aim", chen, 1);
    for action in ["charge", "defend", "pass", "pass"] {
        act(&mut attack, action, 0, 0);
    }
    act(&mut attack, "site", 1, 0);
    act(&mut attack, "end", 0, 0);
    assert_eq!(attack.p[0].hand.len(), hand);
    act(&mut g, "charge", 0, 0);
    act(&mut g, "site", 1, 0);
    assert!(!g.choices().iter().any(|m| m.city_target().is_some()));
    // Draw once, before discarding to seven.
    g.p[0].hand = vec!["广州"; 7];
    act(&mut g, "end", 0, 0);
    assert_eq!(g.p[0].hand.len(), 8);
    act(&mut g, "discard", 0, 0);
    assert_eq!(g.p[0].hand.len(), 7);
    assert_eq!(g.active, 1);
}

#[test]
fn deng_finds_the_nearest_division_and_guangdong_can_return_in_force() {
    let mut g = scenario(YUE, vec!["邓铿", "粤军回师"]);
    g.p[0].pile = vec!["粤军第一师", "第四军", "杭州"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand.last(), Some(&"第四军"));
    assert_eq!(g.p[0].pile, ["粤军第一师", "杭州"]);
    let mut early = g.clone();
    act(&mut early, "play", 0, 0);
    assert!(
        early.p[0]
            .units
            .iter()
            .skip(1)
            .all(|u| u.fresh && !u.breakthrough)
    );
    g.p[0].lands.push(("杭州", false));
    act(&mut g, "site", 0, 0);
    act(&mut g, "play", 0, 0);
    assert_eq!(units(&g, "警卫"), 2);
    assert!(
        g.p[0]
            .units
            .iter()
            .skip(1)
            .all(|u| !u.fresh && u.breakthrough)
    );
}

#[test]
fn li_and_zhang_give_the_fourth_army_one_shared_bonus_and_a_paid_assault() {
    let mut g = scenario(YUE, vec!["李济深", "张发奎"]);
    for _ in 0..2 {
        act(&mut g, "play", 0, 0);
    }
    let li = g.p[0].units[0].id;
    let zhang = g.p[0].units[1].id;
    act(&mut g, "activate", li, 3);
    let fourth = &g.p[0].units[2];
    assert_eq!(
        (fourth.card, g.p[0].power(fourth), fourth.fresh),
        ("第四军", 3, false)
    );
    act(&mut g, "activate", zhang, 2);
    let fourth = &g.p[0].units[2];
    assert_eq!(g.p[0].power(fourth), 4);
    assert!(g.p[0].breaks_through(fourth));
    act(&mut g, "end", 0, 0);
    let fourth = &g.p[0].units[2];
    assert_eq!(g.p[0].power(fourth), 3);
    assert!(!g.p[0].breaks_through(fourth));
}

#[test]
fn tingsiqiao_reinforcement_only_pins_ready_units_and_draws_one() {
    let mut g = scenario(YUE, vec!["汀泗桥之战"]);
    g.spawn(0, "侦骑", false);
    for c in ["学员", "北洋步兵", "张作霖", "陈济棠"] {
        g.spawn(1, c, false);
    }
    g.p[1].units[2].tapped = true;
    let mut normal = g.clone();
    act(&mut normal, "play", 0, 0);
    assert!(normal.p[1].units[3].tapped && !normal.p[1].units[1].tapped);
    assert!(normal.p[0].hand.is_empty());
    act(&mut g, "reinforce", 0, 0);
    assert_eq!(g.p[0].hand.len(), 1);
    assert!(g.p[1].units[1].tapped && g.p[1].units[3].tapped && !g.p[1].units[0].tapped);
    assert!(g.p[0].breaks_through(&g.p[0].units[0]));
}
