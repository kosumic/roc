use super::*;

const NEW_GUI: usize = 10;

fn recruit(g: &mut Duel, name: Card) -> usize {
    g.spawn(0, name, false);
    let u = g.p[0].units.last_mut().unwrap();
    u.fresh = false;
    u.id
}

fn strength(g: &Duel, id: usize) -> (i32, bool) {
    let p = &g.p[0];
    let u = p.unit(id).unwrap();
    (p.power(u), p.breaks_through(u))
}

#[test]
fn changing_targets_previews_the_joint_attack_and_only_confirmation_grows_influence() {
    let mut g = scenario(NEW_GUI, vec![]);
    let seventh = recruit(&mut g, "第七军");
    recruit(&mut g, "学生");
    assert!(!g.choices().iter().any(|m| m.0 == "skill"));
    let li = recruit(&mut g, "李宗仁");
    g.p[0].org = 3;
    g.p[1].org = 2;
    act(&mut g, "skill", 0, 0);
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", seventh, 1);
    act(&mut g, "aim", li, 2);
    assert_eq!(strength(&g, seventh), (3, false));
    assert_eq!(strength(&g, li), (3, false));
    act(&mut g, "aim", li, 0);
    act(&mut g, "aim", li, 1);
    assert_eq!(strength(&g, seventh), (6, true));
    assert_eq!(strength(&g, li), (4, true));
    act(&mut g, "aim", seventh, 0);
    assert_eq!(strength(&g, li), (3, false));
    act(&mut g, "aim", seventh, 1);
    assert_eq!(g.p[0].org, 3);
    assert!(g.p[0].hand.is_empty());
    act(&mut g, "charge", 0, 0);
    assert_eq!((g.p[0].org, g.p[0].hand.len()), (4, 1));
    assert!(g.p[0].unit(seventh).unwrap().tapped);
    assert!(!g.p[0].unit(li).unwrap().tapped);
    act(&mut g, "defend", 0, 0);
    act(&mut g, "pass", 0, 0);
    act(&mut g, "pass", 0, 0);
    assert_eq!(g.p[1].life, 10);
    act(&mut g, "end", 0, 0);
    assert_eq!(strength(&g, seventh), (3, false));
    act(&mut g, "end", 0, 0);
    assert!(!g.choices().iter().any(|m| m.0 == "skill"));
}

#[test]
fn students_do_not_complete_a_group_and_two_successful_groups_draw_only_once() {
    let mut g = scenario(NEW_GUI, vec![]);
    let a = recruit(&mut g, "第七军");
    let b = recruit(&mut g, "北洋步兵");
    let scholar = recruit(&mut g, "学生");
    let c = recruit(&mut g, "侦骑");
    let d = recruit(&mut g, "民兵");
    g.p[0].org = 4;
    g.p[1].org = 5;
    act(&mut g, "combat", 0, 0);
    act(&mut g, "aim", a, 1);
    act(&mut g, "aim", scholar, 1);
    let mut alone = g.clone();
    act(&mut alone, "charge", 0, 0);
    assert_eq!(strength(&alone, a), (3, false));
    assert_eq!((alone.p[0].org, alone.p[0].hand.len()), (4, 0));

    act(&mut g, "aim", b, 1);
    act(&mut g, "aim", c, 2);
    act(&mut g, "aim", d, 2);
    act(&mut g, "charge", 0, 0);
    assert_eq!((g.p[0].org, g.p[0].hand.len()), (5, 1));
    assert_eq!(strength(&g, a), (5, false));
    g.recall_unit(0, b);
    assert_eq!(strength(&g, a), (5, false));
}

#[test]
fn provincial_college_finds_a_legend_and_funds_the_governors_second_cadet() {
    let mut g = scenario(NEW_GUI, vec!["广西省政府", "广西大学"]);
    g.p[0].pile = vec!["李宗仁", "黄绍竑", "桂林"];
    act(&mut g, "play", 0, 0);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].hand, ["黄绍竑"]);
    assert_eq!(g.p[0].pile, ["李宗仁", "桂林"]);
    let gold = g.p[0].wealth;
    act(&mut g, "play", 0, 0);
    assert_eq!((g.p[0].org, g.p[0].wealth), (2, gold - 3 + 1));
    assert!(g.p[0].has("学员"));
    let huang = g.p[0].units.iter().find(|u| u.card == "黄绍竑").unwrap().id;
    act(&mut g, "activate", huang, 2);
    assert_eq!(g.p[0].units.iter().filter(|u| u.card == "学员").count(), 3);
}

#[test]
fn each_college_funds_a_legend_but_neither_pays_for_ordinary_troops() {
    let mut g = scenario(NEW_GUI, vec!["广西大学", "广西大学", "第七军"]);
    g.p[0].pile = vec!["李宗仁", "白崇禧"];
    for _ in 0..2 {
        act(&mut g, "play", 0, 0);
    }
    assert_eq!(g.p[0].hand, ["第七军", "白崇禧", "李宗仁"]);
    let gold = g.p[0].wealth;
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, gold - 4);
    act(&mut g, "play", 0, 0);
    assert_eq!(g.p[0].wealth, gold - 4 - 3 + 2);
}

#[test]
fn longtan_reinforcement_needs_an_army_in_play_before_the_battle() {
    let mut g = scenario(NEW_GUI, vec!["龙潭之战", "龙潭之战"]);
    act(&mut g, "play", 0, 0);
    let first = &g.p[0].units[0];
    assert!(first.fresh && !g.p[0].breaks_through(first));
    act(&mut g, "reinforce", 0, 0);
    let second = &g.p[0].units[1];
    assert!(!second.fresh && g.p[0].breaks_through(second));
    assert_eq!(g.p[0].hand.len(), 1);
    assert!(g.p[0].has("警卫"));
}

#[test]
fn the_joint_attack_lesson_allows_both_targets_and_lis_order_includes_the_seventh_army() {
    let battle = BATTLES
        .iter()
        .position(|opening| opening.name == "合攻")
        .unwrap();
    let mut g = Duel::practice(PRESETS + battle).unwrap();
    assert_eq!(g.phase, Attack);
    assert!(g.p[0].pending.is_some());
    for c in ["李宗仁", "第七军"] {
        let id = g.p[0].units.iter().find(|u| u.card == c).unwrap().id;
        for target in [1, 2] {
            assert!(
                g.choices()
                    .iter()
                    .any(|m| m.0 == "aim" && m.1 == id && m.2 == target)
            );
        }
        act(&mut g, "aim", id, 1);
    }
    act(&mut g, "charge", 0, 0);
    let mut g = scenario(NEW_GUI, vec![]);
    let li = recruit(&mut g, "李宗仁");
    let army = recruit(&mut g, "第七军");
    act(&mut g, "activate", li, 3);
    assert_eq!(strength(&g, army), (4, true));
    assert!(g.p[0].has("革命军"));
}
