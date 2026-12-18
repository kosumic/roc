//! Additional historical figures. Faction access is governed by deck::CARDS.
//! The affiliations below identify the portraits, independently of game marks.
use super::*;

pub(crate) fn biography(c: Card) -> Option<(Card, Card)> {
    Some(match c {
        "孙文" => (
            "革命派",
            "政策登场时，组织影响力 +1。侨援 · 在场且本局打出过《侨界联络》时获得 2 枚财富，每局一次。阵亡时若能支付 2 点费用，自动付费回手。",
        ),
        "黄兴" => (
            "革命派",
            "军队。登场生成两支 1/1 迅捷民兵。遗志 · 阵亡时再生成一支 1/1 民兵。",
        ),
        "宋教仁" => (
            "革命派",
            "每回合己方首张政策结算后，抽 1 张牌，再弃 1 张牌。",
        ),
        "张作霖" => ("奉系", "军队。登场建造一座兵工厂，获得其登场的 1 枚财富。"),
        "吴佩孚" => (
            "直系",
            "军队。两支或更多军队同攻一个目标时，其中一支本次进攻获得警戒。",
        ),
        "唐继尧" => ("滇系", "军队。登场生成一支 1/1 迅捷民兵。"),
        "陆荣廷" => ("旧桂系", "军队。登场生成两支 1/1 民团。"),
        "梁启超" => ("立宪派", "每当己方政策登场，恢复 2 统治力。"),
        "段祺瑞" => ("皖系", "每回合己方首张政策登场时，获得 1 枚财富。"),
        "蔡元培" => ("学界", "每回合己方首张事件结算后，生成一名 1/1 学生。"),
        "陈济棠" => (
            "救粤军 · 通用",
            "军队。登场获得 1 枚财富。每次己方发动城市能力后，再获得 1 枚财富。",
        ),
        "张宗昌" => (
            "奉系",
            "军队。统治力须超过 2。登场失去 2 统治力，生成一支 3/3 新编旅。",
        ),
        "袁世凯" => (
            "北洋 · 通用",
            "军队。登场时双方组织各失去 2 点影响力，生成一支 2/2 警卫。",
        ),
        "曹锟" => (
            "直系",
            "军队。登场时若有组织，其影响力 +2，否则获得 2 枚财富。",
        ),
        "张謇" => (
            "实业家 · 通用",
            "登场生成一名 1/1 工兵。每当己方建造一座设施，抽 1 张牌。",
        ),
        "徐树铮" => (
            "皖系",
            "军队。登场时取回最近弃置的政策。没有政策可取时获得 1 枚财富。",
        ),
        "蔡锷" => (
            "滇系",
            "军队。登场生成一支 2/2 护国军，若对方影响力更高，它获得迅捷。遗志 · 阵亡时再生成一支 2/2 护国军。",
        ),
        "莫荣新" => (
            "旧桂系",
            "军队。登场生成一支 1/1 民团，每支己方民团恢复 1 统治力，最多恢复 4 点。",
        ),
        "康有为" => ("立宪派", "登场时从牌库顶向下寻找第一张政策，加入手牌。"),
        "胡适" => ("学界", "己方每回合的第一张事件结算后，额外抽 1 张牌。"),
        "林徽因" => (
            "学界",
            "登场时从牌库顶向下找到第一张多色地，加入手牌。己方多色地不再横置登场。",
        ),
        "胡汉民" => ("革命派", "每回合己方打出的首张政策少付 1 点通用费用。"),
        "蒋介石" => ("革命派", "军队"),
        "陈炯明" => (
            "救粤军 · 通用",
            "军队。联省自治 · 每回合可发动两座城市的能力。保境安民 · 若本回合发动了两座且未进攻，结束时抽 1 张牌。",
        ),
        "邓铿" => (
            "救粤军",
            "军队。登场时从牌库顶向下找到第一张《粤军第一师》或《第四军》，加入手牌。",
        ),
        "李济深" | "张发奎" => ("救粤军", "军队"),
        "陈廉伯" => ("广州商团 · 通用", ""),
        "徐世昌" => (
            "北洋 · 通用",
            "偃武修文 · 己方回合结束时，若本回合未进攻，恢复 2 点统治力并获得 1 枚财富。",
        ),
        "黎元洪" => (
            "湖北军政府 · 通用",
            "首义都督 · 登场时从牌库找出《武汉》加入手牌。",
        ),
        "冯国璋" => ("直系", "军队。调防 · 己方军队进攻组织时获得警戒。"),
        "冯玉祥" => ("国民军 · 通用", "军队"),
        "戴笠" => (
            "军统 · 通用",
            "情报网 · 登场查看对方手牌。对方每回合首张事件结算后，己方获得 1 枚财富。",
        ),
        "阎锡山" => ("晋系 · 通用", "军队"),
        "白崇禧" => (
            "新桂系 · 通用",
            "军队。迂回 · 登场时横置敌方力量最高的一个未横置单位。己方有李宗仁时改为两个。力量相同则先选较早登场者。",
        ),
        "孙传芳" => ("直系", "军队"),
        "韩复榘" => (
            "鲁军 · 通用",
            "军队。联庄 · 每次己方发动城市能力后，生成一支 1/1 民团。若发动的是济南，改为两支。",
        ),
        "龙云" => ("滇系", "军队"),
        "宋子文" => ("国民政府 · 通用", "登场获得 1 枚财富。"),
        "汪精卫" => ("革命派 · 1925 年", ""),
        "李宗仁" => ("新桂系 · 通用", "军队"),
        "黄绍竑" => ("新桂系", "军队"),
        "张勋" => ("定武军 · 通用", "军队。登场时从牌库找出《溥仪》加入手牌。"),
        "溥仪" => (
            "清室 · 通用",
            "清室优待 · 己方回合开始时，若已有警卫，获得 2 枚财富。否则生成一支 2/2 警卫。",
        ),
        _ => return None,
    })
}

