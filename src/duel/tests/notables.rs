use super::*;

fn unit_id(g: &Duel, name: Card) -> usize {
    g.p[0].units.iter().find(|u| u.card == name).unwrap().id
}

fn activate(g: &mut Duel, name: Card, gold: usize) {
    act(g, "activate", unit_id(g, name), gold);
}

fn count(g: &Duel, name: Card) -> usize {
    g.p[0].units.iter().filter(|u| u.card == name).count()
}

fn next_turn(g: &mut Duel) {
    act(g, "end", 0, 0);
    act(g, "end", 0, 0);
}

#[test]
fn all_legends_have_playable_homes_and_a_historical_note() {
    let lists: Vec<_> = (0..PRESETS).map(|i| preset(i).1).collect();
    for &(c, _, _, _) in crate::deck::CARDS {
        if legend(c) {
            assert!(lists.iter().any(|list| list.contains(&c)), "{c}");
            assert!(stats(c).1 > 0, "{c}");
            assert!(crate::flavor::read(c).is_some(), "{c}");
        }
    }
}

#[test]
fn two_city_activations_need_chen_and_cannot_reuse_a_spent_city() {
    let mut g = scenario(1, vec![]);
    g.spawn(0, "陈济棠", false);
    g.spawn(0, "陈炯明", false);
    g.p[0].lands = vec![
        ("杭州", false),
        ("青岛", false),
        ("太原", false),
        ("郑州", false),
    ];
    act(&mut g, "site", 0, 0);
    let mut without = g.clone();
    without.recall_unit(0, unit_id(&g, "陈炯明"));
    assert!(!without.choices().iter().any(|m| m.0 == "site"));
    act(&mut g, "site", 1, 0);
    assert_eq!(g.p[0].wealth, 23);
    assert!(!g.choices().iter().any(|m| m.0 == "site"));
    next_turn(&mut g);
    assert!(!g.choices().iter().any(|m| m.0 == "site" && m.1 < 2));
    act(&mut g, "site", 2, 0);
    act(&mut g, "site", 3, 0);
}

#[test]
fn guards_from_jinan_arrive_after_the_city_rallies_existing_tokens() {
    let mut g = scenario(0, vec![]);
    g.spawn(0, "韩复榘", false);
    g.spawn(0, "民团", false);
    g.p[0].lands = vec![("济南", false), ("杭州", false)];
    next_turn(&mut g);
    act(&mut g, "site", 0, 0);
    assert_eq!(count(&g, "民团"), 3);
    let p = &g.p[0];
    assert_eq!(
        p.units
            .iter()
            .filter(|u| u.card == "民团")
            .map(|u| p.power(u))
            .collect::<Vec<_>>(),
        [2, 1, 1]
    );
    next_turn(&mut g);
    act(&mut g, "site", 1, 0);
    assert_eq!(count(&g, "民团"), 4);
}

#[test]
fn merchants_and_bankers_choose_their_effect_by_payment_without_leaking_draws() {
    for hero in ["陈廉伯", "宋子文"] {
        let mut game = scenario(1, vec![hero]);
        act(&mut game, "play", 0, 0);
        assert_eq!(game.p[0].wealth, if hero == "宋子文" { 18 } else { 17 });
        game.p[0].wealth = 2;
        game.p[0].lands = vec![("江门", false), ("上海", false)];
        game.p[0].pile = vec!["宁波"];
        for coins in 0..=2 {
            let mut g = game.clone();
            let k = g
                .choices()
                .iter()
                .position(|m| m.0 == "activate" && m.2 == coins)
                .unwrap();
            let text = g.activation_preview(k).unwrap();
            assert!(!text.contains("宁波"));
            activate(&mut g, hero, coins);
            assert!(!g.choices().iter().any(|m| m.0 == "activate"));
            match hero {
                "宋子文" if coins == 0 => {
                    assert!(text.contains("财富 +3"));
                    assert_eq!(g.p[0].wealth, 5);
                    assert!(g.p[0].hand.is_empty());
                }
                "宋子文" => {
                    assert!(text.contains("手牌 +1"));
                    assert_eq!(g.p[0].hand, ["宁波"]);
                    assert_eq!(g.p[0].wealth, 2 - coins);
                    assert_eq!(g.ability_draws, [["宋子文", "宁波"]]);
                }
                _ => {
                    let v = g.p[0].units.last().unwrap();
                    let result = if coins == 0 { "民团" } else { "护商队" };
                    assert_eq!(v.card, result);
                    assert!(v.generated && text.contains(result));
                    assert_eq!(g.p[0].power(v), [1, 3, 2][coins]);
                }
            }
        }
    }
}

#[test]
fn a_peaceful_turn_pays_xu_once_but_attacking_forfeits_it() {
    let mut g = scenario(3, vec![]);
    g.spawn(0, "徐世昌", false);
    g.spawn(0, "侦骑", false);
    g.p[0].life = 12;
    let mut peace = g.clone();
    act(&mut peace, "end", 0, 0);
    assert_eq!((peace.p[0].life, peace.p[0].wealth), (14, 21));
    act(&mut g, "combat", 0, 0);
    let scout = unit_id(&g, "侦骑");
    act(&mut g, "aim", scout, 1);
    act(&mut g, "charge", 0, 0);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "end", 0, 0);
    assert_eq!((g.p[0].life, g.p[0].wealth), (12, 20));
}

