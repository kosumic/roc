// The gallery pairs each illustrated portrait with its original photograph.
function portraitEntry(
  title: string,
  sheet: string,
  tile: number,
  file: string,
  source: string,
  columns = 2,
) {
  const url = source.startsWith("https://")
    ? source
    : "https://commons.wikimedia.org/wiki/File:" + source;
  return { title, sheet, tile, file, url, columns };
}

const portraits: Record<string, ReturnType<typeof portraitEntry>> = {
  邓铿: portraitEntry("粤军参谋长", "yue", 1, "deng.jpg", "邓铿.jpg", 3),
  李济深: portraitEntry(
    "第四军军长",
    "iron",
    0,
    "jishen.jpg",
    "Li_Jishen_(李濟深),_Liangyou,_1927-08-30.jpg",
  ),
  张发奎: portraitEntry(
    "铁军军长",
    "iron",
    1,
    "fakui.jpg",
    "Zhang_Fakui_(張發奎),_Liangyou,_1929-12-30.jpg",
  ),
  黄绍竑: portraitEntry(
    "广西省主席",
    "newgui",
    1,
    "shaohong.jpg",
    "Huang_Shaohong.jpg",
    3,
  ),
  张作霖: portraitEntry(
    "东北王",
    "beacons",
    0,
    "zhang.jpg",
    "Zhang_Zuolin.jpg",
  ),
  陈济棠: portraitEntry("南天王", "beacons", 1, "chen.jpg", "Chen_Jitang2.jpg"),
  孙文: portraitEntry(
    "国父",
    "beacons",
    2,
    "sun.jpg",
    "Sun_Yat-sen_1924_Guangzhou.jpg",
  ),
  张謇: portraitEntry("状元实业家", "beacons", 3, "jian.jpg", "Zhang_Jian.jpg"),
  阎锡山: portraitEntry(
    "山西王",
    "frontier",
    0,
    "xishan.jpg",
    "Yan_Xishan1.jpg",
  ),
  白崇禧: portraitEntry(
    "小诸葛",
    "frontier",
    1,
    "chongxi.jpg",
    "General-Bai-1926.jpg",
  ),
  韩复榘: portraitEntry(
    "山东省主席",
    "frontier",
    2,
    "fuju.jpg",
    "Han_Fuju_1929.jpg",
  ),
  龙云: portraitEntry("云南王", "frontier", 3, "longyun.jpg", "Long_Yun2.jpg"),
  戴笠: portraitEntry("间谍王", "command", 0, "daili.jpg", "Dai_Li3.jpg"),
  段祺瑞: portraitEntry("六不总理", "command", 1, "duan.jpg", "Duan_Qirui.jpg"),
  孙传芳: portraitEntry(
    "东南王",
    "command",
    2,
    "chuanfang.jpg",
    "Sun_Chuanfang2.jpg",
  ),
  蒋介石: portraitEntry(
    "黄埔校长",
    "command",
    3,
    "chiang.jpg",
    "Chiang_Kai-shek_when_he_was_Commandant_of_Whampoa_Academy_%28May%2C_12%2C_1924%29.jpg",
  ),
  蔡元培: portraitEntry(
    "北大校长",
    "academy",
    0,
    "cai.jpg",
    "Cai_Yuanpei8.jpg",
  ),
  胡适: portraitEntry("适之先生", "academy", 1, "hu.jpg", "Hu_Shih.jpg"),
  林徽因: portraitEntry(
    "建筑学家",
    "academy",
    2,
    "lin.jpg",
    "Lin_Huiyin_portrait.jpg",
  ),
  梁启超: portraitEntry(
    "饮冰室主人",
    "academy",
    3,
    "liang.jpg",
    "Liang_Qichao2.jpg",
  ),
  黄兴: portraitEntry("克强先生", "republic", 0, "huang.jpg", "Huang_Xing.jpg"),
  宋教仁: portraitEntry(
    "渔父",
    "republic",
    1,
    "song.jpg",
    "Sung_Chiao-jen.jpg",
  ),
  胡汉民: portraitEntry("展堂先生", "republic", 2, "hanmin.jpg", "胡展堂.jpg"),
  汪精卫: portraitEntry(
    "国府主席",
    "republic",
    3,
    "jingwei.jpg",
    "Portrait_of_Wang_Jingwei.jpg",
  ),
  吴佩孚: portraitEntry("玉帅", "northern", 0, "wu.jpg", "Wu_Peifu.jpg"),
  曹锟: portraitEntry("贿选总统", "northern", 1, "cao.jpg", "Cao_Kun.jpg"),
  张宗昌: portraitEntry(
    "狗肉将军",
    "northern",
    2,
    "zongchang.jpg",
    "Zhang_Zongchang5_(cropped).jpg",
  ),
  徐树铮: portraitEntry(
    "小徐",
    "northern",
    3,
    "xu.jpg",
    "1925_Xu_Shuzheng.jpg",
  ),
  袁世凯: portraitEntry(
    "袁宫保",
    "assembly",
    0,
    "yuan.jpg",
    "Yuan_Shikai_in_uniform.jpg",
  ),
  黎元洪: portraitEntry(
    "黎菩萨",
    "assembly",
    1,
    "yuanhong.jpg",
    "https://www.loc.gov/resource/ggbain.07820/",
  ),
  徐世昌: portraitEntry(
    "文治总统",
    "assembly",
    2,
    "shichang.jpg",
    "Xu_Shichang2.jpg",
  ),
  冯国璋: portraitEntry(
    "直系首领",
    "assembly",
    3,
    "guozhang.jpg",
    "https://www.loc.gov/resource/ggbain.23725/",
  ),
  张勋: portraitEntry("辫帅", "palace", 0, "zhangxun.jpg", "Zhang_Xun2.jpg"),
  溥仪: portraitEntry(
    "末代皇帝",
    "palace",
    1,
    "puyi.png",
    "Puyi,_1920s,_1930s.png",
  ),
  康有为: portraitEntry(
    "康圣人",
    "palace",
    2,
    "kang.jpg",
    "Kang_Yu-wei_cph.3a45114.jpg",
  ),
  冯玉祥: portraitEntry(
    "基督将军",
    "palace",
    3,
    "yuxiang.jpg",
    "Feng_Yuxiang.jpg",
  ),
  陈炯明: portraitEntry(
    "粤军总司令",
    "southern",
    0,
    "jiongming.jpg",
    "Chen_Jiongming.jpg",
  ),
  陆荣廷: portraitEntry(
    "两广巡阅使",
    "southern",
    1,
    "lu.jpg",
    "Lu_Rongting.jpg",
  ),
  莫荣新: portraitEntry("广东督军", "southern", 2, "mo.jpg", "莫荣新.jpg"),
  唐继尧: portraitEntry(
    "云南督军",
    "southern",
    3,
    "tang.jpg",
    "Tang_Jiyao.jpg",
  ),
  宋子文: portraitEntry(
    "财政部长",
    "passage",
    0,
    "ziwen.jpg",
    "T._V._Soong.jpg",
  ),
  李宗仁: portraitEntry(
    "代总统",
    "passage",
    1,
    "zongren.jpg",
    "李宗仁戎裝照.jpg",
  ),
  蔡锷: portraitEntry("护国将军", "passage", 2, "caie.jpg", "Cai_E4.jpg"),
  陈廉伯: portraitEntry(
    "商团团长",
    "passage",
    3,
    "lianbo.png",
    "Chen_Lianbo.png",
  ),
};

function legendTitle(name: string) {
  const title = tr(portraits[name]?.title ?? "");
  return title
    ? '<span class="legend-rail"><span class="legend-title" style="--letters:' +
        title.length +
        '">' +
        title +
        "</span></span>"
    : "";
}

function portraitCredits() {
  return Object.entries(portraits)
    .map(
      ([name, p]) =>
        '<a target="_blank" rel="noopener noreferrer" href="' +
        p.url +
        '">' +
        tr(name) +
        "</a>",
    )
    .join(" · ");
}