impl Duel {
    pub(super) fn weaken(&mut self, i: usize, n: i32) {
        let old = self.p[i].org;
        if old == 0 {
            return;
        }
        let org = (old - n).max(0);
        self.p[i].org = org;
        let name = ORGS[self.p[i].faction];
        if org == 0 {
            self.note(i, format!("{name}解散"));
        } else {
            self.note(i, format!("{name}影响力降至 {org}"));
        }
    }
    pub(super) fn recover(&mut self, i: usize) {
        let c = self.p[i].discarded_policies.pop().unwrap();
        self.p[i].hand.push(c);
        self.note(i, format!("从弃牌堆取回《{c}》"));
    }

    // The top is the end of the vector. Searching does not reorder the other
    // cards, fire draw triggers, or count as drawing from an empty deck.
    pub(super) fn find_card(
        &mut self,
        i: usize,
        source: Card,
        kind: Card,
        matches: fn(Card) -> bool,
    ) -> bool {
        let Some(at) = self.p[i].pile.iter().rposition(|&c| matches(c)) else {
            self.note(i, format!("{source} · 牌库里没有{kind}"));
            return false;
        };
        let c = self.p[i].pile.remove(at);
        self.p[i].hand.push(c);
        if i == 0 || kind.starts_with('《') {
            self.note(i, format!("{source} · 《{c}》加入手牌"));
        } else {
            self.note(i, format!("{source} · 一张{kind}加入手牌"));
        }
        true
    }
    pub(super) fn arrival(&mut self, i: usize, c: Card) {
        let p = &mut self.p[i];
        match c {
            "白崇禧" => {
                let count = if p.has("李宗仁") { 2 } else { 1 };
                let enemy = &self.p[1 - i];
                let mut targets: Vec<_> = enemy
                    .units
                    .iter()
                    .filter(|v| !v.tapped)
                    .map(|v| (enemy.power(v), v.id, v.card))
                    .collect();
                targets.sort_by_key(|&(power, ..)| std::cmp::Reverse(power));
                if targets.is_empty() {
                    self.note(i, "白崇禧 · 无可横置的敌方单位");
                }
                for (_, id, name) in targets.into_iter().take(count) {
                    self.p[1 - i].get(id).unwrap().tapped = true;
                    self.note(i, format!("白崇禧 · 迂回，横置{name} #{id}"));
                }
            }
            "邓铿" => {
                self.find_card(i, c, "粤军第一师或第四军", |v| {
                    matches!(v, "粤军第一师" | "第四军")
                });
            }
            "张勋" => {
                self.find_card(i, c, "《溥仪》", |v| v == "溥仪");
            }
            "黎元洪" => {
                self.find_card(i, c, "《武汉》", |v| v == "武汉");
            }
            "宋子文" => {
                p.wealth += 1;
                self.note(i, "宋子文 · 获得 1 枚财富");
            }
            "陈济棠" => {
                p.wealth += 1;
                self.note(i, "陈济棠 · 省营实业获得 1 枚财富");
            }
            "张宗昌" => {
                self.lose_authority(i, 2);
                self.spawn(i, "新编旅", false);
                self.note(i, "张宗昌 · 督鲁，失去 2 统治力，新编旅登场");
            }
            "袁世凯" => {
                self.weaken(0, 2);
                self.weaken(1, 2);
                self.spawn(i, "警卫", false);
                self.note(i, "袁世凯 · 洪宪，警卫登场");
            }
            "曹锟" if p.org > 0 => self.grow(i, 2),
            "曹锟" => {
                p.wealth += 2;
                self.note(i, "曹锟 · 筹措 2 枚财富");
            }
            "康有为" => {
                self.find_card(i, c, "政策", policy);
            }
            "林徽因" => {
                self.find_card(i, c, "多色地", multicolor);
            }
            "张謇" => {
                self.spawn(i, "工兵", false);
                self.note(i, "张謇 · 工兵登场");
            }
            "徐树铮" if p.discarded_policies.is_empty() => {
                p.wealth += 1;
                self.note(i, "徐树铮 · 获得 1 枚财富");
            }
            "徐树铮" => self.recover(i),
            "蔡锷" => {
                let quick = self.p[1 - i].org > self.p[i].org;
                self.spawn(i, "护国军", false);
                if quick {
                    self.p[i].units.last_mut().unwrap().grant_haste();
                }
                self.note(
                    i,
                    if quick {
                        "蔡锷 · 迅捷护国军登场"
                    } else {
                        "蔡锷 · 护国军登场"
                    },
                );
            }
            "莫荣新" => {
                self.spawn(i, "民团", false);
                let n = self.p[i]
                    .units
                    .iter()
                    .filter(|u| u.card == "民团")
                    .count()
                    .min(4) as i32;
                self.recover_authority(i, n);
                self.note(i, format!("莫荣新 · 民团登场，恢复 {n} 统治力"));
            }
            _ => {} // Persistent and activated abilities have no entry trigger.
        }
    }

