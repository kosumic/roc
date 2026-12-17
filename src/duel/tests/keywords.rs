use super::*;

fn has(p: &Player, id: usize, keyword: Card) -> bool {
    p.keywords(p.unit(id).unwrap()).contains(&keyword)
}

#[test]
fn recruited_infantry_has_vigilance_but_needs_a_turn_before_attacking() {
    let mut g = scenario(0, vec!["吴佩孚"]);
    act(&mut g, "play", 0, 0);
    let wu = g.p[0].units[0].id;
    act(&mut g, "activate", wu, 3);
    let infantry = g.p[0].units[1].id;
    assert!(has(&g.p[0], infantry, "警戒"));
    act(&mut g, "combat", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "aim"));
    act(&mut g, "charge", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    g.spawn(1, "侦骑", false);
    let cavalry = g.p[1].units[0].id;
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", infantry, 1);
    act(&mut g, "charge", 0, 0);
    assert!(!g.p[0].unit(infantry).unwrap().tapped);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert_eq!(g.p[1].life, 18);
    act(&mut g, "end", 0, 0);
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", cavalry, 1);
    act(&mut g, "charge", 0, 0);
    act(&mut g, "guard", infantry, cavalry);
}

#[test]
fn wu_grants_one_extra_vigilance_only_for_a_joint_attack_at_the_same_target() {
    let mut g = scenario(0, vec![]);
    g.p[1].org = 6;
    for c in ["北洋步兵", "直系混成旅", "吴佩孚"] {
        g.spawn(0, c, false);
    }
    let infantry = g.p[0].units[0].id;
    let brigade = g.p[0].units[1].id;
    let wu = g.p[0].units[2].id;
    act(&mut g, "end", 0, 0);
    act(&mut g, "end", 0, 0);
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", infantry, 1);
    act(&mut g, "aim", brigade, 2);
    assert!(!has(&g.p[0], brigade, "警戒"));
    act(&mut g, "aim", brigade, 0);
    act(&mut g, "aim", brigade, 1);
    assert!(has(&g.p[0], brigade, "警戒"));
    act(&mut g, "aim", infantry, 0);
    assert!(!has(&g.p[0], brigade, "警戒"));
    act(&mut g, "aim", infantry, 1);
    act(&mut g, "aim", wu, 1);
    assert!(!has(&g.p[0], wu, "警戒"));
    act(&mut g, "charge", 0, 0);
    assert!(!g.p[0].unit(infantry).unwrap().tapped);
    assert!(!g.p[0].unit(brigade).unwrap().tapped);
    assert!(g.p[0].unit(wu).unwrap().tapped);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert!(has(&g.p[0], infantry, "警戒"));
    assert!(!has(&g.p[0], brigade, "警戒"));
}

#[test]
fn trample_hits_the_chosen_organization_for_excess_or_the_full_amount_if_recalled() {
    let mut g = scenario(5, vec!["护国第一军", "撤军"]);
    g.p[1].org = 6;
    act(&mut g, "skill", 0, 0);
    act(&mut g, "play", 0, 0);
    let army = g.p[0].units[0].id;
    assert!(has(&g.p[0], army, "迅捷") && has(&g.p[0], army, "铁蹄"));
    g.spawn(1, "北洋步兵", false);
    g.spawn(1, "敢死队", false);
    let guard = g.p[1].units[0].id;
    let volunteers = g.p[1].units[1].id;
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", army, 2);
    act(&mut g, "charge", 0, 0);
    assert!(
        !g.choices()
            .iter()
            .any(|m| m.0 == "guard" && m.1 == volunteers)
    );
    act(&mut g, "guard", guard, army);
    act(&mut g, "defend", 0, 0);
    let mut recalled = g.clone();
    act(&mut recalled, "play", 0, guard);
    for game in [&mut g, &mut recalled] {
        act(game, "pass", 0, 0);
        act(game, "pass", 0, 0);
        if game.phase == Assign {
            act(game, "damage", 0, 0);
        }
        assert_eq!(game.p[1].life, 20);
        act(game, "end", 0, 0);
        assert!(!has(&game.p[0], army, "迅捷"));
        assert!(!has(&game.p[0], army, "铁蹄"));
    }
    assert_eq!(g.p[1].org, 3);
    assert_eq!(recalled.p[1].org, 1);
}

#[test]
fn being_ready_is_distinct_from_haste_and_temporary_service() {
    let mut g = scenario(0, vec!["侦骑", "黄兴"]);
    act(&mut g, "play", 0, 0);
    act(&mut g, "play", 0, 0);
    let cavalry = g.p[0].units[0].id;
    let huang = g.p[0].units[1].id;
    let regular = g.p[0].units[2].id;
    act(&mut g, "activate", huang, 3);
    let temporary = g.p[0].units.last().unwrap().id;
    assert!(has(&g.p[0], regular, "迅捷") && !has(&g.p[0], regular, "临时"));
    assert!(has(&g.p[0], temporary, "迅捷") && has(&g.p[0], temporary, "临时"));
    act(&mut g, "end", 0, 0);
    assert!(g.p[0].unit(temporary).is_none());
    act(&mut g, "end", 0, 0);
    assert!(has(&g.p[0], cavalry, "迅捷"));
    assert!(!has(&g.p[0], huang, "迅捷"));
    assert!(!has(&g.p[0], regular, "迅捷"));
    act(&mut g, "combat", 0, 0);
    assert!(g.choices().iter().any(|m| m.0 == "aim" && m.1 == regular));
}
