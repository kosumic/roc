//! Printed flavour is independent of game state. Only verbatim excerpts
//! carry quotation marks. Both excerpts and historical notes have sources.
type Line = &'static str;

enum Note {
    Literature(Line, Line, Line),
    History(Line, Line, Line),
    Quote(Line, Line, Line),
}
use Note::*;

pub(crate) fn fields_for(name: &str) -> Option<[Line; 4]> {
    NOTES
        .iter()
        .find(|(card, _)| *card == name)
        .map(|(_, note)| note.fields())
}

pub fn read(name: &str) -> Option<String> {
    let [kind, text, credit, url] = fields_for(name)?;
    let text = if kind != "史事" {
        format!("“{text}”")
    } else {
        text.to_owned()
    };
    let label = if crate::deck::TOKENS.contains(&name) {
        "衍生单位 · "
    } else if crate::deck::FACTIONS.contains(&name) {
        "派系 · "
    } else {
        ""
    };
    Some(format!(
        "《{name}》 · {label}{kind}\n{text}\n{credit}\n{url}"
    ))
}

impl Note {
    fn fields(&self) -> [Line; 4] {
        match self {
            Literature(text, credit, url) => ["文学", text, credit, url],
            History(text, credit, url) => ["史事", text, credit, url],
            Quote(text, credit, url) => ["原文", text, credit, url],
        }
    }
}

// All entries are static, printable text. The web game and the standalone
// puzzles share this table without fetching resources during a match.
pub(crate) fn catalog(include: impl Fn(&str) -> bool) -> String {
    let mut lines = Vec::new();
    for (name, note) in NOTES {
        if include(name) {
            let [kind, text, credit, url] = note.fields();
            lines.push(format!(
                r#"{name:?}:{{"kind":{kind:?},"text":{text:?},"credit":{credit:?},"url":{url:?}}}"#
            ));
        }
    }
    format!("{{{}}}", lines.join(","))
}