    pub(super) fn command_choices(&self, add: &mut impl FnMut(Card, usize, usize, String, i32)) {
        let p = &self.p[self.actor];
        if p.commanded || !p.has("蒋介石") {
            return;
        }
        for lost in p
            .units
            .iter()
            .filter(|u| u.card != "蒋介石" && army(u.card))
        {
            for unit in p.units.iter().filter(|u| u.id != lost.id && army(u.card)) {
                let useful = if self.phase == Main {
                    !unit.fresh
                        && !p.breaks_through(unit)
                        && self.p[1 - self.actor].units.iter().any(|e| !e.tapped)
                } else {
                    unit.tapped
                };
                let score = if useful
                    && (lost.temporary || (lost.generated && p.power(lost) < p.power(unit)))
                {
                    18 + p.power(unit)
                } else {
                    -1
                };
                add(
                    "command",
                    lost.id,
                    unit.id,
                    format!(
                        "牺牲{} #{} → {} #{}",
                        lost.card, lost.id, unit.card, unit.id
                    ),
                    score,
                );
            }
        }
    }
    pub(super) fn command(&mut self, loss: usize, target: usize) {
        let i = self.actor;
        let p = &mut self.p[i];
        let lost = p.unit(loss).unwrap().card;
        p.units.retain(|u| u.id != loss);
        p.commanded = true;
        let u = p.get(target).unwrap();
        u.tapped = false;
        u.breakthrough = true;
        let name = u.card;
        self.note(i, format!("蒋介石 · 牺牲{lost}，重置{name}并赋予铁蹄"));
    }
}
