// The v3 deck editor saved anonymous counts in a different order for each
// faction. Freeze that schema here. A former landmark gets one city with
// exactly its old resource colours, including when several landmarks were
// in the same city. New saves use names and do not need this lookup.
function oldDeck(
  f: number,
  counts: number[],
): Record<string, number> | undefined {
  const starter = [
    "严明军纪 北京 侦骑 保定军校 保定 全民动员 北洋步兵 襄阳 吴佩孚 唐山 威海 太原 秦皇岛 敢死队 曲阜 西安 武汉 长沙 本溪 福州 济南 直系混成旅 穿插突击 东莞 野战炮队 郑州",
    "上海商人 上海 上海总商会 重庆 湖州 烟台 嘉兴 地方民团 宁波 江门 汕头 护商队 报社记者 招商募股 撤军 无锡 宜昌 扬州 筑路工程师 绍兴 镇江 苏州 钱庄 厦门 信阳",
    "上海 侦骑 侨界联络 全民动员 北洋步兵 南京 襄阳 威海 孙文 宋教仁 佛山 汕头 广州 护国运动 撤军 教育章程 敢死队 昆明 西安 武汉 长沙 宜昌 本溪 福州 东莞 革命党支部 革命军 黄兴 泉州 厦门",
    "上海商人 上海 哈尔滨 临时拨款 南通 重庆 卫戍营 参战军 合肥 开封 宁波 安庆 安福俱乐部 抚顺 报社记者 撤军 教育章程 段祺瑞 宜昌 成都 天津 芜湖 镇江 蚌埠 青岛",
    "东三省督军署 哈尔滨 侦骑 兵工厂 合肥 唐山 开封 威海 大连 奉军步兵 奉天 秦皇岛 张作霖 抚顺 本溪 福州 济南 满洲里 穿插突击 芜湖 蚌埠 装甲车队 野战炮队 钱庄 郑州 鞍山",
    "侦骑 玉溪 唐继尧 地方民团 大理 山地炮队 秦皇岛 护国军政府 敢死队 无锡 昆明 桂林 梧州 本溪 福州 滇军劲旅 九江 蒙自 穿插突击 筑路工程师 绍兴 苏州 东莞 郑州 贵阳 信阳",
    "严明军纪 临时约法 乡团公约 玉溪 北洋步兵 襄阳 南宁 地方民团 地方议会 大理 佛山 护商队 无锡 曲阜 杭州 桂军巡防营 桂林 梧州 西安 长沙 扬州 绍兴 贵阳 陆荣廷 柳州 信阳",
    "上海 临时约法 北京 保定 南通 北洋步兵 南京 襄阳 国会 兰州 太原 佛山 广州 护国运动 报社记者 撤军 教育章程 曲阜 梁启超 西安 武汉 长沙 宜昌 成都 镇江 议会卫队",
    "上海 侦骑 公开讲演 北京大学 南通 号外 烟台 唐山 威海 汕头 报社记者 撤军 昆明 宜昌 本溪 福州 成都 九江 南昌 镇江 蔡元培 街头募捐 野战炮队 郑州 青岛",
  ][f];
  const cities =
    "北京 西安 保定 太原 长沙 佛山 柳州 曲阜 襄阳 杭州 本溪 福州 威海 秦皇岛 唐山 郑州 九江 昆明 东莞 奉天 上海 重庆 烟台 镇江 宁波 宜昌 汕头 泉州 南通 成都 青岛 厦门 扬州 湖州 苏州 无锡 信阳 嘉兴 绍兴 梧州 贵阳 桂林 大理 玉溪 开封 哈尔滨 芜湖 安庆 合肥 蚌埠 抚顺 鞍山 广州 武汉 南京 济南 大连 满洲里 蒙自 南宁 江门 兰州 天津 南昌";
  const common =
    "侦骑 北洋步兵 野战炮队 敢死队 全民动员 穿插突击 严明军纪 地方民团 上海商人 报社记者 护商队 筑路工程师 钱庄 撤军 招商募股 卫戍营 临时拨款 教育章程 兵工厂 乡团公约 公开讲演 号外 街头募捐 临时约法 侨界联络 护国运动";
  const names = [...new Set([starter, cities, common].join(" ").split(" "))];
  if (counts.length !== names.length) return;
  return Object.fromEntries(names.map((c, i) => [c, counts[i]]));
}