const NOTES: &[(Line, Note)] = &[
    // 人物
    (
        "孙文",
        Quote(
            "天下为公",
            "孙文手书，语出《礼记·礼运》",
            "https://www.chnmuseum.cn/zp/zpml/gmww/202112/t20211209_252943.shtml",
        ),
    ),
    (
        "黄兴",
        Quote(
            "本日驰赴阵地，誓身先士卒，努力杀贼！书此以当绝笔！",
            "黄兴 · 黄花岗起义前致海外同志书",
            "https://www.hunan.gov.cn/hnszf/jxxx/hslv/c101474/202108/t20210827_20403695.html",
        ),
    ),
    (
        "宋教仁",
        Quote(
            "欲政府完善，须有政党内阁。",
            "宋教仁《国民党湘支部欢迎会演说词》",
            "https://www.chinawriter.com.cn/n1/2022/0609/c442005-32441776.html",
        ),
    ),
    (
        "吴佩孚",
        History(
            "1922 年，吴佩孚大破奉军。两年后，他成了首位登上美国《时代》封面的中国人。",
            "中国作家网 · 吴佩孚登上《时代》封面",
            "https://www.chinawriter.com.cn/2014/2014-05-13/203541.html",
        ),
    ),
    (
        "段祺瑞",
        History(
            "1917 年，张勋拥立溥仪复辟。第十二天，段祺瑞的讨逆军攻入北京，溥仪再次退位。",
            "戴鞍钢《孙中山与护法运动》",
            "https://mg.wuxi.gov.cn/doc/2017/04/13/1303958.shtml",
        ),
    ),
    (
        "张作霖",
        History(
            "1928 年，张作霖乘专列返回奉天。日军在皇姑屯炸毁了他的车厢，他当日伤重身亡。",
            "深圳市盐田区档案馆 · 皇姑屯事件",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11736743.html",
        ),
    ),
    (
        "唐继尧",
        History(
            "1915 年，唐继尧与蔡锷等举兵反对袁世凯称帝。蔡锷率军入川，唐继尧坐镇云南。",
            "孙中山故居纪念馆 · 护国运动",
            "https://www.sunyat-sen.org/portal/article/index.html?cid=24&id=25297",
        ),
    ),
    (
        "陆荣廷",
        History(
            "1916 年，桂军在百色迫使讨滇军缴械。三天后，广西宣布独立讨袁，众将推陆荣廷为都督。",
            "吴贯因《从军日记》",
            "https://zh.wikisource.org/zh-hans/%E5%BE%9E%E8%BB%8D%E6%97%A5%E8%A8%98_%28%E5%90%B3%E8%B2%AB%E5%9B%A0%29",
        ),
    ),
    (
        "梁启超",
        Quote(
            "少年智则国智，少年富则国富，少年强则国强。",
            "梁启超《少年中国说》",
            "https://zh.wikisource.org/wiki/%E5%B0%91%E5%B9%B4%E4%B8%AD%E5%9C%8B%E8%AA%AA",
        ),
    ),
    (
        "蔡元培",
        Quote(
            "循思想自由原则，取兼容并包主义。",
            "蔡元培《答林琴南函》",
            "https://news.pku.edu.cn/info/3021/860241.htm",
        ),
    ),
    (
        "张謇",
        Quote(
            "父实业，母教育。",
            "《张謇格言精选》",
            "https://cxzx.ntnc.edu.cn/2020/1115/c544a20484/page.htm",
        ),
    ),
    (
        "胡汉民",
        History(
            "1905 年，孙文口述大意，胡汉民执笔写下《民报》发刊词，阐明民族、民权、民生三大主张。",
            "孙中山故居纪念馆 · 《民报》发刊词",
            "https://www.sunyat-sen.org/index.php/portal/article/index.html?cid=11&id=67529",
        ),
    ),
    (
        "蒋介石",
        History(
            "1924 年，蒋介石出任黄埔军校校长。两年后，他以国民革命军总司令的身份率军北伐。",
            "总统府 · 蒋中正生平",
            "https://www.president.gov.tw/Page/83",
        ),
    ),
    (
        "陈济棠",
        History(
            "1933 年，广东省营纺织厂创办。这是人称“南天王”的陈济棠治粤期间兴办的十一家工厂之一。",
            "广州市住建局 · 第一棉纺厂旧址",
            "https://zfcj.gz.gov.cn/zjdt/ztzl/ygdzt/gzslsjzygd/gyjz/content/post_2582704.html",
        ),
    ),
    (
        "张宗昌",
        History(
            "1925 年，张宗昌领奉军进济南，督办山东军务。年底，他与李景林合组直鲁联军。",
            "《山东省志·军事志》大事记",
            "https://shandong-chorography.org/database/a/section/17/article/4/",
        ),
    ),
    (
        "曹锟",
        History(
            "1923 年，曹锟以每票五千元收买国会议员，贿选当上大总统。",
            "苏州市地方志办公室 · 曹锟贿选",
            "https://dfzb.suzhou.gov.cn/dfzb/szdq/201512/465642c6afa04784842138f93ce2ab67.shtml",
        ),
    ),
    (
        "徐树铮",
        History(
            "1918 年 3 月，徐树铮、王揖唐等奉段祺瑞之命，在北京安福胡同结成政治团体，争夺新国会席位。",
            "中国银行行史 · 则例之争",
            "https://www.boc.cn/aboutboc/ab7/200809/t20080926_6927.html",
        ),
    ),
    (
        "蔡锷",
        History(
            "袁世凯称帝，蔡锷在云南起兵护国。他抱病接过第一军的指挥权，率军入川。",
            "湖南省自然资源厅 · 蔡锷",
            "https://zrzyt.hunan.gov.cn/zrzyt/renwu/202103/t20210329_15075726.html",
        ),
    ),
    (
        "莫荣新",
        History(
            "1920 年，讨莫联军的飞机在广州四周撒下传单。广东督军莫荣新败退，桂军撤回广西。",
            "开平市图书馆 · 粤军回师广东",
            "https://www.kaiping.gov.cn/kpswhgdlytyj/kptsg/mrhc/jd1841z1948n/content/post_2331925.html",
        ),
    ),
    (
        "康有为",
        History(
            "康有为曾反对袁世凯称帝。1917 年，他参与策划张勋复辟，拥立溥仪。",
            "广州市越秀区 · 康有为",
            "https://www.beijinglu.yuexiu.gov.cn/bjl/pc_bjl/lydl_bjl/ls_bjl/gfrw_bjl/20181120/detail-210003.shtml",
        ),
    ),
    (
        "胡适",
        Quote(
            "一曰须言之有物。二曰不摹仿古人。",
            "胡适《文学改良刍议》",
            "https://zh.wikisource.org/zh-hans/文学改良刍议",
        ),
    ),
    (
        "林徽因",
        History(
            "1929 年，东北大学采用林徽因设计的校徽。正中写着「知行合一」，下方的「白山黑水」取意于长白山和黑龙江。",
            "东北大学 · 校徽校歌校训中的爱国传承",
            "https://neunews.neu.edu.cn/dwxcb/info/1008/3472.htm",
        ),
    ),
    (
        "袁世凯",
        History(
            "1915 年 12 月，袁世凯接受帝号，定来年为洪宪元年。次年 3 月 22 日，他宣布取消帝制。",
            "湖北档案信息网 · 洪宪年间的护照",
            "https://www.hbda.gov.cn/info/2442.jspx",
        ),
    ),
    (
        "陈炯明",
        Quote(
            "广东者，广东人民共有之，广东人民共治之，广东人民共享之。",
            "陈炯明《告粤父老兄弟书》 · 1920 年 11 月 4 日",
            "https://zh.wikisource.org/wiki/告粤父老兄弟书",
        ),
    ),
    (
        "陈廉伯",
        History(
            "1919 年，陈廉伯当选广州商团团长。商团在沙面设立总部，至 1924 年 5 月，他又成立广东省商团军联防总部，自任总长。",
            "中国国际广播电台 · 陈廉伯与广州商团",
            "https://taiwan.cri.cn/2016-08-10/f95bc7f1-ff6c-6b3f-5a8f-bf55265fcfbd.html",
        ),
    ),
    (
        "黎元洪",
        History(
            "1911 年 10 月 10 日，武昌起义爆发。次日，起义军在武昌红楼成立鄂军都督府，推举黎元洪为都督。",
            "湖北档案信息网 · 辛亥首义文化",
            "https://www.hbda.gov.cn/info/546",
        ),
    ),
    (
        "冯国璋",
        History(
            "1916 年，冯国璋当选副总统，仍兼江苏督军。南京的督军署也就成了副总统府。次年，他北上代理大总统。",
            "淮安政协文史网 · 南京总统府",
            "https://zx.huaian.gov.cn/col/14169_262675/art/m/17329824/173502094538277XsxgTo.html",
        ),
    ),
    (
        "徐世昌",
        History(
            "1918 年，徐世昌当选大总统。四年后，他在直系军人的压力下通电辞职，寓居天津，晚年编撰《清儒学案》。",
            "河南省新乡市 · 卫辉历史名人徐世昌",
            "https://xx.rootinhenan.gov.cn/sitesources/xx/page_pc/gqwh/articlec7330d77a6a343938d145249ba899517.html",
        ),
    ),
    (
        "冯玉祥",
        History(
            "1924 年 10 月，第二次直奉战争正酣，冯玉祥从前线回师北京，发动政变。随后，他将所部改称国民军。",
            "中国第二历史档案馆 · 北京政变",
            "https://www.shac.net.cn/sy_59/tbgb/szs/201612/t20161227_3707.html",
        ),
    ),
    (
        "宋子文",
        History(
            "1924 年，孙文在广州设立中央银行，任命宋子文为行长。政府征收田赋、厘捐等税款时，以该行发行的货币为准。",
            "档案管理局 · 广州中央银行的设立",
            "https://www.archives.gov.tw/wSite/public/Attachment/001/f1740652677283.pdf#page=54",
        ),
    ),
    (
        "汪精卫",
        History(
            "1925 年，汪精卫出任广州国民政府主席。1940 年 3 月，他在日本扶植下于南京成立汪伪政权。",
            "中国第二历史档案馆 · 汪伪国民政府",
            "https://www.shac.net.cn/mgdacs/mgsqjgsz/201505/t20150514_2926.html",
        ),
    ),
    (
        "李宗仁",
        History(
            "李宗仁与黄绍竑、白崇禧统一广西，新桂系由此兴起。两广统一后，新桂系军队改编为国民革命军第七军，参加北伐。",
            "广西壮族自治区档案馆 · 广西历史沿革",
            "https://www.gxdag.org.cn/show/141/3825",
        ),
    ),
    (
        "张勋",
        History(
            "清朝覆亡后，张勋仍令部下保留辫子。1917 年，他以调解府院纠纷为名率军入京，7 月 1 日拥立溥仪复辟。",
            "故宫博物院 · 张勋",
            "https://www.dpm.org.cn/lemmas/241800.html",
        ),
    ),
    (
        "溥仪",
        History(
            "1912 年 2 月 12 日，清帝退位。溥仪仍居紫禁城，直到 1924 年 11 月 5 日，才在北京政变后被逐出宫。",
            "故宫博物院 · 宣统皇帝",
            "https://www.dpm.org.cn/court/lineage/226255.html",
        ),
    ),
    (
        "戴笠",
        History(
            "1938 年，军事委员会调查统计局成立，简称军统局。戴笠任副局长，当时南京已沦陷。",
            "南京市地方志办公室 · 戴笠楼",
            "https://dfz.nanjing.gov.cn/ztzl/njdqs/njszbnk/201411/P020181020771245602779.pdf#page=101",
        ),
    ),
    (
        "阎锡山",
        History(
            "1927 年，阎锡山扩建太原兵工厂。厂中既造步枪和子弹，也造火炮，工人最多时达一万五千人。",
            "湖南省交通运输厅 · 太原兵工厂",
            "https://jtt.hunan.gov.cn/jtt/jjzdgz/wqzl/xxds/dsgs/202112/t20211201_21182244.html",
        ),
    ),
    (
        "白崇禧",
        History(
            "北伐军商议下一阶段作战计划时，白崇禧以副总参谋长身份与会，同席的还有第七军军长李宗仁。",
            "湖南省文史研究馆 · 民初新湘军之兴衰",
            "https://css.hunan.gov.cn/css/tslm/hxws/wssy/201704/hxwhyj_22/201903/t20190313_5294417.html",
        ),
    ),
    (
        "孙传芳",
        History(
            "1925 年，孙传芳联合浙、闽、苏、皖、赣五省军队，自任总司令。其部沿沪宁铁路进攻奉军，占领南京后渡江北上。",
            "中国人民大学《教学与研究》· 五省联军",
            "https://jxyyj.ruc.edu.cn/EN/article/downloadArticleFile.do?attachType=PDF&id=10122#page=4",
        ),
    ),
    (
        "韩复榘",
        History(
            "1930 年 9 月，韩复榘出任山东省政府主席。此后他在正规军之外组建民团军，兼任总指挥，总指挥部设在济南。",
            "山东省志 · 军事志 · 民团军",
            "https://shandong-chorography.org/database/a/section/17/article/86/",
        ),
    ),
    (
        "龙云",
        History(
            "抗战爆发后，龙云提议从昆明向西修路通往缅甸。海外物资在仰光卸船后，便可经这条通道运入中国。",
            "中国新闻网 · 云南档案记忆",
            "https://www.chinanews.com.cn/m/sh/2015/07-16/7410056.shtml",
        ),
    ),
    (
        "邓铿",
        History(
            "粤军总部参谋长邓铿兼任第一师师长，亲自选拔干部，整顿军纪。",
            "文史广东 · 粤军名将邓仲元",
            "https://www.gdwsw.gov.cn/rwcq/content/post_22396.html",
        ),
    ),
    (
        "李济深",
        History(
            "1925 年，粤军第一师扩编为国民革命军第四军，李济深出任军长。",
            "民革无锡市委会 · 李济深传",
            "https://mg.wuxi.gov.cn/doc/2013/05/08/931833.shtml",
        ),
    ),
    (
        "张发奎",
        History(
            "张发奎从粤军第一师营长、团长一路升至第四军军长。北伐时，第四军赢得「铁军」之誉。",
            "孙中山大元帅府纪念馆 · 张发奎",
            "https://www.dyshf.com/index.php?c=msg&id=3445",
        ),
    ),
    (
        "黄绍竑",
        History(
            "1927 年冬，广西省主席黄绍竑邀马君武回桂筹办大学，亲任筹备委员会委员长。",
            "广西大学档案馆 · 校史展览",
            "https://dag.gxu.edu.cn/wszl1/gxdxxsg/gxdxxszl_fylc.htm",
        ),
    ),
    // 组织
    (
        "保定军校",
        History(
            "1912 年至 1923 年，保定军校共办九期。六千余名毕业生中，不少人后来到黄埔军校任教。",
            "北京大学医学部 · 保定陆军军官学校遗址",
            "https://bynews.bjmu.edu.cn/yyzs/2007yy/110703.htm",
        ),
    ),
    (
        "上海总商会",
        History(
            "1912 年 2 月，上海商务总会与上海商务公所合为一会，取名上海总商会。",
            "上海市档案馆 · 上海总商会全宗",
            "https://www.shda.gov.cn/daly/gczn/202509/t20250919_74644.html",
        ),
    ),
    (
        "革命党支部",
        History(
            "1906 年，孙文在新加坡成立同盟会分会。副会长张永福把自己的晚晴园借给孙文居住、议事。",
            "孙中山故居纪念馆 · 张永福",
            "https://sunyat-sen.org/portal/article/index.html?cid=23&id=25139",
        ),
    ),
    (
        "安福俱乐部",
        History(
            "1918 年 8 月，北京新国会开幕。安福系在参、众两院都占了多数席位。",
            "中国银行行史 · 则例之争",
            "https://www.boc.cn/aboutboc/ab7/200809/t20080926_6927.html",
        ),
    ),
    (
        "东三省督军署",
        History(
            "1922 年，张作霖迁入奉天帅府的大青楼办公。原先住家眷的四合院，改作东三省巡阅使署。",
            "辽宁省文旅厅 · 张氏帅府",
            "https://whly.ln.gov.cn/whly/mtjj/17375AF76BD84F20B951E4577FF30547/index.shtml",
        ),
    ),
    (
        "护国军政府",
        History(
            "1916 年，滇、黔、粤、桂四省护国军在肇庆成立军务院，拒绝承认袁世凯为大总统。",
            "深圳市盐田区档案馆 · 护国军军务院",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11736936.html",
        ),
    ),
    (
        "地方议会",
        History(
            "1922 年的《湖南省宪法》列出省议会的职权。省里要花多少钱、钱花到了哪里，都须交省议会议决。",
            "《湖南省宪法》第三十九条",
            "https://zh.wikisource.org/zh-hans/%E6%B9%96%E5%8D%97%E7%9C%81%E6%86%B2%E6%B3%95",
        ),
    ),
    (
        "国会",
        History(
            "1913 年 10 月，国会选出袁世凯为正式大总统。三个月后，袁世凯下令解散国会。",
            "张澜研究中心 · 第一届国会",
            "https://zhanglan.nstc.edu.cn/Main/Index/detail/id/389.html",
        ),
    ),
    (
        "北京大学",
        History(
            "蔡元培谈北大的兼容并包，举过黄侃和胡适的例子。两人的文学主张大不相同，却都在北大教书。",
            "北京大学新闻网 · 蔡元培与北京大学",
            "https://news.pku.edu.cn/info/3021/860241.htm",
        ),
    ),
    (
        "广州市政厅",
        History(
            "1921 年，广州设市。首任市长孙科上任，市政厅下设财政、公安、工务等六局。",
            "广州市地方金融管理局 · 省城行街",
            "https://jrjgj.gz.gov.cn/tzgg/content/post_7979158.html",
        ),
    ),
    (
        "广西省政府",
        History(
            "1926 年，两广商议统一。黄绍竑同意撤销广西民政公署，改设省政府，民政长改称省主席。",
            "《黄埔》 · 两广统一委员会",
            "https://www.huangpu.org.cn/hpzz/hpzz201901/201901/t20190125_12135700.html",
        ),
    ),
    // 战役、建设与新政
    (
        "北洋第三师",
        History(
            "一九一九年，吴佩孚率第三师驻衡阳，屡次通电主张南北停战。",
            "湖南省文史研究馆《1919年吴佩孚在湖南主和撤防》",
            "https://css.hunan.gov.cn/css/tslm/hxws/wssy/201902/wssw_23mgce/202302/t20230222_29253535.html",
        ),
    ),
    (
        "第一次直奉战争",
        History(
            "四月二十九日夜，北京传来急电。长辛店晚八时响起炮声，奉军从丰台调来三千五百名援兵。",
            "《申报》一九二二年五月一日 · 北京电",
            "https://zh.wikisource.org/zh-hans/%E7%94%B3%E5%A0%B1/1922/05/01",
        ),
    ),
    (
        "大生纱厂",
        History(
            "张謇为纱厂取名“大生”，取的是《周易》中“天地之大德曰生”一句。",
            "《丹心映江海 清正利民生》",
            "https://www.ccdi.gov.cn/lswhn/shijian/202608/t20260821_507917.html",
        ),
    ),
    (
        "招商局船队",
        History(
            "一八七七年三月一日，招商局收购美商旗昌轮船公司，所属轮船换旗过户。",
            "招商局集团《招商局历史》",
            "https://www.cmhk.com/main/gyzsj/qyls/index.html",
        ),
    ),
    (
        "北伐誓师",
        History(
            "一九二六年七月九日，五万余人聚集在广州东较场，参加北伐誓师大会。",
            "广州市规划和自然资源局 · 东较场",
            "https://ghzyj.gz.gov.cn/sjb/xw/gzdt/content/post_9948113.html",
        ),
    ),
    (
        "讨逆军",
        History(
            "一九一七年七月二日，段祺瑞在天津自任讨逆军总司令。十天后，讨逆军开进北京，张勋避入荷兰使馆。",
            "戴鞍钢《孙中山与护法运动》",
            "https://mg.wuxi.gov.cn/doc/2017/04/13/1303958.shtml",
        ),
    ),
    (
        "西原借款",
        History(
            "西原龟三在北京会见段祺瑞。参与放款的有日本兴业银行、台湾银行和朝鲜银行。",
            "日本外务省《西原借款から新４国借款団へ》",
            "https://www.mofa.go.jp/mofaj/files/100512962.pdf#page=226",
        ),
    ),
    (
        "东北航空队",
        History(
            "一九二一年，张作霖设东三省航空处，下设庶务、经理、医务、机务四科。",
            "《军事史评论》第三十二期 · 第五十六页",
            "https://www.mnd.gov.tw/en/File/52660#page=56",
        ),
    ),
    (
        "护国第一军",
        History(
            "一九一五年十二月二十五日，云南宣布独立。蔡锷任护国军第一军总司令，率部北上，进军川南。",
            "湖南省档案局《蔡锷》",
            "https://sdaj.hunan.gov.cn/sdaj/wszt/xxsl/xxrw/200609/t20060928_1977866.html",
        ),
    ),
    (
        "棉花坡之战",
        History(
            "一九一六年二月十四日至三月六日，护国军在纳溪棉花坡一线与北洋军相持二十余日。",
            "九三学社四川省委 · 护国战争棉花坡战役指挥部旧址",
            "https://www.93sc.gov.cn/view/43970.html",
        ),
    ),
    (
        "桂军第一师",
        History(
            "广西宣布独立前夕，第一师第一旅有步兵两团、骑兵和炮兵各一团驻在南宁。",
            "《申报》一九一六年三月二十二日 · 桂军驻地",
            "https://zh.wikisource.org/zh-hans/%E7%94%B3%E5%A0%B1/1916/03/22",
        ),
    ),
    (
        "百色缴械",
        History(
            "三月十二日，龙觐光所部在百色被勒令缴械。广西原拟二十二日宣布独立，事发后提早到十五日。",
            "吴贯因《从军日记》 · 一九一六年三月",
            "https://zh.wikisource.org/zh-hans/%E5%BE%9E%E8%BB%8D%E6%97%A5%E8%A8%98_%28%E5%90%B3%E8%B2%AB%E5%9B%A0%29",
        ),
    ),
    (
        "重开国会",
        History(
            "参众两院通知议员，八月一日上午十时到众议院集合，举行第二次国会开会式。",
            "《申报》一九一六年八月二日 · 两院通告",
            "https://zh.wikisource.org/zh-hans/%E7%94%B3%E5%A0%B1/1916/08/02",
        ),
    ),
    (
        "天坛宪草",
        History(
            "一九一三年十月三十一日，国会宪法起草委员会拟定《中华民国宪法草案》，又称《天坛宪草》。",
            "国会宪法起草委员会《天坛宪草》",
            "https://zh.wikisource.org/zh-hans/%E5%A4%A9%E5%A3%87%E8%8D%89%E6%A1%88",
        ),
    ),
    (
        "商务印书馆",
        History(
            "一九一五年，商务印书馆出版《辞源》。后来又搜求古本，辑印《百衲本二十四史》。",
            "商务印书馆 · 历史沿革",
            "https://www.cp.com.cn/ourselves/history.html",
        ),
    ),
    (
        "白话文运动",
        History(
            "一九一七年元旦，胡适在《新青年》发表《文学改良刍议》。他列出八条主张，其中一条是“不避俗字俗语”。",
            "北京大学新闻网 · 胡适发表《文学改良刍议》",
            "https://news.pku.edu.cn/info/7921/3140181.htm",
        ),
    ),
    (
        "粤军第一师",
        History(
            "粤军回粤后，从各部挑选精兵编成第一师，严加训练，作为全军的模范。",
            "文史广东 · 粤军名将邓仲元",
            "https://www.gdwsw.gov.cn/rwcq/content/post_22396.html",
        ),
    ),
    (
        "第四军",
        History(
            "北伐军进军湖北，第四军接连参加汀泗桥、贺胜桥和武昌等战役。",
            "民革无锡市委会 · 李济深传",
            "https://mg.wuxi.gov.cn/doc/2013/05/08/931833.shtml",
        ),
    ),
    (
        "海珠桥",
        History(
            "1933 年，广州第一座跨江大桥通车。桥身中段可以开启，让大船通过。",
            "广州市住房和城乡建设局 · 海珠桥",
            "https://zfcj.gz.gov.cn/zjdt/ztzl/ygdzt/gzslsjzygd/szjt/content/post_2573826.html",
        ),
    ),
    (
        "粤军回师",
        History(
            "1920 年 10 月，陈炯明率援闽粤军回师广州，逐走盘踞广东的桂军。",
            "广州市地方志办公室 · 陈炯明反孙事件",
            "https://www.gzsqw.org.cn/c/sdfzpc/gmfy/4020.jhtml",
        ),
    ),
    (
        "汀泗桥之战",
        History(
            "1926 年，北伐军进攻汀泗桥。十二师师长张发奎的传令兵向空中打出信号弹。",
            "人民网 · 汀泗桥战役始末及真相",
            "https://dangshi.people.com.cn/n/2014/0930/c85037-25766379.html",
        ),
    ),
    (
        "第七军",
        History(
            "两广统一后，广西军队改编为国民革命军第七军，随即出师北伐。",
            "广西档案信息网 · 广西历史沿革（三）",
            "https://www.gxdag.org.cn/show/141/3825",
        ),
    ),
    (
        "广西大学",
        History(
            "1928 年，广西大学在梧州成立，校址选在西江畔的蝴蝶山。马君武出任校长。",
            "广西大学档案馆 · 校史展览",
            "https://dag.gxu.edu.cn/wszl1/gxdxxsg/gxdxxszl_fylc.htm",
        ),
    ),
    (
        "龙潭之战",
        History(
            "1927 年 8 月，孙传芳渡江进逼南京。李宗仁、白崇禧、何应钦在龙潭合力反击。",
            "国立公共资讯图书馆 · 龙潭战役",
            "https://edata.nlpi.edu.tw/CNH/event/event.aspx?ID=0000387",
        ),
    ),
    // 单位
    (
        "侦骑",
        Literature(
            "萧关逢候骑，都护在燕然。",
            "王维《使至塞上》",
            "https://zh.wikisource.org/zh-hans/%E4%BD%BF%E8%87%B3%E5%A1%9E%E4%B8%8A",
        ),
    ),
    (
        "北洋步兵",
        History(
            "1895 年，袁世凯在天津小站编练新建陆军。三年后，步队有了随营武备学堂。",
            "湖北省文旅厅 · 刘承恩",
            "https://wlt.hubei.gov.cn/bmdt/ztzl/zshb/201912/t20191226_1799607.shtml",
        ),
    ),
    (
        "野战炮队",
        History(
            "武昌起义时，南湖炮队从中和门进城，在蛇山等高处架起火炮，炮轰湖广总督署。",
            "广东省档案馆 · 武昌首义旧影",
            "https://da.gd.gov.cn/portal_home/archives/viewImg/4217",
        ),
    ),
    (
        "直系混成旅",
        History(
            "1918 年，冯玉祥率北洋第十六混成旅进驻常德。两年后直皖战争爆发，部队从常德开拔。",
            "常德市政协 · 冯玉祥在常德",
            "https://www.cdzx.gov.cn/sqmy/content_525420",
        ),
    ),
    (
        "敢死队",
        History(
            "1911 年 4 月 27 日，黄兴率一百二十余名敢死队员从广州小东营出发，攻入两广总督署。",
            "孙中山故居纪念馆 · 三二九起义指挥部旧址",
            "https://www.sunyat-sen.org/portal/article/index.html?cid=25&id=25643",
        ),
    ),
    (
        "地方民团",
        History(
            "民初山东的民团多由地方乡绅出面组建。团员平时仍操本业，遇有匪患就协助官府守卫乡里。",
            "《民国时期的山东民团》",
            "https://www.lsqn.cn/ChinaHistory/qing/200703/108058_3.html",
        ),
    ),
    (
        "上海商人",
        History(
            "1919 年 6 月 5 日，郑孝胥从上海大马路走到十六铺。他在当天的日记里记下了南北两市的罢市。",
            "郑孝胥日记 · 1919 年 6 月 5 日",
            "https://wxs.sass.org.cn/2023/0523/c6911a542761/page.htm",
        ),
    ),
    (
        "报社记者",
        Quote(
            "脑筋能想，腿脚能奔走，耳能听，手能写。",
            "黄远生论记者的「四能」· 江西省政协",
            "https://jxzx.jxnews.com.cn/system/2014/09/09/013311307.shtml",
        ),
    ),
    (
        "护商队",
        History(
            "1911 年，广州商人结成武装自卫的商团。到 1919 年，汇丰银行广州分行买办陈廉伯出任团长。",
            "广州地情网 · 广州商团",
            "https://www.gzsqw.org.cn/c/sdfzpc/dyj/39366.jhtml",
        ),
    ),
    (
        "筑路工程师",
        History(
            "京张铁路在青龙桥附近折成一个「人」字。列车沿折返线爬坡，路长了，坡度却缓了。",
            "北京市文物局 · 京张铁路南口至八达岭段",
            "https://wwj.beijing.gov.cn/bjww/362771/362779/dqpqgzdwwbhdw/523544/index.html",
        ),
    ),
    (
        "革命军",
        Quote(
            "革命者，世界之公理也。",
            "邹容《革命军》",
            "https://dfz.cq.gov.cn/zqlswh/rwby_417819/202607/t20260724_15852172.html",
        ),
    ),
    (
        "参战军",
        History(
            "北京政府对德宣战后，段祺瑞命徐树铮筹建参战军。军队到 1919 年初才正式成军，当年又改称边防军。",
            "《直皖战争》· 1982 年 8 月 6 日《人民日报》",
            "https://cn.govopendata.com/renminribao/1982/08/06/5/",
        ),
    ),
    (
        "卫戍营",
        Literature(
            "晓战随金鼓，宵眠抱玉鞍。",
            "李白《塞下曲六首》其一",
            "https://zh.wikisource.org/zh-hant/%E5%A1%9E%E4%B8%8B%E6%9B%B2_%28%E6%9D%8E%E7%99%BD%29",
        ),
    ),
    (
        "奉军步兵",
        History(
            "第二次直奉战争中，郭松龄率奉军仰攻山海关附近的三道关。守军居高射击，关下还布有地雷和电网。",
            "《申报》1924 年 10 月 25 日",
            "https://zh.wikisource.org/zh-hans/%E7%94%B3%E5%A0%B1/1924/10/25",
        ),
    ),
    (
        "装甲车队",
        History(
            "1928 年北伐军再次北上时，奉军把装备法国雷诺坦克的战车队派往河南。",
            "《抗日战争期间的中国坦克部队及作战》",
            "https://news.sina.com.cn/o/2005-03-21/09265417861s.shtml",
        ),
    ),
    (
        "滇军劲旅",
        History(
            "1916 年春，护国军在四川纳溪的棉花坡迎战北洋军。双方鏖战二十余日，护国军守住了阵地。",
            "九三学社四川省委 · 护国战争博物馆",
            "https://www.93sc.gov.cn/view/43970.html",
        ),
    ),
    (
        "山地炮队",
        History(
            "1905 年，江南制造局仿制德国克虏伯山炮，取名「克式七生五过山炮」。",
            "军博馆藏导览 · 山炮",
            "https://pg.js.cn/guide/military-museum/b1-cannon/mountain-gun.html",
        ),
    ),
    (
        "桂军巡防营",
        History(
            "1912 年 2 月，陆荣廷率巡防营进驻桂林，就任广西都督，随即改组广西军政府。",
            "抗日战争纪念网 · 桂军沿革",
            "https://m.krzzjn.com/show-1475-84795.html",
        ),
    ),
    (
        "议会卫队",
        Quote(
            "两院各设警卫长一人，调度全院警卫，受议长之指挥监督。",
            "《议院法》第八十七条",
            "https://zh.wikisource.org/zh-hant/%E8%AD%B0%E9%99%A2%E6%B3%95",
        ),
    ),
    // 政策、设施、事件与即时牌
    (
        "全民动员",
        Literature(
            "岂曰无衣？与子同袍。",
            "《诗经·秦风·无衣》",
            "https://zh.wikisource.org/zh-hant/%E8%A9%A9%E7%B6%93/%E7%84%A1%E8%A1%A3_%28%E7%A7%A6%E9%A2%A8%29",
        ),
    ),
    (
        "穿插突击",
        Quote(
            "攻其无备，出其不意。",
            "《孙子兵法·始计》",
            "https://zh.wikisource.org/zh/%E5%AD%AB%E5%AD%90_%28%E5%9B%9B%E5%BA%AB%E5%85%A8%E6%9B%B8%E6%9C%AC%29",
        ),
    ),
    (
        "严明军纪",
        Quote(
            "冻死不拆屋，饿死不掳掠。",
            "岳家军军号 · 《续资治通鉴》卷一二四",
            "https://zh.wikisource.org/wiki/%E7%BA%8C%E8%B3%87%E6%B2%BB%E9%80%9A%E9%91%91/%E5%8D%B7124",
        ),
    ),
    (
        "钱庄",
        History(
            "庄票写明金额、承兑钱庄和日期。到期后，两家钱庄在账簿上划转银两，商人便可结清货款。",
            "中国社会科学网 · 钱庄与庄票",
            "https://www.cssn.cn/dkzgxp/zgxp_zgshkx/sk2505/202507/t20250709_5885454.shtml",
        ),
    ),
    (
        "撤军",
        History(
            "1920 年，吴佩孚从衡阳撤兵北上。第三师经过武汉时，当地学生和报界前来欢迎。",
            "湖南省文史研究馆 · 吴佩孚在湖南主和撤防",
            "https://css.hunan.gov.cn/css/tslm/hxws/wssy/201902/wssw_23mgce/202302/t20230222_29253535.html",
        ),
    ),
    (
        "招商募股",
        History(
            "张謇从 1895 年起为大生纱厂筹款集股。四年后纱厂开机，直到 1907 年才召开第一次股东会。",
            "江苏省档案馆 · 大生纱厂档案",
            "https://dajs.gov.cn/art/2021/10/8/art_123_9651.html",
        ),
    ),
    (
        "临时拨款",
        History(
            "1912 年的《临时约法》把政府预决算、公债募集以及要由国库出钱的契约，都交给参议院议决。",
            "《中华民国临时约法》第十九条",
            "https://zh.wikisource.org/zh-hant/%E4%B8%AD%E8%8F%AF%E6%B0%91%E5%9C%8B%E8%87%A8%E6%99%82%E7%B4%84%E6%B3%95",
        ),
    ),
    (
        "教育章程",
        History(
            "1922 年 11 月 1 日，《学校系统改革案》以大总统令公布。「六三三」学制由此推行。",
            "广州市地方金融管理局 · 省城行街",
            "https://jrjgj.gz.gov.cn/tzgg/content/post_7979158.html",
        ),
    ),
    (
        "兵工厂",
        History(
            "1895 年，汉阳兵工厂投产八八式步枪。枪身刻有兵工厂的厂徽，人们叫它「汉阳造」。",
            "武汉市汉阳区人民政府 · 汉阳造",
            "https://www.hanyang.gov.cn/bmxxgk/zfgzjg/qjsj/fdzdgknr/zdjsxm/ssqk/202001/t20200112_727039.shtml",
        ),
    ),
    (
        "乡团公约",
        Quote(
            "德业相劝，过失相规，礼俗相交，患难相恤。",
            "《吕氏乡约》",
            "https://lnjj.qyjj.gov.cn/content.thtml?id=25419",
        ),
    ),
    (
        "公开讲演",
        History(
            "1924 年 1 月至 8 月，孙文在广州分十六次讲授三民主义。每次去学校礼堂，他都步行前往。",
            "澎湃新闻 · 孙中山与广东大学",
            "https://m.thepaper.cn/newsDetail_forward_1585427",
        ),
    ),
    (
        "号外",
        History(
            "1919 年 5 月 5 日，上海《新申报》赶印号外，刊出北京来电，报道前一天的学生游行。",
            "中国国家博物馆 · 上海《新申报》号外",
            "https://www.chnmuseum.cn/zp/zpml/gmww/202104/t20210407_249607.shtml",
        ),
    ),
    (
        "街头募捐",
        History(
            "上海学生筹备沿街募捐，给竹筒逐一编号。筹办者约定由中国银行保管捐款筒，另择日期开筒清点。",
            "《申报》1924 年 11 月 20 日",
            "https://zh.wikisource.org/zh/%E7%94%B3%E5%A0%B1/1924/11/20",
        ),
    ),
    (
        "临时约法",
        Quote(
            "中华民国之主权属于国民全体。",
            "《中华民国临时约法》第二条",
            "https://zh.wikisource.org/zh-hant/%E4%B8%AD%E8%8F%AF%E6%B0%91%E5%9C%8B%E8%87%A8%E6%99%82%E7%B4%84%E6%B3%95",
        ),
    ),
    (
        "侨界联络",
        History(
            "1907 年，张永福、陈楚楠、林义顺等向南洋各埠募款，在新加坡办起《中兴日报》，与保皇派论战。",
            "孙中山故居纪念馆 · 张永福",
            "https://sunyat-sen.org/portal/article/index.html?cid=23&id=25139",
        ),
    ),
    (
        "护国运动",
        Quote(
            "与全国民戮力拥护共和国体，使帝制永不发生。",
            "护国军通电 · 1915 年 12 月 31 日",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11734009.html",
        ),
    ),
    (
        "政治暗杀",
        History(
            "1913 年 3 月 20 日，宋教仁在上海火车站遇刺。两天后，他在沪宁铁路医院去世。",
            "湖南省档案馆 · 宋教仁",
            "https://sdaj.hunan.gov.cn/sdaj/wszt/xxsl/xxrw/200609/t20060928_1977864.html",
        ),
    ),
    (
        "辞源初版",
        History(
            "历时八年，《辞源》于 1915 年问世。近十万条词目里，既有古书典故，也有科学新词。",
            "商务印书馆 · 《辞源》百年",
            "https://www.cp.com.cn/Content/2016/01-26/1501506203.html",
        ),
    ),
    (
        "巴拿马太平洋万国博览会",
        History(
            "沈寿用丝线绣出西洋油画的明暗。1915 年，她的《耶稣像》在旧金山博览会上获奖。",
            "中国社会科学网 · 南通仿真绣",
            "https://www.cssn.cn/zjzg/fzwy/ftrq/202211/t20221130_5567731.shtml",
        ),
    ),
    // 衍生单位
    (
        "学员",
        History(
            "1909 年，云南陆军讲武堂在昆明开办。学员分习步、骑、炮、工四科，课表里还有国文、算术和地理。",
            "深圳市盐田区档案馆 · 云南陆军讲武堂",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11735314.html",
        ),
    ),
    (
        "民兵",
        Literature(
            "愿为市鞍马，从此替爷征。",
            "北朝民歌《木兰诗》",
            "https://zh.wikisource.org/zh-hant/%E6%9C%A8%E8%98%AD%E8%A9%A9",
        ),
    ),
    (
        "护国军",
        History(
            "护国军分为三军。蔡锷率第一军入川，李烈钧率第二军进广西，唐继尧兼领第三军，留守云南。",
            "孙中山故居纪念馆 · 护国运动",
            "https://www.sunyat-sen.org/portal/article/index.html?cid=24&id=25297",
        ),
    ),
    (
        "警卫",
        History(
            "民初参议院的警卫处设警卫长一人、巡官四人、巡长八人、巡警六十八人。院里的消防也由他们负责。",
            "中国第二历史档案馆 · 民国国会",
            "https://www.shac.net.cn/mgdacs/mgsqjgsz/201411/t20141112_2336.html",
        ),
    ),
    (
        "工兵",
        History(
            "1911 年 10 月 10 日夜，湖北新军工程第八营起义，夺取军械库，攻入湖广总督署。",
            "广东省档案馆 · 辛亥革命人物档案",
            "https://www.da.gd.gov.cn/portal_home/wap/archivesDetail/4214",
        ),
    ),
    (
        "新编旅",
        History(
            "1922 年，张作霖整编东三省军队。《申报》记载，新编的混成旅每旅辖三团，每团三营，每营四连。",
            "《申报》〈东三省军队改编之调查〉· 1922 年 10 月 8 日",
            "https://zh.wikisource.org/zh-hans/%E7%94%B3%E5%A0%B1/1922/10/08",
        ),
    ),
    (
        "民团",
        Quote(
            "出入相友，守望相助，疾病相扶持，则百姓亲睦。",
            "《孟子·滕文公上》",
            "https://zh.wikisource.org/zh-hant/%E5%AD%9F%E5%AD%90/%E6%BB%95%E6%96%87%E5%85%AC%E4%B8%8A",
        ),
    ),
    (
        "学生",
        Quote(
            "学而不思则罔，思而不学则殆。",
            "《论语·为政》",
            "https://zh.wikisource.org/zh-hant/%E8%AB%96%E8%AA%9E/%E7%88%B2%E6%94%BF%E7%AC%AC%E4%BA%8C",
        ),
    ),
    // 派系
    (
        "直系",
        History(
            "冯国璋去世后，曹锟和吴佩孚成为直系首领。1920 年 7 月，直系与奉系联手击败皖系，段祺瑞下台。",
            "中国作家网 · 吴佩孚与直皖战争",
            "https://www.chinawriter.com.cn/2014/2014-05-13/203541.html",
        ),
    ),
    (
        "江浙商帮",
        History(
            "1908 年，虞洽卿等旅沪宁波商人在上海创办四明银行，行址选在宁波路与江西路交口。",
            "武汉市江汉区政府 · 江汉有栋「争气楼」",
            "https://www.jianghan.gov.cn/xwzx/gzdt/jddt/202101/t20210115_1597914.shtml",
        ),
    ),
    (
        "革命派",
        History(
            "1905 年 8 月，孙文、黄兴、宋教仁等人在东京成立中国同盟会。三个月后，机关报《民报》创刊。",
            "孙中山故居纪念馆 · 中国同盟会与《民报》",
            "https://www.sunyat-sen.org/index.php/portal/article/index.html?cid=11&id=67529",
        ),
    ),
    (
        "皖系",
        History(
            "1918 年 9 月，皖系借安福国会推举徐世昌为大总统，接替直系首领冯国璋。",
            "《直皖战争》· 1982 年 8 月 6 日《人民日报》",
            "https://cn.govopendata.com/renminribao/1982/08/06/5/",
        ),
    ),
    (
        "奉系",
        History(
            "1922 年，奉军在第一次直奉战争中败北。张作霖回到关外，自任东三省保安总司令，设陆军整理处。",
            "辽宁省文旅厅 · 张氏帅府",
            "https://whly.ln.gov.cn/whly/mtjj/17375AF76BD84F20B951E4577FF30547/index.shtml",
        ),
    ),
    (
        "滇系",
        History(
            "1916 年元旦，云南军政府发布讨袁檄文，列举袁世凯二十大罪状。贵州、广西、广东等省相继独立。",
            "孙中山故居纪念馆 · 护国运动",
            "https://www.sunyat-sen.org/portal/article/index.html?cid=24&id=25297",
        ),
    ),
    (
        "旧桂系",
        History(
            "广州军政府改行七总裁合议制后，陆荣廷出任总裁之一，岑春煊任主席总裁。",
            "深圳市盐田区档案馆 · 护法军政府改组",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11735336.html",
        ),
    ),
    (
        "立宪派",
        History(
            "从 1909 年秋到次年秋，立宪派三度请愿。清廷终于宣布把召开国会的期限提前到 1913 年。",
            "全国哲学社会科学工作办公室 · 国会请愿运动",
            "https://www.nopss.gov.cn/n/2012/1204/c352974-19788788-2.html",
        ),
    ),
    (
        "学界",
        History(
            "1919 年 3 月 7 日，北大学生成立平民教育讲演团，把大学里的讲演带到校门之外。",
            "北京大学新闻网 · 平民教育讲演团",
            "https://news.pku.edu.cn/bjdxqzzggcdclybznzt/cxzshlxh/a_xqn_djbkwhst.htm",
        ),
    ),
    (
        "救粤军",
        History(
            "1919 年冬，援闽粤军已编成两个军。陈炯明兼领第一军，许崇智指挥第二军。",
            "文史广东 · 粤军名将邓仲元",
            "https://www.gdwsw.gov.cn/rwcq/content/post_22396.html",
        ),
    ),
    (
        "新桂系",
        History(
            "李宗仁、黄绍竑、白崇禧原在旧桂系军中任职。三人合力统一广西，形成新桂系。",
            "广西档案信息网 · 广西历史沿革（三）",
            "https://www.gxdag.org.cn/show/141/3825",
        ),
    ),
    // 城市地牌
    (
        "北京",
        History(
            "1919 年 5 月 3 日夜，学生们在红楼赶制旗帜和标语。次日，五四游行的队伍从这里出发。",
            "北京大学新闻网 · 北大红楼",
            "https://news.pku.edu.cn/info/4031/741021.htm",
        ),
    ),
    (
        "西安",
        Literature(
            "春风得意马蹄疾，一日看尽长安花。",
            "孟郊《登科后》",
            "https://zh.wikisource.org/zh-hant/%E7%99%BB%E7%A7%91%E5%BE%8C",
        ),
    ),
    (
        "保定",
        History(
            "1733 年，直隶总督在保定古莲花池建莲池书院。1906 年，这座园林以「莲池公园」之名向公众开放。",
            "河北省文物局 · 古莲花池",
            "https://wenwu.hebei.gov.cn/system/2023/10/16/030257948.shtml",
        ),
    ),
    (
        "太原",
        Literature(
            "晋祠流水如碧玉，浮舟弄水箫鼓鸣。",
            "李白《忆旧游寄谯郡元参军》",
            "https://zh.wikisource.org/zh-hant/%E6%9D%8E%E5%A4%AA%E7%99%BD%E9%9B%86%E6%B3%A8_%28%E5%9B%9B%E5%BA%AB%E5%85%A8%E6%9B%B8%E6%9C%AC%29/%E5%8D%B713",
        ),
    ),
    (
        "长沙",
        History(
            "1911 年 10 月 22 日，焦达峰、陈作新率新军攻入巡抚衙门，湖南军政府随即成立。",
            "湖南省档案局 · 湖南省政府",
            "https://sdaj.hunan.gov.cn/dacy/qzjs/201512/t20151228_2792264.html",
        ),
    ),
    (
        "佛山",
        History(
            "1903 年 10 月，广三铁路全线通车。佛山老站就在今天汾江路和佛罗路的交会处。",
            "广东省港澳办 · 广三铁路",
            "https://www.gdhmo.gov.cn/ygadwqcs/fs/content/post_109692.html",
        ),
    ),
    (
        "柳州",
        Literature(
            "岭树重遮千里目，江流曲似九回肠。",
            "柳宗元《登柳州城楼寄漳汀封连四州》",
            "https://zh.wikisource.org/zh-hant/%E7%99%BB%E6%9F%B3%E5%B7%9E%E5%9F%8E%E6%A8%93%E5%AF%84%E6%BC%B3%E6%B1%80%E5%B0%81%E9%80%A3%E5%9B%9B%E5%B7%9E%E5%88%BA%E5%8F%B2",
        ),
    ),
    (
        "曲阜",
        Literature(
            "浴乎沂，风乎舞雩，咏而归。",
            "曾皙 · 《论语·先进》",
            "https://zh.wikisource.org/wiki/%E8%AB%96%E8%AA%9E/%E5%85%88%E9%80%B2%E7%AC%AC%E5%8D%81%E4%B8%80",
        ),
    ),
    (
        "襄阳",
        Literature(
            "襄阳好风日，留醉与山翁。",
            "王维《汉江临眺》",
            "https://zh.wikisource.org/zh-hant/%E6%BC%A2%E6%B1%9F%E8%87%A8%E7%9C%BA",
        ),
    ),
    (
        "杭州",
        Literature(
            "欲把西湖比西子，淡妆浓抹总相宜。",
            "苏轼《饮湖上初晴后雨》",
            "https://zh.wikisource.org/zh-hant/%E9%A3%B2%E6%B9%96%E4%B8%8A%E5%88%9D%E6%99%B4%E5%BE%8C%E9%9B%A8",
        ),
    ),
    (
        "本溪",
        History(
            "本溪湖工业遗产群形成于 1905 年。煤矿的中央大斜井、炼铁厂旧址和本溪湖火车站都在其中。",
            "本溪市文旅局 · 本溪湖工业遗产群",
            "https://wlgdj.benxi.gov.cn/publicity/jytabl/szxta/2023nzx/113553",
        ),
    ),
    (
        "福州",
        History(
            "1869 年，船政局造的第一艘千吨级蒸汽轮船「万年清」下水。二十年后，全钢甲舰「平远」也在马尾下水。",
            "福建省交通运输厅 · 福州船政局",
            "https://jtyst.fujian.gov.cn/fjgh/ghzxxxgk/ghzxywdt/202606/t20260625_7168053.html",
        ),
    ),
    (
        "威海",
        History(
            "1930 年，中国从英国手中收回威海卫。接管经过由当地管理公署编入《威海卫筹收接管行政工作报告书》。",
            "国家档案局 · 威海卫收回档案",
            "https://www.saac.gov.cn/daj/c100222/202610/8b29f8a0cf1f4f7cbeb268cc9b8e3318.shtml",
        ),
    ),
    (
        "秦皇岛",
        History(
            "1898 年，光绪帝批准秦皇岛开埠建港。次年，港口开始修建大小码头和铁路专用线。",
            "河北省文旅厅 · 秦皇岛港",
            "https://whly.hebei.gov.cn/c/2024-06-03/576643.html",
        ),
    ),
    (
        "唐山",
        History(
            "1881 年，唐廷枢主持修筑从唐山到胥各庄的铁路。同年，唐山造出了「龙号」蒸汽机车。",
            "河北省文旅厅 · 凤凰重生说唐山",
            "https://whly.hebei.gov.cn/c/2023-08-31/573612.html",
        ),
    ),
    (
        "郑州",
        History(
            "京汉、汴洛两条铁路在郑州交会，北方棉花在这里集散。1922 年，郑州获准自开商埠。",
            "郑州市政府 · 近代郑州商埠",
            "https://public.zhengzhou.gov.cn/D1102X/6015569.jhtml",
        ),
    ),
    (
        "九江",
        Literature(
            "浔阳江头夜送客，枫叶荻花秋瑟瑟。",
            "白居易《琵琶行》",
            "https://zh.wikisource.org/zh-hant/%E6%B1%9F%E8%A5%BF%E9%80%9A%E5%BF%97_%28%E5%9B%9B%E5%BA%AB%E5%85%A8%E6%9B%B8%E6%9C%AC%29/%E5%8D%B7150",
        ),
    ),
    (
        "昆明",
        Literature(
            "五百里滇池，奔来眼底，披襟岸帻，喜茫茫空阔无边。",
            "孙髯翁《大观楼长联》",
            "https://www.spp.gov.cn/spp/zhuanlan/202604/t20260419_726061.shtml",
        ),
    ),
    (
        "东莞",
        History(
            "1839 年，林则徐在虎门海滩主持销烟。两万多箱鸦片在两座销烟池中当众销毁。",
            "东莞市纪委监委 · 林则徐销烟池与虎门炮台旧址",
            "https://dgjj.dg.gov.cn/dgjj/gxlf/202006/633934e413764e3a8f0dfe884295e0f6.shtml",
        ),
    ),
    (
        "奉天",
        History(
            "1921 年，东北兵工厂在奉天军械厂的基础上建成。次年，工厂正式定名为「东三省兵工厂」。",
            "沈剑韬 · 东北兵工厂简介",
            "https://www.krzzjn.com/show-2050-123080.html",
        ),
    ),
    (
        "上海",
        History(
            "1927 年 8 月，上海海关大钟从伦敦运抵上海。大钟吊上七十多米高的钟楼时，外滩的行人纷纷驻足观看。",
            "《外滩海关大楼大钟》· 新浪转载",
            "https://news.sina.com.cn/o/2017-08-18/doc-ifykcqav9856979.shtml",
        ),
    ),
    (
        "重庆",
        History(
            "1891 年重庆海关开关。十一处验关点，有八处设在南岸。江边石壁上还刻着「重庆关税务司界」。",
            "重庆市政府 · 重庆海关旧址",
            "https://www.cq.gov.cn/ywdt/zwhd/qxdt/202105/t20210521_9310007.html",
        ),
    ),
    (
        "烟台",
        History(
            "1892 年，华侨张弼士在烟台创办张裕酿酒公司，开中国工业化酿造葡萄酒的先河。",
            "烟台市国资委 · 张裕酿酒公司",
            "https://gzw.yantai.gov.cn/col/col9065/art/2026/art_e4a575e93e3946c88bbd4f74b55c587f.html",
        ),
    ),
    (
        "镇江",
        Literature(
            "何处望神州？满眼风光北固楼。",
            "辛弃疾《南乡子·登京口北固亭有怀》",
            "https://zh.wikisource.org/zh-hant/%E5%8D%97%E4%B9%A1%E5%AD%90%C2%B7%E8%88%9F%E4%B8%AD%E8%AE%B0%E6%A2%A6",
        ),
    ),
    (
        "宁波",
        History(
            "范钦的天一阁里藏有明代科举录。四百多年间，这批记录举人、进士姓名的书由范家十三代人传了下来。",
            "国家档案局 · 天一阁藏明代科举录",
            "https://www.saac.gov.cn/mowcn/cn/6sbs/202512/728da5ecf38e4fdf91aecbaa4c6401d0.shtml",
        ),
    ),
    (
        "宜昌",
        History(
            "1876 年，《烟台条约》把宜昌列为通商口岸。次年，宜施道孙家谷与英国领事馆着手办理开埠。",
            "湖北省文旅厅 · 辛亥革命时期的宜昌海关",
            "https://wlt.hubei.gov.cn/bmdt/ztzl/zshb/201912/t20191226_1799443.shtml",
        ),
    ),
    (
        "汕头",
        History(
            "华侨寄回家乡的书信和汇款，合称「侨批」。从 1919 年起，汕头邮政局逐封加盖日戳，记下侨批到埠的日子。",
            "中国邮政 · 侨批纸短，家国情长",
            "https://www.chinapost.com.cn/cn/report/2606/6669-1.htm",
        ),
    ),
    (
        "泉州",
        History(
            "1087 年，北宋在泉州城南的晋江边设市舶司，专管往来海船的贸易。",
            "泉州市政府 · 市舶司遗址",
            "https://www.quanzhou.gov.cn/zfb/xxgk/ztxxgk/ggwhty/whssml/202305/t20230516_2880614.htm",
        ),
    ),
    (
        "南通",
        History(
            "1905 年，张謇在濠河畔创办南通博物苑，想用馆里的实物补充学校的课堂教学。他自己也捐出了藏品。",
            "中国地质大学（北京）· 张謇与南通博物苑",
            "https://jjb.cugb.edu.cn/c/2020-11-16/674404.shtml",
        ),
    ),
    (
        "成都",
        Literature(
            "晓看红湿处，花重锦官城。",
            "杜甫《春夜喜雨》",
            "https://zh.wikisource.org/zh-hant/%E6%98%A5%E5%A4%9C%E5%96%9C%E9%9B%A8",
        ),
    ),
    (
        "青岛",
        History(
            "1922 年 12 月 10 日，中国收回胶澳，在原租借地开设商埠。",
            "青岛市政府 · 青岛建置沿革",
            "https://www.qingdao.gov.cn/yfqd/qdgk/lsyg/202009/t20200903_64.shtml",
        ),
    ),
    (
        "厦门",
        History(
            "1921 年，陈嘉庚创办厦门大学，校址选在相传郑成功当年练兵的演武场。",
            "厦门大学 · 群贤楼群",
            "https://news.xmu.edu.cn/info/1003/516382.htm",
        ),
    ),
    (
        "扬州",
        Literature(
            "二十四桥明月夜，玉人何处教吹箫？",
            "杜牧《寄扬州韩绰判官》",
            "https://zh.wikisource.org/zh-hant/%E5%AF%84%E6%8F%9A%E5%B7%9E%E9%9F%93%E7%B6%BD%E5%88%A4%E5%AE%98",
        ),
    ),
    (
        "湖州",
        History(
            "1851 年，南浔辑里村出产的「荣记」湖丝远赴伦敦，在首届世界博览会上获奖。",
            "湖州市政协 · 辑里湖丝",
            "https://zxb.huzhou.gov.cn/wszl/20170513/i3872346.html",
        ),
    ),
    (
        "苏州",
        Literature(
            "姑苏城外寒山寺，夜半钟声到客船。",
            "张继《枫桥夜泊》",
            "https://zh.wikisource.org/zh-hant/%E6%A5%93%E6%A9%8B%E5%A4%9C%E6%B3%8A",
        ),
    ),
    (
        "无锡",
        History(
            "荣宗敬、荣德生兄弟在家乡无锡创办面粉厂。后来人们熟知的茂新面粉厂，正是荣氏实业的起点。",
            "无锡市委宣传部 · 荣氏实业",
            "https://xcb.wuxi.gov.cn/doc/2024/06/03/4325468.shtml",
        ),
    ),
    (
        "信阳",
        History(
            "民国初年，信阳五大茶社制出的本山毛尖有了共同的名字，叫「信阳毛尖」。",
            "农业农村部 · 信阳毛尖",
            "https://cnafun.moa.gov.cn/zt/gjcr/202005/t20200508_6343394.html",
        ),
    ),
    (
        "嘉兴",
        Literature(
            "蟹舍渔村两岸平，菱花十里棹歌声。",
            "朱彝尊《鸳鸯湖棹歌》",
            "https://www.shidianguji.com/book/SBCK278/chapter/SBCK278_35",
        ),
    ),
    (
        "绍兴",
        Literature(
            "此地有崇山峻岭，茂林修竹。",
            "王羲之《兰亭集序》",
            "https://zh.wikisource.org/zh-hans/%E8%98%AD%E4%BA%AD%E4%BF%AE%E8%A4%89%E8%A9%A9%E9%9B%86%E5%BA%8F",
        ),
    ),
    (
        "梧州",
        History(
            "1897 年，梧州开埠。到二十世纪二十年代，街上的老屋渐渐让位给骑楼，楼下开店，楼上住人。",
            "《经济参考报》· 城中之城：骑楼城里书新篇",
            "https://www.jjckb.cn/2016-12/07/c_135886140.htm",
        ),
    ),
    (
        "贵阳",
        History(
            "1598 年，贵州巡抚江东之倡建甲秀楼。楼基选在南明河中的鳌矶石上，浮玉桥通往两岸。",
            "贵阳贵安漫游计划 · 甲秀楼",
            "https://www.yp.gov.cn/contents/2026/09/21/receive-8306cdd9-b5a3-4ebc-bc76-57003668d510.html",
        ),
    ),
    (
        "桂林",
        Literature(
            "江作青罗带，山如碧玉篸。",
            "韩愈《送桂州严大夫》",
            "https://zh.wikisource.org/wiki/%E9%80%81%E6%A1%82%E5%B7%9E%E5%9A%B4%E5%A4%A7%E5%A4%AB",
        ),
    ),
    (
        "大理",
        History(
            "大理崇圣寺的千寻塔是十六层方形砖塔。南北各有一座小塔，塔身八角，各高十层。",
            "文化和旅游部 · 崇圣寺三塔",
            "https://sjfw.mct.gov.cn/site/dataservice/culdetails?curId=10&id=35077",
        ),
    ),
    (
        "玉溪",
        History(
            "玉溪窑从元代开始烧制青花瓷。器形粗犷，青花色泽深沉。元明两代，玉溪是景德镇以外的重要青花瓷产地。",
            "玉溪市政府 · 玉溪窑青花瓷",
            "https://www.yuxi.gov.cn/yxszfxxgk/jyyatabljg7037/20241112/1567091.html",
        ),
    ),
    (
        "开封",
        Literature(
            "新声巧笑于柳陌花衢，按管调弦于茶坊酒肆。八荒争凑，万国咸通。",
            "孟元老《东京梦华录》序",
            "https://zh.wikisource.org/wiki/%E6%9D%B1%E4%BA%AC%E5%A4%A2%E8%8F%AF%E9%8C%84",
        ),
    ),
    (
        "哈尔滨",
        History(
            "1910 年，哈尔滨暴发鼠疫。伍连德受命主持防疫，城里的疫况开始向公众公布。",
            "国家档案局 · 伍连德与哈尔滨防疫档案",
            "https://www.saac.gov.cn/mowcn/cn/6sbs/202512/e293b373c6604aa2b45ce1f33d62875c.shtml",
        ),
    ),
    (
        "芜湖",
        History(
            "清末，李鸿章奏请将镇江米市移到芜湖。据《芜湖县志》记载，光绪年间这里一天的稻米买卖就超过万石。",
            "芜湖市市场监管局 · 芜湖米市",
            "https://amr.wuhu.gov.cn/xwdt/zscqdt/8924733.html",
        ),
    ),
    (
        "安庆",
        History(
            "1861 年，曾国藩在安庆筹办内军械所，延请徐寿、华蘅芳。四年后，两人参与研制的「黄鹄号」明轮船下水。",
            "无锡市锡山区政府 · 华蘅芳与安庆内军械所",
            "https://www.jsxishan.gov.cn/doc/2026/02/10/4731876.shtml",
        ),
    ),
    (
        "合肥",
        History(
            "孙权围合肥，张辽夜募八百人，天明便披甲持戟，直冲到孙权麾下。吴军退至逍遥津，张辽又率步骑追击。",
            "《资治通鉴》卷六十七",
            "https://zh.wikisource.org/zh/%E8%B3%87%E6%B2%BB%E9%80%9A%E9%91%91/%E5%8D%B7067",
        ),
    ),
    (
        "蚌埠",
        History(
            "1911 年，津浦铁路淮河大桥通车。淮河南岸的蚌埠从一处渡口逐渐兴起，成为铁路重镇。",
            "蚌埠市龙子湖区政府 · 淮河大铁桥",
            "https://www.bblzh.gov.cn/xwzx/zwyw/5001471.html",
        ),
    ),
    (
        "抚顺",
        History(
            "抚顺西露天矿始采于 1901 年，1914 年改为露天开采。矿坑东起平顶山脚下，西至古城子河畔。",
            "《辽宁日报》· 抚顺西露天矿",
            "https://epaper.lnd.com.cn/lnrbepaper/pc/con/201912/25/content_56856.html",
        ),
    ),
    (
        "鞍山",
        History(
            "鞍山一号高炉从 1917 年动工，1919 年 4 月 29 日投产。炉上大部分设备来自德国。",
            "辽宁省文旅厅 · 鞍山钢铁厂早期建筑",
            "https://whly.ln.gov.cn/whly/wlzt/lnww/zdwwbhdw/CFB45506B063492A93271704FF1366BC/index.shtml",
        ),
    ),
    (
        "广州",
        History(
            "1921 年 2 月 15 日，广州市政厅成立，设财政、公安、工务、教育、卫生、公用六局，首任市长为孙科。",
            "广州市地方金融管理局 · 省城行街，广州 1921",
            "https://jrjgj.gz.gov.cn/zwgk/ddjs/content/post_7979159.html",
        ),
    ),
    (
        "武汉",
        History(
            "1911 年 10 月 10 日夜，新军在武昌起义，先夺楚望台。随后两天，汉阳、汉口相继光复。",
            "深圳市盐田区档案馆 · 武昌起义",
            "https://www.yantian.gov.cn/ytdayszxxw/lsjt/content/post_11734985.html",
        ),
    ),
    (
        "南京",
        History(
            "南京城墙博物馆藏有一块明洪武年间的城砖。砖上七十九字，记下了从监造官员到窑匠、砖工共十七人的姓名。",
            "清风扬帆网 · 南京明城墙城砖铭文",
            "https://www.jssjw.gov.cn/art/2019/8/9/art_437_32810.html",
        ),
    ),
    (
        "济南",
        History(
            "1912 年 11 月，济南泺口黄河铁桥竣工。此前分南北两段行车的津浦铁路由此全线贯通。",
            "大众网 · 济南桥梁史",
            "https://jinan.dzwww.com/qcxw/202403/t20240331_13918739.htm",
        ),
    ),
    (
        "大连",
        History(
            "1900 年，大连旅顺军港北面建起了火车站。木结构候车室正中，立着一座覆有铁皮鱼鳞瓦的塔楼。",
            "辽宁省文旅厅 · 旅顺火车站旧址",
            "https://whly.ln.gov.cn/whly/wlzt/lnww/zdwwbhdw/6EEEF867BB084C168B60CDCF10D2497F/index.shtml",
        ),
    ),
    (
        "满洲里",
        History(
            "1901 年，中东铁路西线建成。列车从俄国进入中国东北的第一站，得名「满洲里站」。",
            "区划地名网 · 满洲里市历史沿革",
            "https://www.xzqh.org/html/show/nm/28939.html",
        ),
    ),
    (
        "蒙自",
        History(
            "1909 年，滇越铁路通到蒙自碧色寨。次年全线通车，从这里北上可到昆明，南下直达越南海防港。",
            "蒙自市人民政府 · 百年滇越铁路之碧色寨车站",
            "https://www.hhmz.gov.cn/info/1071/268071.htm",
        ),
    ),
    (
        "南宁",
        History(
            "1907 年元旦，清政府宣布南宁自开商埠，章程明定外国不得设立租界。3 月 17 日，南宁海关正式开关。",
            "广西档案信息网 · 南宁开埠",
            "https://www.gxdag.org.cn/show/142/3546",
        ),
    ),
    (
        "江门",
        History(
            "五邑人把侨批叫作「银信」。江门的华侨博物馆里，至今保存着这些银信和当年的华侨护照。",
            "江门市政府 · 五邑华侨华人博物馆",
            "https://www.jiangmen.gov.cn/jmwgj/gkmlpt/content/2/2993/mpost_2993481.html",
        ),
    ),
    (
        "兰州",
        History(
            "1909 年，兰州黄河铁桥建成。今天的中山桥，是黄河上游第一座永久性铁桥。",
            "甘肃省政府外事办 · 兰州黄河铁桥",
            "https://www.gswbj.gov.cn/a/2026/08/28/29352.html",
        ),
    ),
    (
        "天津",
        Literature(
            "繁华谁唤醒，听一百八杵早晚钟声。",
            "天津鼓楼楹联 · 《天津日报》",
            "https://epaper.tianjinwe.com/tjrb/h5/html5/2026-02/20/content_143084_3160676.htm",
        ),
    ),
    (
        "南昌",
        Literature(
            "落霞与孤鹜齐飞，秋水共长天一色。",
            "王勃《滕王阁序》",
            "https://zh.wikisource.org/zh-hant/%E6%BB%95%E7%8E%8B%E9%98%81%E5%BA%8F",
        ),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck::{CARDS, FACTIONS, TOKENS};
    use std::collections::BTreeSet;

    #[test]
    fn every_card_token_and_faction_has_a_distinct_sourced_note() {
        let expected: BTreeSet<_> = CARDS
            .iter()
            .map(|c| c.0)
            .chain(TOKENS)
            .chain(FACTIONS)
            .collect();
        let mut names = BTreeSet::new();
        let mut texts = BTreeSet::new();
        for (name, note) in NOTES {
            assert!(names.insert(*name), "duplicate note for {name}");
            let [kind, text, credit, url] = note.fields();
            assert!(!text.trim().is_empty() && texts.insert(text), "{name}");
            assert!(
                !credit.trim().is_empty() && url.starts_with("https://"),
                "{name} needs a source"
            );
            let printed = read(name).unwrap();
            let excerpt = match kind {
                "文学" | "原文" => format!("“{text}”"),
                "史事" => text.to_string(),
                _ => panic!("unknown note type for {name}"),
            };
            assert!(
                printed.ends_with(&format!("· {kind}\n{excerpt}\n{credit}\n{url}")),
                "{name}"
            );
        }
        assert_eq!(names, expected);
    }
}
