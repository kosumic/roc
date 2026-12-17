# 交火音效

两段音效与游戏一起打包。主对战和独立残局都使用 [同一套播放逻辑](../volley.js)，运行时不联网。以下录音均由作者按 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) 发布。

| 游戏内音效 | 原录音 | 处理 |
|---|---|---|
| [步枪](rifle.wav) | kurt 的 [Gunshots](https://opengameart.org/content/gunshots)，取自 `22 Magnum.wav` 和 `Black Powder.wav` | 取单发的起音和较低沉的回响分层混合，调整音高与动态，剪至约 0.44 秒 |
| [火炮](cannon.wav) | rubberduck 的 [25 CC0 bang / firework SFX](https://opengameart.org/content/25-cc0-bang-firework-sfx)，取自 `cannon_01.ogg`、`cannon_02.ogg`，另混入上列的 `Black Powder.wav` | 用烟火爆响做炮声的主体，叠加短促的起音，保留约 1.08 秒的低频余响 |

两个文件都是 24 kHz、16 位、单声道 PCM WAV。步枪和火炮是游戏中的音效分类。素材经过混音，不代表特定历史武器的原声。

打开[铁蹄演练](../../index.html#practice=铁蹄)，点「结算伤害」，能听到一支部队分伤时的单次枪声。打开[商会危局](../../demo.html)，保留默认进攻命令，宣告进攻后选「严明军纪 · 野战炮队」，能听到两声枪响接一声炮响。若放任炮队被撤回，这次交火就只剩两声枪响。