#[test]
fn wuchang_only_doubles_after_wuhan_is_deployed_even_if_it_enters_tapped() {
    let mut g = scenario(3, vec!["黎元洪"]);
    g.p[0].pile = vec!["北京", "武汉", "上海"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["武汉"]);
    assert_eq!(g.p[0].pile, ["北京", "上海"]);
    assert!(g.ability_draws.is_empty());
    let mut held = g.clone();
    activate(&mut held, "黎元洪", 3);
    assert_eq!(count(&held, "民兵"), 1);
    act(&mut g, "play", 0, 0);
    activate(&mut g, "黎元洪", 3);
    assert_eq!(count(&g, "民兵"), 2);
    assert!(
        g.p[0]
            .units
            .iter()
            .filter(|v| v.card == "民兵")
            .all(|u| !u.fresh)
    );
}

#[test]
fn zhang_fetches_puyi_and_restores_the_entire_guard_for_one_turn() {
    let mut g = scenario(7, vec!["张勋"]);
    g.p[0].pile = vec!["杭州", "北京", "溥仪", "重庆", "上海"];
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["溥仪"]);
    let mut lone = g.clone();
    activate(&mut lone, "张勋", 3);
    let u = &lone.p[0].units[1];
    assert!(u.fresh && lone.p[0].power(u) == 2);
    act(&mut g, "play", 0, 0);
    next_turn(&mut g);
    assert_eq!(count(&g, "警卫"), 1);
    activate(&mut g, "张勋", 3);
    assert_eq!(count(&g, "警卫"), 2);
    let p = &g.p[0];
    assert!(
        p.units
            .iter()
            .filter(|u| u.card == "警卫")
            .all(|u| p.power(u) == 4 && !u.fresh)
    );
    let gold = p.wealth;
    next_turn(&mut g);
    assert_eq!(g.p[0].wealth, gold + 2);
    assert_eq!(count(&g, "警卫"), 2);
    assert_eq!(g.p[0].power(&g.p[0].units[2]), 2);
}

#[test]
fn feng_guozhang_protects_armies_aimed_at_the_organization_and_stacks_with_wu() {
    let mut g = scenario(0, vec![]);
    g.p[1].org = 4;
    for c in ["冯国璋", "吴佩孚", "野战炮队", "侦骑", "上海商人"] {
        g.spawn(0, c, false);
    }
    next_turn(&mut g);
    let feng = unit_id(&g, "冯国璋");
    let wu = unit_id(&g, "吴佩孚");
    let gun = unit_id(&g, "野战炮队");
    let scout = unit_id(&g, "侦骑");
    let trader = unit_id(&g, "上海商人");
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", scout, 2);
    assert!(g.p[0].unit(scout).unwrap().vigilant());
    act(&mut g, "aim", scout, 0);
    act(&mut g, "aim", scout, 1);
    assert!(!g.p[0].unit(scout).unwrap().vigilant());
    for id in [feng, gun, trader] {
        act(&mut g, "aim", id, 2);
    }
    act(&mut g, "aim", wu, 1);
    act(&mut g, "charge", 0, 0);
    let ready = |id| !g.p[0].unit(id).unwrap().tapped;
    assert!(ready(feng) && ready(gun));
    assert!(!ready(trader));
    assert_ne!(ready(wu), ready(scout));
}

#[test]
fn feng_yuxiang_can_turn_back_only_after_an_actual_attack() {
    let mut g = scenario(0, vec!["冯玉祥"]);
    act(&mut g, "play", 0, 0);
    g.p[1].org = 2;
    let feng = unit_id(&g, "冯玉祥");
    assert!(!g.choices().iter().any(|m| m.0 == "activate"));
    act(&mut g, "combat", 0, 0);
    let mut skip = g.clone();
    act(&mut skip, "charge", 0, 0);
    assert!(!skip.choices().iter().any(|m| m.0 == "activate"));
    act(&mut g, "aim", feng, 1);
    act(&mut g, "charge", 0, 0);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert!(g.p[0].unit(feng).unwrap().tapped);
    let k = g.choices().iter().position(|m| m.0 == "activate").unwrap();
    let preview = g.activation_preview(k).unwrap();
    assert!(preview.contains("重置 1 支军队") && preview.contains("对方影响力 −2"));
    activate(&mut g, "冯玉祥", 2);
    assert_eq!(g.p[1].org, 0);
    assert!(!g.p[0].unit(feng).unwrap().tapped);
}

