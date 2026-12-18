//! A faction mark restricts inclusion. Colours only describe resource needs.
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const FACTIONS: [&str; 11] = [
    "直系",
    "江浙商帮",
    "革命派",
    "皖系",
    "奉系",
    "滇系",
    "旧桂系",
    "立宪派",
    "学界",
    "救粤军",
    "新桂系",
];
pub(crate) const TOKENS: [&str; 8] = [
    "护国军",
    "民兵",
    "学员",
    "警卫",
    "民团",
    "新编旅",
    "学生",
    "工兵",
];

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Land,
    Legend,
    Other,
}
use Kind::*;

impl Kind {
    pub fn limit(self) -> u32 {
        match self {
            Land | Legend => 1,
            Other => 3,
        }
    }
}

// Name, printed cost (or land production), kind, optional faction mark.
pub(crate) const CARDS: &[(&str, &str, Kind, Option<&str>)] = &[
    // Each land represents one city. The 64 slots index the city art in web/game.ts.
    // sitesa
    ("北京", "白", Land, None),
    ("西安", "白", Land, None),
    ("保定", "白", Land, None),
    ("太原", "白", Land, None),
    ("长沙", "白", Land, None),
    ("佛山", "白", Land, None),
    ("柳州", "白", Land, None),
    ("曲阜", "白", Land, None),
    ("襄阳", "白", Land, None),
    ("杭州", "白", Land, None),
    ("本溪", "红", Land, None),
    ("福州", "红", Land, None),
    ("威海", "红", Land, None),
    ("秦皇岛", "红", Land, None),
    ("唐山", "红", Land, None),
    ("郑州", "红", Land, None),
    // sitesb
    ("九江", "红", Land, None),
    ("昆明", "红", Land, None),
    ("东莞", "红", Land, None),
    ("奉天", "红", Land, None),
    ("上海", "蓝", Land, None),
    ("重庆", "蓝", Land, None),
    ("烟台", "蓝", Land, None),
    ("镇江", "蓝", Land, None),
    ("宁波", "蓝", Land, None),
    ("宜昌", "蓝", Land, None),
    ("汕头", "蓝", Land, None),
    ("泉州", "蓝", Land, None),
    ("南通", "蓝", Land, None),
    ("成都", "蓝", Land, None),
    ("青岛", "蓝", Land, None),
    ("厦门", "蓝", Land, None),
    // sitesc
    ("扬州", "绿", Land, None),
    ("湖州", "绿", Land, None),
    ("苏州", "绿", Land, None),
    ("无锡", "绿", Land, None),
    ("信阳", "绿", Land, None),
    ("嘉兴", "绿", Land, None),
    ("绍兴", "绿", Land, None),
    ("梧州", "绿", Land, None),
    ("贵阳", "绿", Land, None),
    ("桂林", "绿", Land, None),
    ("大理", "绿", Land, None),
    ("玉溪", "绿", Land, None),
    ("开封", "黑", Land, None),
    ("哈尔滨", "黑", Land, None),
    ("芜湖", "黑", Land, None),
    ("安庆", "黑", Land, None),
    // sitesd
    ("合肥", "黑", Land, None),
    ("蚌埠", "黑", Land, None),
    ("抚顺", "黑", Land, None),
    ("鞍山", "黑", Land, None),
    ("广州", "白蓝红", Land, None),
    ("武汉", "白蓝红", Land, None),
    ("南京", "白蓝红", Land, None),
    ("济南", "白红", Land, None),
    ("大连", "红黑", Land, None),
    ("满洲里", "红黑", Land, None),
    ("蒙自", "红绿", Land, None),
    ("南宁", "白绿", Land, None),
    ("江门", "蓝绿", Land, None),
    ("兰州", "白蓝", Land, None),
    ("天津", "蓝黑", Land, None),
    ("南昌", "蓝红", Land, None),
    ("侦骑", "红", Other, None),
    ("北洋步兵", "1白", Other, None),
    ("野战炮队", "2红", Other, None),
    ("直系混成旅", "2白红", Other, Some("直系")),
    ("敢死队", "1红", Other, None),
    ("保定军校", "1白红", Other, None),
    ("全民动员", "2红", Other, None),
    ("穿插突击", "1红", Other, None),
    ("严明军纪", "1白", Other, None),
    ("地方民团", "绿", Other, None),
    ("上海商人", "1蓝", Other, None),
    ("报社记者", "2蓝", Other, None),
    ("护商队", "2绿", Other, None),
    ("筑路工程师", "2绿", Other, None),
    ("上海总商会", "1蓝绿", Other, None),
    ("北京大学", "1蓝红", Other, None),
    ("地方议会", "1白绿", Other, None),
    ("钱庄", "3", Other, None),
    ("撤军", "1蓝", Other, None),
    ("招商募股", "1蓝绿", Other, None),
    ("吴佩孚", "2白红", Legend, Some("直系")),
    ("曹锟", "2白", Legend, Some("直系")),
    ("徐树铮", "1蓝黑", Legend, Some("皖系")),
    ("张宗昌", "2红黑", Legend, Some("奉系")),
    ("蔡锷", "2红绿", Legend, Some("滇系")),
    ("莫荣新", "2白绿", Legend, Some("旧桂系")),
    ("康有为", "2白蓝", Legend, Some("立宪派")),
    ("胡适", "1蓝", Legend, Some("学界")),
    ("林徽因", "2蓝", Legend, Some("学界")),
    // Independent figures have no mechanical faction requirement.
    ("陈济棠", "2白红", Legend, None),
    ("袁世凯", "3黑", Legend, None),
    ("安福俱乐部", "1蓝黑", Other, Some("皖系")),
    ("东三省督军署", "1红黑", Other, Some("奉系")),
    ("护国军政府", "1红绿", Other, Some("滇系")),
    ("国会", "1白蓝", Other, Some("立宪派")),
    ("段祺瑞", "2蓝黑", Legend, Some("皖系")),
    ("张作霖", "2红黑", Legend, Some("奉系")),
    ("唐继尧", "2红绿", Legend, Some("滇系")),
    ("陆荣廷", "2白绿", Legend, Some("旧桂系")),
    ("梁启超", "1白蓝", Legend, Some("立宪派")),
    ("蔡元培", "1蓝红", Legend, Some("学界")),
    ("参战军", "2黑", Other, Some("皖系")),
    ("卫戍营", "1黑", Other, None),
    ("临时拨款", "黑", Other, None),
    ("教育章程", "1蓝", Other, None),
    ("奉军步兵", "2黑", Other, Some("奉系")),
    ("装甲车队", "6红", Other, Some("奉系")),
    ("兵工厂", "3", Other, None),
    ("滇军劲旅", "3绿", Other, Some("滇系")),
    ("山地炮队", "1红绿", Other, Some("滇系")),
    ("桂军巡防营", "1白绿", Other, Some("旧桂系")),
    ("乡团公约", "1绿", Other, None),
    ("议会卫队", "1白", Other, Some("立宪派")),
    ("公开讲演", "2蓝", Other, None),
    ("号外", "蓝", Other, None),
    ("街头募捐", "红", Other, None),
    ("张謇", "1蓝绿", Legend, None),
    ("孙文", "2白红蓝", Legend, Some("革命派")),
    ("黄兴", "2白红", Legend, Some("革命派")),
    ("宋教仁", "1白蓝", Legend, Some("革命派")),
    ("胡汉民", "2白蓝", Legend, Some("革命派")),
    ("蒋介石", "2白红黑", Legend, Some("革命派")),
    ("革命党支部", "1白红", Other, Some("革命派")),
    ("革命军", "1红", Other, Some("革命派")),
    ("临时约法", "1白", Other, None),
    ("侨界联络", "蓝", Other, None),
    // Heavy units, projects and events.
    ("北洋第三师", "3白红", Other, Some("直系")),
    ("第一次直奉战争", "3白红", Other, Some("直系")),
    ("大生纱厂", "3蓝绿", Other, Some("江浙商帮")),
    ("招商局船队", "7蓝绿", Other, Some("江浙商帮")),
    ("北伐誓师", "3白红", Other, Some("革命派")),
    ("讨逆军", "4蓝黑", Other, Some("皖系")),
    ("西原借款", "3蓝黑", Other, Some("皖系")),
    ("东北航空队", "5红黑", Other, Some("奉系")),
    ("护国第一军", "5红绿", Other, Some("滇系")),
    ("棉花坡之战", "3红绿", Other, Some("滇系")),
    ("桂军第一师", "5白绿", Other, Some("旧桂系")),
    ("百色缴械", "3白绿", Other, Some("旧桂系")),
    ("重开国会", "3白蓝", Other, Some("立宪派")),
    ("天坛宪草", "4白蓝", Other, Some("立宪派")),
    ("商务印书馆", "3蓝红", Other, Some("学界")),
    ("白话文运动", "6蓝红", Other, Some("学界")),
    ("政治暗杀", "2黑", Other, None),
    ("护国运动", "3白红", Other, None),
    ("辞源初版", "1蓝", Other, None),
    ("巴拿马太平洋万国博览会", "2蓝绿", Other, None),
    // Append new cards so the per-faction indices in saved duels stay valid.
    ("陈炯明", "2白绿", Legend, None),
    ("陈廉伯", "1蓝绿", Legend, None),
    ("徐世昌", "2蓝", Legend, None),
    ("黎元洪", "2白", Legend, None),
    ("冯国璋", "2白", Legend, Some("直系")),
    ("冯玉祥", "2白红", Legend, None),
    ("宋子文", "2蓝", Legend, None),
    ("汪精卫", "1蓝红", Legend, Some("革命派")),
    ("李宗仁", "3白红", Legend, None),
    ("张勋", "3白", Legend, None),
    ("溥仪", "1白", Legend, None),
    ("戴笠", "1蓝黑", Legend, None),
    ("阎锡山", "2白红", Legend, None),
    ("白崇禧", "1白蓝", Legend, None),
    ("孙传芳", "3白红", Legend, Some("直系")),
    ("韩复榘", "2白", Legend, None),
    ("龙云", "2红绿", Legend, Some("滇系")),
    // The two Chens retain their cross-faction slots in older decks.
    ("邓铿", "2白", Legend, Some("救粤军")),
    ("李济深", "2白红", Legend, Some("救粤军")),
    ("张发奎", "2红", Legend, Some("救粤军")),
    ("广州市政厅", "2白", Other, Some("救粤军")),
    ("粤军第一师", "4白绿", Other, Some("救粤军")),
    ("第四军", "1白红", Other, Some("救粤军")),
    ("海珠桥", "2绿", Other, Some("救粤军")),
    ("粤军回师", "3白红", Other, Some("救粤军")),
    ("汀泗桥之战", "2白红", Other, Some("救粤军")),
    ("黄绍竑", "2白", Legend, Some("新桂系")),
    ("广西省政府", "1白红", Other, Some("新桂系")),
    ("第七军", "2白红", Other, Some("新桂系")),
    ("广西大学", "2蓝", Other, Some("新桂系")),
    ("龙潭之战", "3白红", Other, Some("新桂系")),
];

pub fn check(list: &str) -> Result<String, String> {
    check_in(list, |key| key, "")
}

/// Card identities, limits and faction marks are always evaluated in the
/// original vocabulary. Translation is only applied to the resulting report.
pub(crate) fn check_in(
    list: &str,
    tr: impl Fn(&str) -> &str,
    separator: &str,
) -> Result<String, String> {
    let message = |template: &str, args: &[&str]| {
        args.iter()
            .enumerate()
            .fold(tr(template).to_owned(), |line, (i, arg)| {
                line.replace(&format!("{{{i}}}"), arg)
            })
    };
    let mut lines = list.lines().filter(|line| !line.trim().is_empty());
    let header: Vec<_> = lines
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    if !(1..=2).contains(&header.len()) || !header.iter().all(|s| FACTIONS.contains(s)) {
        return Err(tr("首行填写主派系和可选的一个盟派").into());
    }
    let faction = header[0];
    let ally = header.get(1).copied();
    if Some(faction) == ally {
        return Err(tr("盟派与主派系重复").into());
    }
    let mut counts = BTreeMap::new();
    let mut total = 0;
    let mut borrowed = 0;
    let mut legends = 0;
    let mut needs = BTreeSet::new();
    let mut lands = BTreeSet::new();
    for line in lines {
        let mut fields = line.split_whitespace();
        let n = fields
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| (1..=40).contains(n))
            .ok_or_else(|| message("张数无效：{0}", &[line]))?;
        let name = fields
            .next()
            .ok_or_else(|| message("缺少牌名：{0}", &[line]))?;
        if fields.next().is_some() {
            return Err(message("每行只写张数和牌名：{0}", &[line]));
        }
        let &(_, cost, kind, mark) = CARDS
            .iter()
            .find(|c| c.0 == name)
            .ok_or_else(|| message("未知卡牌：{0}", &[name]))?;
        total += n;
        if total > 40 {
            return Err(tr("牌组超过 40 张").into());
        }
        let copies = counts.entry(name).or_insert(0);
        *copies += n;
        if kind == Legend {
            legends += n;
        }
        let limit = kind.limit();
        if *copies > limit {
            return Err(message("{0} 最多 {1} 张", &[tr(name), &limit.to_string()]));
        }
        if let Some(owner) = mark.filter(|&owner| owner != faction) {
            if ally != Some(owner) {
                return Err(message("{0} 需要{1}印记或结盟", &[tr(name), tr(owner)]));
            }
            borrowed += n;
        }
        if kind == Land {
            lands.extend(cost.chars());
        } else {
            needs.extend(cost.chars().filter(|c| !c.is_ascii_digit()));
        }
    }
    if total != 40 {
        return Err(message("共 {0} 张，需要 40 张", &[&total.to_string()]));
    }
    if borrowed > 6 {
        return Err(tr("盟派牌超过 6 张").into());
    }
    if legends > 3 {
        return Err(tr("传奇人物超过 3 张").into());
    }
    let colors = needs
        .iter()
        .map(|c| tr(&c.to_string()).to_owned())
        .collect::<Vec<_>>();
    let mut report = message(
        "{0} · 40 张 · 传奇 {1} · 盟派牌 {2} · 费用颜色 {3}",
        &[
            tr(faction),
            &legends.to_string(),
            &borrowed.to_string(),
            &colors.join(separator),
        ],
    );
    for color in needs.difference(&lands) {
        report.push_str(&message(
            "（地无法产{0}，需其他来源）",
            &[tr(&color.to_string())],
        ));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::check;
    const REV: &str = include_str!("../decks/revolution.txt");

    #[test]
    fn new_colours_do_not_require_an_alliance() {
        let deck = REV.replace("宋教仁", "蒋介石");
        assert!(check(&deck).unwrap().contains("地无法产黑"));
        assert!(
            !check(&deck.replace("泉州", "抚顺").replace("上海", "哈尔滨"))
                .unwrap()
                .contains("地无法产黑")
        );
    }

    #[test]
    fn matching_colours_do_not_grant_a_faction_mark() {
        let deck = include_str!("../decks/zhili.txt").replace("3 侦骑", "2 侦骑\n1 黄兴");
        assert!(check(&deck).unwrap_err().contains("印记"));
        check(&deck.replacen("直系", "直系 革命派", 1)).unwrap();
    }

    #[test]
    fn alliance_limit_counts_copies_not_shared_cards() {
        let allies = REV
            .replacen("革命派", "奉系 革命派", 1)
            .replace("革命军", "野战炮队")
            .replace("北伐誓师", "护国运动");
        check(&allies).unwrap();
        assert!(
            check(&allies.replace("3 野战炮队", "2 野战炮队\n1 革命军"))
                .unwrap_err()
                .contains("盟派牌")
        );
    }

    #[test]
    fn deck_limits_apply_across_lines() {
        for invalid in [
            REV.replace("北京", "长沙"),
            REV.replace("南京", "广州"),
            REV.replace("1 北京", "2 北京").replace("1 长沙", ""),
            REV.replace("黄兴", "孙文"),
            REV.replace("1 撤军", "1 胡汉民"),
            REV.replace("1 撤军", "1 革命军"),
            REV.replace("1 撤军", ""),
            REV.replace("1 撤军", "1 不存在"),
        ] {
            assert!(check(&invalid).is_err(), "{invalid}");
        }
    }
}