#[test]
fn wang_retrieves_only_the_latest_policy_and_draws_only_if_no_opposing_org() {
    let mut g = scenario(2, vec!["汪精卫"]);
    act(&mut g, "play", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "activate"));
    g.p[0].pile = vec!["广州"];
    g.p[0].assets = vec!["全民动员", "临时约法", "钱庄"];
    let mut no_org = g.clone();
    g.p[1].org = 1;
    activate(&mut g, "汪精卫", 2);
    assert_eq!(g.p[0].hand, ["临时约法"]);
    assert_eq!(g.p[0].assets, ["全民动员", "钱庄"]);
    assert_eq!(g.p[1].org, 0);
    activate(&mut no_org, "汪精卫", 2);
    assert_eq!(no_org.p[0].hand, ["临时约法", "广州"]);
    assert_eq!(no_org.ability_draws, [["汪精卫", "广州"]]);
}

#[test]
fn li_and_bai_pin_the_strongest_ready_units_and_let_the_army_push_through() {
    let mut g = scenario(2, vec!["白崇禧"]);
    for c in ["上海商人", "直系混成旅", "敢死队", "野战炮队", "护国第一军"] {
        g.spawn(1, c, false);
    }
    g.p[1].units[4].tapped = true;
    let mut alone = g.clone();
    act(&mut alone, "play", 0, 0);
    assert!(alone.p[1].units[1].tapped && !alone.p[1].units[2].tapped);
    g.spawn(0, "李宗仁", false);
    g.spawn(0, "革命军", false);
    act(&mut g, "play", 0, 0);
    let enemy = &g.p[1].units;
    assert!(enemy[1].tapped && enemy[2].tapped);
    assert!(!enemy[0].tapped && !enemy[3].tapped);
    activate(&mut g, "李宗仁", 3);
    let p = &g.p[0];
    assert_eq!(count(&g, "革命军"), 2);
    assert!(
        p.units
            .iter()
            .filter(|u| u.card == "革命军")
            .all(|u| p.power(u) == 3 && p.breaks_through(u))
    );
    let temp = p.units.iter().find(|u| u.temporary).unwrap();
    assert!(!temp.fresh && temp.generated);
    act(&mut g, "end", 0, 0);
    assert_eq!(count(&g, "革命军"), 1);
    let p = &g.p[0];
    let remaining = p.unit(unit_id(&g, "革命军")).unwrap();
    assert_eq!(p.power(remaining), 2);
    assert!(!p.breaks_through(remaining));
}

#[test]
fn dai_reveals_only_to_the_human_controller_and_earns_once_per_opposing_turn() {
    let mut g = scenario(2, vec!["戴笠"]);
    g.p[1].hand = vec!["号外", "号外"];
    let mut computer = g.clone();
    computer.actor = 1;
    computer.active = 1;
    computer.p[1].hand = vec!["戴笠", "重庆"];
    computer.p[1].wealth = 3;
    act(&mut computer, "play", 0, 0);
    assert!(computer.revealed.is_none());
    assert!(!computer.log.iter().any(|s| s.contains("重庆")));
    act(&mut g, "play", 0, 0);
    assert_eq!(g.revealed, Some(("戴笠", vec!["号外", "号外"])));
    assert!(g.p[0].hand.is_empty() && g.ability_draws.is_empty());
    let gold = g.p[0].wealth;
    act(&mut g, "end", 0, 0);
    assert!(g.revealed.is_none());
    g.p[1].wealth = 2;
    for _ in 0..2 {
        act(&mut g, "play", 0, 0);
    }
    assert_eq!(g.p[0].wealth, gold + 1);
}

#[test]
fn yan_uses_either_taiyuan_or_an_arsenal_and_sun_needs_five_distinct_cities() {
    let mut g = scenario(0, vec![]);
    g.spawn(0, "阎锡山", false);
    g.spawn(0, "孙传芳", false);
    g.p[0].lands = vec![
        ("杭州", true),
        ("济南", true),
        ("福州", true),
        ("南昌", true),
    ];
    let mut small = g.clone();
    activate(&mut small, "阎锡山", 3);
    activate(&mut small, "孙传芳", 4);
    assert_eq!(count(&small, "工兵"), 1);
    assert_eq!(count(&small, "警卫"), 1);
    let mut factory = g.clone();
    factory.p[0].assets.push("兵工厂");
    activate(&mut factory, "阎锡山", 3);
    assert_eq!(count(&factory, "野战炮队"), 1);
    g.p[0].lands.push(("太原", true));
    activate(&mut g, "阎锡山", 3);
    activate(&mut g, "孙传芳", 4);
    assert_eq!(count(&g, "野战炮队"), 1);
    assert_eq!(count(&g, "警卫"), 2);
}

#[test]
fn long_yun_builds_a_road_with_one_wealth_and_a_kunming_supply_card() {
    let mut g = scenario(5, vec![]);
    g.spawn(0, "龙云", false);
    g.p[0].pile = vec!["蒙自"];
    let mut remote = g.clone();
    activate(&mut remote, "龙云", 4);
    assert_eq!(remote.p[0].wealth, 17);
    assert!(remote.p[0].hand.is_empty());
    g.p[0].lands.push(("昆明", true));
    activate(&mut g, "龙云", 4);
    assert_eq!(g.p[0].wealth, 17);
    assert_eq!(g.ability_draws, [["龙云", "蒙自"]]);
    let id = unit_id(&g, "筑路工程师");
    g.recall_unit(0, id);
    assert_eq!(g.p[0].hand, ["蒙自"]);
}
