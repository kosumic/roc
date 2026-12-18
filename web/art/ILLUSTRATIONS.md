# 民国风云 · 卡牌插画

在[图鉴](../../index.html#album=东北王)里点按插画即可放大，传奇人物的历史照片会与插画一同显示。下方列出新增的 17 张图集和生成时使用的英文提示词。每组的通用提示词与对应图集的场景提示词按顺序拼接。图块和参考照片均按从左到右、从上到下的顺序排列。其他图集见[派系与城市等插画](PROMPTS.md)。

## 影像与来源

44 幅传奇人物插画由内置 imagegen 参考同名历史照片绘制，30 幅事件、单位、设施和组织插画及两幅派系代表像由同一工具根据文字创作。人物的神情、动作、环境、服装与色彩含有艺术演绎。历史引文和史实另见每张牌的「出处」。插画保存为 WebP，牌名、称号、费用和牌框单独排印。

[传奇人物目录](../../docs/legends.md)列出原件链接、称号依据及预组。徐树铮插画参考 Georges Chevalier 于 1925 年拍摄的[徐树铮像](https://commons.wikimedia.org/wiki/File:1925_Xu_Shuzheng.jpg)，藏于 Musée départemental Albert-Kahn，按 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) 使用。插画重绘了人物和环境。原照另存于 [xu.jpg](xu.jpg)。

## 版式参考

- 参考[万智牌扩画设计](https://magic.wizards.com/en/news/making-magic/project-booster-fun-2019-07-20)与[多明纳里亚的牌框调整](https://magic.wizards.com/en/news/announcements/dominaria-frame-template-and-rules-changes-2018-03-21)，让插画延伸至牌面边缘，以细线区分技能和史料。页脚只占正文所需的行高，余下空间归插画。
- 参考[三国杀的卡牌要素](https://gltjk.com/sanguosha/rules/glossary/cardinfo.html)，用朱红竖签标示传奇称号。牌框和配色也参考了[上海大学博物馆的月份牌](https://museum.shu.edu.cn/info/1077/1665.htm)和[中国银行的民国纸币资料](https://www.boc.cn/aboutboc/ab4/200812/t20081205_18213.html)。[框线](keyline.svg)、[数值牌](crest.svg)和[纸纹](fibres.svg)均为单独绘制的 SVG。
- 牌名取自 [Ma Shan Zheng](https://fonts.google.com/specimen/Ma+Shan+Zheng) 的本地字体子集，版权及许可见 [OFL.txt](../fonts/OFL.txt)。黄绍竑的「竑」另用霞鹜文楷的[单字子集](../fonts/wenkai.woff2)，附 [SIL OFL 1.1 许可](../fonts/OFL-WenKai.txt)。技能、费用和史料保留常规字体。

## 传奇人物

通用提示词

```text
Use case: historical-scene. Create ONE square 2x2 game texture atlas for an original Chinese history card game, FOUR precisely equal square illustrations edge to edge, boundaries exactly on the middle axes. Full bleed art only. NO borders, whitespace, lettering, calligraphy, typographic marks, frames, captions, icons, grids or watermarks. Each quadrant will be used separately at 420px.
Reference inputs 1,2,3,4 correspond strictly to top left, top right, bottom left, bottom right. Use them ONLY to keep individual age, physiognomy, facial features, hairstyle, period clothing accurate. Reimagine the stiff old photos into vivid individual PAINTINGS with an environment and a sense of narrative movement, no photo texture. Each subject seen from chest up occupies 65% of tile height, eyes very clear around x54% y40% of that quadrant. Leave breathing room above headgear. Keep key details away from bottom and left 15%. Vary gesture and angle among sitters.
Art direction: virtuoso Chinese historical narrative illustration. Early Republican China 1911–1940s. Bold graphic silhouettes and calligraphic ink contours, tactile opaque gouache with loose sweeping dry-brush edges and energetic splashes of ink and a few specks of gold dust on textured paper. Elegant interplay of meticulous, intimately expressive realistic painted faces and abstract, highly designed strokes in fabric, smoke and landscape. Vivid mineral pigments, luminous rim light, strong atmospheric perspective and a powerful diagonal in each composition. Distinct evocative colour script per scene. Sophisticated, dignified, grounded. Avoid generic fantasy, anime, 3D, photographic realism, flat sepia, overdone grunge, modern objects. No duplicated faces. No fantasy armor, no magical effects. No flags with symbols.
```

### [beacons.webp](beacons.webp)

[张作霖](zhang.jpg) · [陈济棠](chen.jpg) · [孙文](sun.jpg) · [张謇](jian.jpg)

```text
TOP LEFT 1 Zhang Zuolin, Northeast. Cool, unreadable clean-shaven marshal with powerful cheekbones and narrow eyes, turned slightly right, dark midnight-blue early Beiyang ceremonial coat with gold epaulettes, red sash, huge windswept black fur collar and the distinctive peaked cap with white plume of the reference. Blowing snow, amber furnace in a rail yard and black steam locomotive, distant rows of guards. Cobalt and glacial turquoise, scarlet streak and gold.
TOP RIGHT 2 Chen Jitang, the South. Clean-shaven young man with very distinctive high cheekbones, crisp olive-green high-collared uniform and peaked cap like reference. Looking left across the sunlit Pearl River from a Guangzhou balcony. Fiery vermilion kapok blossoms reach in, traditional junks with orange sails and pale arcade shop houses reflected on deep jade water. Vibrant malachite green, salmon, ochre.
BOTTOM LEFT 3 Sun Yat-sen. Likeness of the older thinker, swept-back short hair, trim grey moustache, navy Chinese tunic. Seen slightly from below in three-quarter view, looking up into the light speaking before a gathering, raised open hand at side, golden mist, silhouettes and abstract vermilion cloth sweeping across the sky like a decisive brushstroke. Deep Chinese red and rich ivory.
BOTTOM RIGHT 4 Zhang Jian. Elderly scholar and industrialist, balding crown, wispy long black-grey goatee and moustache, dark teal silk mandarin robe. Thoughtful, turned to left in a warmly lit silk-and-cotton mill, wooden bobbins turning, white cotton flowers and a red brick chimney silhouetted in ochre sunlight. Deep indigo, warm honey gold and white.
```

### [frontier.webp](frontier.webp)

[阎锡山](xishan.jpg) · [白崇禧](chongxi.jpg) · [韩复榘](fuju.jpg) · [龙云](longyun.jpg)

```text
TOP LEFT 1 Yan Xishan / Taiyuan: distinguished senior officer with a dense slanting moustache and small triangular patch of hair under the lip. Heavy-lidded, shrewd, turned slightly left, pale peaked hat as photo, khaki-grey 1920s uniform with ornate medals. He surveys a steel foundry in the Taiyuan arsenal, molten sparks swirling up, lit orange bronze against smoke-blue massive gears and industrial roof trusses.
TOP RIGHT 2 Bai Chongxi / Guangxi: sharp-faced clean-shaven young tactician in a fitted light khaki uniform and peaked officer's cap with brown leather belt across his chest, mirroring the photo. Looking to right over the rim of a field map, brass binoculars around neck, with a dramatic panorama of limestone towers and a bend of the Li river in silver mist in the distance. Splashy verdigris, pale gold and soft green-white.
BOTTOM LEFT 3 Han Fuju / Shandong: broad-shouldered robust man with closely shaved head, small thin wide moustache, simple Chinese grey-blue field tunic and brown leather cross strap, arms folded, stubborn expression, side-on with gaze over his shoulder. Autumn gust blows red leaves across a pale ochre sky above the traditional city walls of Jinan, a few tiny silhouetted guards. Heather blue, deep rust and straw gold.
BOTTOM RIGHT 4 Long Yun / Yunnan: older man, almost bald, broad cheekbones, solemn deep-set eyes behind round smoked glasses, dark blue formal military tunic with embroidered gold collar, gold epaulettes, pale diagonal sash, the exact man of the photo without a hat. Looks left over his shoulder towards the dramatic winding road carved into a mountainside, tiny convoy of vintage trucks in the distance as light breaks through rain over layers of receding jade mountains. Lush green and violet mountain shadows contrasted with pools of gold sunlight.
```

### [command.webp](command.webp)

[戴笠](daili.jpg) · [段祺瑞](duan.jpg) · [孙传芳](chuanfang.jpg) · [蒋介石](chiang.jpg)

```text
TOP LEFT 1 Dai Li, late 1930s intelligence office. A very distinct young clean-shaven man in a grey-blue field officer cap with white rosette, khaki tunic. Half in shadow, quick sidelong glance to his right, leaning over an old black telephone receiver held to his ear, an analog radio set and glowing valves, urban rooftops through rain streaked windows and light through venetian blinds. Cinematic espionage noir, inky indigo, jade and tiny orange lights.
TOP RIGHT 2 Duan Qirui, cabinet. Balding, slim Chinese statesman and general with a sombre long face, lightly graying thin moustache, looking down to left, greatly decorated pale dress uniform with broad bronze epaulettes and diagonal sash like the picture. Sitting in an imposing carved wooden chair at an early parliamentary session with a beam of golden light through large high windows, distant crowd of blurred delegates in dark suits. High contrast ivory against deep oxblood and burnished brown.
BOTTOM LEFT 3 Sun Chuanfang. Bald hatless middle aged man with distinctive heavy dark brows, squint, angular jaws and thin dark drooping moustache just like the photo. Imposing slate blue high-buttoned military overcoat, turned back to the viewer on a 1920s steamship bridge at sunset with diagonal rigging, Yangtze naval flotilla in distant silhouette, energetic water splashes. Vermilion, fiery golden peach and deep sapphire.
BOTTOM RIGHT 4 young Chiang Kai-shek at Whampoa, 1924. The young, thin clean shaven Chinese officer, early-style grey peaked marching cap and a dark early Whampoa field tunic with diagonal leather strap exactly as photo. A hand behind his back, sharp, upright profile facing left. Outdoors inspecting ranks of cadets in pale khaki standing at attention in a courtyard, white two storey traditional Chinese academy, wind catching pale red cloth and vivid green banyan leaves. Mineral teal, khaki and warm sunlight.
```

### [academy.webp](academy.webp)

[蔡元培](cai.jpg) · [胡适](hu.jpg) · [林徽因](lin.jpg) · [梁启超](liang.jpg)

```text
TOP LEFT 1 Cai Yuanpei. The distinguished older scholar with oval wire spectacles, thin moustache and long narrow wispy pointed goatee, swept-back short dark hair. Wearing a flowing charcoal changshan with high collar. He walks out with books under his arm, autumn ginkgo leaves swirling in front of the brick-red Peking University Red Building, students in soft distance. A tranquil knowing look. Dramatic bands of red brick and gold foliage, blue ink robe.
TOP RIGHT 2 Hu Shih. Straight narrow round spectacles and neat short combed-back dark hair as in photo, smooth shaven Chinese professor in charcoal western wool suit and burgundy tie. Lively gesture with a fountain pen raised high in his right hand while giving a talk beside a stenciled dark green blackboard in a wood-paneled university library, glowing slates of sunlight from a side window. Ink blue, glossy jade, brown and warm ivory.
BOTTOM LEFT 3 Lin Huiyin, the young adult woman architect, precise likeness important, bright almond eyes and black side-swept hair in neat period bun. Three-quarter view, looks up inquisitively at a beautifully complex sweeping wooden temple eave while measuring it, with architectural drawings rolled under one arm and a pencil. High-collared ivory blouse with subtle pale-jade embroidery and blue piping. Rows of ancient painted wooden Chinese bracket sets, tall vermilion pillars receding diagonally, gnarled pine tree, golden light through branches, faded teal and vivid red. Dignified, intellectually engaged, no glamour retouching.
BOTTOM RIGHT 4 Liang Qichao, young reformer. A high forehead, dark cropped receding hair, very distinct arched brows and angular clean-shaven face with an intent expression. A subtly patterned deep indigo high-collared silk gown. He looks up from examining a sheet in a newspaper print shop, an old press wheel and a cascade of loose cream papers flowing past, no legible text. Striking midnight blue, gold and vivid coral ink notes.
```

### [republic.webp](republic.webp)

[黄兴](huang.jpg) · [宋教仁](song.jpg) · [胡汉民](hanmin.jpg) · [汪精卫](jingwei.jpg)

```text
TOP LEFT 1 Huang Xing. Stocky, in early middle age with parted dark hair, small dark moustache and trimmed short beard matching reference. In a dark Western coat, vest and starched shirt, turning into the wind on a Guangzhou street in 1911. Silhouettes of a crowd facing a fortified gate in smoke and streaming red fabric at daybreak. Dark prussian blue, gold, vermilion. A resolute but weary gaze.
TOP RIGHT 2 Song Jiaoren. The young legislator, very distinctive broad jaw, high cheekbones, thin moustache curving at the ends and glossy parted hair, slim formal black tailored suit, white stand collar and small tie. Looking up to the right while holding travel papers in a rain-darkened 1913 Shanghai train station, a round clock, wrought iron canopy, dark steam engine and hazy amber lights behind him. Evocative emerald atmospheric shadows, pale warm fog.
BOTTOM LEFT 3 Hu Hanmin. Tidy middle-aged man with distinctive round wire glasses, slick center-parted hair, fine moustache, long white high-collar changshan. Sitting in a southern Chinese study by an open carved window with a calligraphy brush paused over a document, green bamboo and diagonal shadow. Soft celadon, warm copper and ivory, contemplative.
BOTTOM RIGHT 4 Wang Jingwei / Guangzhou 1925. The serious, clean-shaven statesman in a light grey western suit and tie, smooth side-parted dark wavy hair brushed back, exactly like the photograph. Restrained introspective face, looking to his left, at vintage microphones in a big 1920s council hall, dark red drapery high up, empty seats, dust suspended in cool daylight. Shadow cuts across his jacket. Ink black, subdued burgundy, cool grey. Neutral historical image without slogans.
```

### [northern.webp](northern.webp)

[吴佩孚](wu.jpg) · [曹锟](cao.jpg) · [张宗昌](zongchang.jpg) · [徐树铮](xu.jpg)

```text
TOP LEFT 1 Wu Peifu. The slim marshal with closely shaved head, almond eyes and black moustache with wispy ends as pictured; exact features. Dark slate blue richly decorated high-collared Beiyang uniform with a pale sash, no hat. He watches a line of distant trains and soldiers crossing a steel railway bridge in the light of dawn, turning deliberately to the left, hand holding field glasses. Fine rain swept across peacock blue mountains, scarlet glints on the distant trains.
TOP RIGHT 2 Cao Kun, the round-faced man with thick handlebar moustache in reference 2, the tall white plume of his ornate gold-banded peaked cap catching window light. Heavy ivory ceremonial uniform with many medals, deep crimson sash. Glancing to right as a shadowed suited delegate offers a sealed cream envelope near the bottom of the scene, intricate warm brass chandeliers and a crowd of well dressed men in an opulent dark red political hall. Gilt and wine red.
BOTTOM LEFT 3 Zhang Zongchang. A very burly young-middle-aged Chinese general with close-cropped dark buzzed hair, heavy face, a bit of moustache, strong jaw. Cream parade uniform, gold fringed epaulettes, red diagonal sash and chest stars like image 3, hatless. Seen from below over his shoulder, a wild and defiant expression looking into a gust of sweeping autumn dust, silhouettes of hastily assembled horsemen with pennants behind in Shandong plains, broken rhythm of diagonal marks. Saturated burnt orange, cream, black and blue shadows.
BOTTOM RIGHT 4 Xu Shuzheng. Slim young general with a soft round clean-shaven face and a steady sidelong gaze, wearing a dark early 20th-century military uniform with a mustard yellow collar, insignia, gleaming brass buttons and distinctive gold banded cap, follow photograph four. One white glove at the hilt of his sheathed dress sword, tail of a long dark overcoat in the wind. Bleak blue distant steppe with white yurts and horses, sun cutting through silver clouds, ice blue shadows, black, yellow ochre.
```

### [assembly.webp](assembly.webp)

[袁世凯](yuan.jpg) · [黎元洪](yuanhong.jpg) · [徐世昌](shichang.jpg) · [冯国璋](guozhang.jpg)

```text
TOP LEFT 1 Yuan Shikai, distinctive stocky older man of the photograph, a white-grey horseshoe moustache with a small patch under his lower lip, broad round head, the black round brimless official hat, navy coat with subtly embroidered gold stand collar, golden braids on shoulders. Uneasy direct gaze, hands hidden below frame. Backlit by rich crimson court pillars, intricate golden roofs and storm clouds over distant Beijing. Iron blue, cinnabar and lustrous muted gold.
TOP RIGHT 2 Li Yuanhong, plump, broad cheeked and slightly drooping eyes with large bushy outward moustache, wide flat navy peaked military cap and dark plain tunic with silver-gold rope looping on right shoulder, white gloves. One arm on a railing, glancing to his right across the Yangtze at Wuchang, distant gunboats, a red brick Western style government building at the waterfront, a fiery coral sunset illuminating smoky silver water. Deep petrol teal and salmon.
BOTTOM LEFT 3 Xu Shichang, older, high forehead and brushed-back short grey hair, thin sparse grey moustache and small patch under lower lip. Pensive and cultured in dark western frock coat, ivory waistcoat, small medal like reference 3. Sitting by a half unrolled monochrome Chinese landscape painting, brushes in a celadon pot near his sleeve. A snowy pine branch outside the high Chinese latticed window, a few red plum blossoms. Silver, pine-green and dark plum.
BOTTOM RIGHT 4 Feng Guozhang, distinctive older Chinese general with grizzled narrow short beard and drooping salt-and-pepper moustache, dark peaked cap with a pale yellow band, grey-blue double-breasted wool overcoat with dark wide fur collar, striped high inner collar and chest cord directly from reference. He turns to left toward the viewer on the steps of a Beiyang mansion. Autumn wind, crisscrossing diagonal sweeps of ochre ginkgo leaves, marching soldiers reflected in wet steps. Warm sun and cool graphite shadows.
```

### [palace.webp](palace.webp)

[张勋](zhangxun.jpg) · [溥仪](puyi.png) · [康有为](kang.jpg) · [冯玉祥](yuxiang.jpg)

```text
TOP LEFT 1 Zhang Xun. The powerful older man pictured, black mandarin melon cap with tiny top knot, heavy eyebrows, drooping black horseshoe moustache, broad face, long dark braid falling back along one shoulder. Looking askance over a shoulder in dark indigo silk jacket with pale piping and frog closures. Planted on the steps of a Beijing imperial gate in 1917, a line of uniformed men at distance below, golden fabric banners catching wind. Stormy navy, bold imperial yellow, red lacquer.
TOP RIGHT 2 Puyi as a young adult in the late twenties as pictured. Very thin, almost shaved short hair and round wire eyeglasses with slightly tinted lenses, large eyes behind. In a tailored light tan double-breasted suit and tie, one hand lightly holding a long closed umbrella like a cane next to an ornate window. Serious and solitary. Beyond the glass a hazy reflection of distant tiled palace rooftops in the snow. Soft Prussian blue and winter greens with small touches of antique gold.
BOTTOM LEFT 3 Kang Youwei. Wearing his small round black cap and a loose dark blue silk scholar's robe with white cuffs as pictured. Distinctive broad forehead and full greying moustache drooping at either side. Brimming with ideas, leaning forward with folded letters in a seaside study, shelves of thread-bound books, luminous turquoise sea and red-tiled rooftops of Qingdao in the distance through an open window. Gale blowing a few papers up. Ochre, jade and indigo.
BOTTOM RIGHT 4 Feng Yuxiang. The large broad-shouldered middle-aged Chinese man with distinctive full face and strong nose, clean shaven, simple loose pale blue-grey marching tunic and soft cloth visored cap with side flaps, double crossed leather straps, exactly as in image 4. Striding forward in wind at the head of a distant column of cavalry on the ochre hills of northwestern China in late afternoon light. A slanting band of streaming dust with backlit grasses and clouds. Azure, glowing wheat, slate and rusty reds.
```

### [southern.webp](southern.webp)

[陈炯明](jiongming.jpg) · [陆荣廷](lu.jpg) · [莫荣新](mo.jpg) · [唐继尧](tang.jpg)

```text
TOP LEFT 1 Chen Jiongming. Clean featured, wide brow, short dark hair with a widow's peak, the gentle grey-black moustache with downwards fine ends, no beard. A serious look out of frame, dark Chinese high-collar tunic with slim pale piping, a map rolled up under the arm, on a traditional verandah above a great bend of the East River, terraced villages and distant boats, a glimmer of dawn in storm clouds, malachite green hills and deep plum shadows.
TOP RIGHT 2 Lu Rongting. The regional leader with high-arched eyebrows and handlebar moustache with a thin short chin beard, very distinctive tall pale plumed peaked dress hat, ivory parade coat, fringe epaulettes, scarlet sash as in the second image. Looking to the left, reins at side, a dark horse visible in soft focus beside him. Massive karst pinnacles of Guangxi against a bold tangerine evening sunset. Amber gold, ivory and ink blue.
BOTTOM LEFT 3 Mo Rongxin. Older general with narrowed eyes, wide nose with a grey drooping moustache ending in long strands. Wearing a plain khaki high-collar uniform and dark cap with bright gold band like reference 3, wearing a white glove and holding the shiny hilt of a ceremonial sword. In deep shadow next to a wet red arcade column surveying a rainy Canton waterfront with steamships and red tiled European trading houses, rich teal rain, gold reflections, cinnabar pillars, humid leaves.
BOTTOM RIGHT 4 Tang Jiyao. Young stern clean-shaven Chinese officer with thick dark eyebrows, round cheeks, completely shaved smooth head, shoulder cord, ornate medals pinned to his dress uniform in deep navy-blue, facing three-quarters left like reference. Part of a rugged mountain camp with distant infantry climbing through pine woods, galloping horses, wind blowing the edge of his dark cape. Golden light breaking over a silver high lake in the Yunnan mountains. Deep pine green and pale luminous blue against violet.
```

### [passage.webp](passage.webp)

[宋子文](ziwen.jpg) · [李宗仁](zongren.jpg) · [蔡锷](caie.jpg) · [陈廉伯](lianbo.png)

```text
TOP LEFT 1 T. V. Soong / Song Ziwen. The rounded clean-shaven younger face, small round black spectacles, neatly slicked back short hair, charcoal three-piece western suit and deep red silk necktie of the photograph. Slightly turned, pen in hand over a ledger, lit by the luminous green glass shade of a Chinese banker's lamp. Evening, fluted classical columns and the old Shanghai Bund behind arc windows in a sharply receding perspective. Malachite, copper accents, velvet blue.
TOP RIGHT 2 Li Zongren. Senior handsome Chinese officer, close-combed hair thinning at the temples, high forehead and square jaw, clean-shaven, the dark full dress uniform with gold fringed shoulders, braids, embroidered high collar, pieces of ribbon on chest exactly as shown. No cap. A determined three-quarter look to the right, white glove on sword hilt. Distant military ranks, grey tiled low roofs, river, and dramatic layers of mountain peaks break through after a storm, warm streaks of gold, turquoise and dark sapphire.
BOTTOM LEFT 3 Cai E. Younger lean Chinese officer, around 32, slim long expressive face with high cheekbones, strong jawline, smooth shaven and short side-parted brushed hair like photo. Serious distant look to left, in a plain light grey high-buttoned tunic with brass buttons and dark cape catching the wind, hatless. Carrying field glasses, looking over streams of cavalry on a perilous ascending road in a spectacular misty green mountain pass in Yunnan, a streak of red sky glowing on the horizon. Cool shadows with coral, emerald and cream.
BOTTOM RIGHT 4 Chen Lianbo. Formal early 1920s Cantonese banker, perfectly slick side-parted short black hair, rounded cheeks and angular clean-shaven jaw, western grey pinstriped three-piece suit, white collar and silk necktie with diagonal stripes, pocket medal like reference 4. Looking sidewise over a dispatch in a mahogany counting house, beyond him a view through wooden shutters of a bustling Guangzhou mercantile waterfront, steamships, stacked crates and distant figures on the quai. Bright cobalt shadows, streaks of coppery gold and sienna.
```

## 市井与时局

通用提示词

```text
Use case: historical-scene. For an original tabletop card game set in China in 1911-1929, paint ONE LANDSCAPE ratio 3:2 texture atlas of SIX precisely square illustrations in an edge-to-edge 3 COLUMNS by 2 ROWS grid. Boundaries at exactly 1/3 and 2/3 of width and 1/2 of height. Edge to edge coloured paintings with no borders, no gutters, no decorative frames. NO typography, legible letters, calligraphy, captions, seals, or signature. Each tile will be used separately, independently centered on a clear bold subject in the center, eye-level or dynamic diagonals. Fictional Chinese adults, believable individual faces, varied angle and distance, costumes and details faithful to the early Republic of China. Distinct luminous color script for each square.
Art direction: historically grounded, lavish painterly realism with richly textured strokes of opaque gouache, subtle ink edges, bright accents of mineral pigment. Strong brushwork, atmospheric perspective, cinematic rim light, tactile materials. Broad masses of tone and clear gesture, readable at thumbnail size. Beautifully drawn faces with life, avoid glossy 3D, generic fantasy, anime, photographs, modern technology. Keep any important action centered in the middle 60% of its square. Never carry the scenery from one square to the next. No recognizable public figures, no logos, no flags with symbols.
```

### [civic.webp](civic.webp)

上海商人 · 街头募捐 · 招商募股 · 学生 · 教育章程 · 乡团公约

```text
TOP LEFT: A Shanghai merchant. Confident, lean middle-aged Chinese import merchant in a camel overcoat over a three-piece navy suit, black fedora, moustache and gloved hand holding a leather briefcase, looking out at steamships and dockworkers beside the Bund in golden morning mist.
TOP CENTER: A fundraising drive. Adult Chinese university volunteer, bob cut, in indigo-blue blouse, catchlight across eyes, holding up a wide green bamboo donation cylinder, a businessman's hand dropping a silver coin through its slot. Sunlit plane trees and a crowd of passing pedestrians along a Shanghai avenue, warm greens and ivory.
TOP RIGHT: Raising capital for a cotton mill. Action close-up of hands turning beautiful antique engraved turquoise stock certificates with fine line borders and red stamps, abacus and silver dollars on a rosewood desk with fluffy cotton bolls. Through a window the golden skyline of a cotton mill with smoking chimneys. Focus on the certificates, only abstract marks instead of letters.
BOTTOM LEFT: A young adult male Chinese university student in a dark high-collared gown, round glasses, tousled hair, absorbed in reading narrow thread-bound books by a magnolia tree, red library building of Beijing in bright afternoon dappled light. Cream, ultramarine and green.
BOTTOM CENTER: Education reform. A female Chinese teacher with pinned hair and a white Chinese high-collar blouse in an airy 1920s classroom at the blackboard, hand holding a wooden ruler pointing at simple geometry chalk lines, wooden desks and an antique terrestrial globe foreground. Crisp slate green, rich teal, pale gold side lighting.
BOTTOM RIGHT: Village pact. Elderly Chinese villager with silvery wispy beard in brown skullcap and a dark robe affixing a stone stamp to a long unrolled scroll with a red seal paste pad, with two younger men in pale work clothes looking on under the eaves of a carved ancestral hall. Early sun through courtyard, mountains and terraces beyond. Rich burnt sienna and honey gold.
```

### [oaths.webp](oaths.webp)

严明军纪 · 全民动员 · 护国运动 · 东三省督军署 · 侦骑 · 学员

```text
TOP LEFT: Army discipline, restraint. Snow falls in a dark blue alley of traditional Chinese brick houses. Three adult soldiers in heavy dark military coats with peaked caps bivouac outside a closed wooden door, covered in snow, one standing keeping watch and two sleeping at his side. A small round glowing amber paper lantern and icicles under the eaves. A mood of quiet resolve.
TOP CENTER: Popular mobilization. On a vermilion lit morning, a crowd of adult workers, farmers, men and women in indigo shirts, merchants in long robes, marching to volunteer together up a bustling southern Chinese avenue, a large plain orange pennant in the wind and a young Chinese adult beating a round red drum at the center. Diagonal thrust and broad optimistic light.
TOP RIGHT: National protection movement in 1915 Yunnan. An officer with a short moustache in a grey officers cap and a dark high-collared tunic reads a large proclamation aloud to a crowd of townsfolk and troops from the stone steps in front of the arcaded wall of a golden yellow military academy. Cream paper with its back toward the viewer, no visible text. Bright sky, overhead bough of green tree.
BOTTOM LEFT: Military headquarters of Fengtian. A striking detailed architectural illustration in blue hour snow, the grand dark grey brick three-story European stone Marshall's mansion with a central projecting five-arch loggia, rooftop balustrade, entrance portico, warm lit windows, two small soldiers on guard at the bottom of its stairs, 1920s black motorcar. Glistening reflections, ink blue with gold lights. Architecture as central subject.
BOTTOM CENTER: Lone cavalry scout in 1920s Chinese blue-grey uniform with peaked cap on a tall dark bay horse silhouetted left-facing against the coral horizon. Raising field glasses to his eyes on a windy grassland ridge, tall billowing grass. Dust, streaks of long clouds. Horse and rider clearly visible, quiet watchfulness with a powerful silhouette.
BOTTOM RIGHT: One young adult Chinese army cadet in crisp khaki-grey uniform and a simple visored cap, books under one arm giving a precise salute to his brow, turned in three quarters. Rows of more adult cadets in the distance along the ochre arches of Yunnan Military Academy on a radiant, clear sky morning. Olive, warm tan, sky blue.
```

## 部队与守军

通用提示词

```text
Use case: historical-scene. For an original tabletop card game set in China in 1911-1929, paint ONE SQUARE texture atlas of FOUR square illustrations in an edge-to-edge grid of 2 columns by 2 rows with boundaries at the exact middle axes. Edge to edge coloured paintings with no borders, no gutters, no decorative frames. NO typography, legible letters, calligraphy, captions, seals, or signature. Each tile will be used separately, independently centered on a clear bold subject in the center, eye-level or dynamic diagonals. Fictional Chinese adults, believable individual faces, varied angle and distance, costumes and details faithful to the early Republic of China. Distinct luminous color script for each square.
Art direction: historically grounded, lavish painterly realism with richly textured strokes of opaque gouache, subtle ink edges, bright accents of mineral pigment. Strong brushwork, atmospheric perspective, cinematic rim light, tactile materials. Broad masses of tone and clear gesture, readable at thumbnail size. Beautifully drawn faces with life, avoid glossy 3D, generic fantasy, anime, photographs, modern technology. Keep any important action centered in the middle 60% of its square. Never carry the scenery from one square to the next. No recognizable public figures, no logos, no flags with symbols.
```

### [patrol.webp](patrol.webp)

民兵 · 护商队 · 民团 · 警卫

```text
TOP LEFT: One young Chinese adult volunteer militiaman, white cloth headband, blue rough cotton jacket, maroon sash, about to climb onto his rugged little pony; he grips the saddle at a dusty village gate, an older family member seen waving to him from behind. Wild diagonal swath of autumn grasses, hazy dawn, ochre and cobalt.
TOP RIGHT: Merchants' guards. Two men in 1920s Canton merchant militia attire, peaked dark grey uniform caps, navy-blue short tunics with white armbands and rifles slung, carefully escorting a shipment of wooden crates and silk bales under a colonnade near the busy Guangzhou waterfront; foreground man with neatly trimmed moustache glancing behind him. Distinctive red kapok branch, warm cream arcades, turquoise shadows.
BOTTOM LEFT: Village defense group on night patrol, rural China. Two weathered adult villagers in coarse brown robes and conical bamboo rain hats standing on a stone wall overlooking a village at night. One holding up a flickering tangerine paper lantern, the other with a bamboo pike. Their warm illuminated faces contrasting with cool ultramarine rooftops and a crescent moon.
BOTTOM RIGHT: A single poised, clean-shaven adult parliamentary sentry at attention by a gate and an ornate white stone lion near the Republican-era national assembly. In a tailored dark navy high-buttoned officer's uniform with gold trim, white leather belt and white gloves, dark high visored cap and brown polished wood-stock rifle held upright. Grey stone steps, deep red carved doors, a beam of warm sunlight. Clear dignified 3/4 profile.
```

### [columns.webp](columns.webp)

护国军 · 革命军 · 卫戍营 · 新编旅

```text
TOP LEFT: National Protection Army in Yunnan 1915. A determined officer in a pale khaki peaked field cap with brass disk and brown greatcoat signals the way up a mountain road with an open hand. A column of troops and packhorses with banners on a rocky mountain trail through pine trees climbing steeply behind him. Spectacular jade peaks lose themselves in silver clouds, ribbons of warm sunlight across dark green mountains. Strong layering and sense of scale.
TOP RIGHT: Revolutionary soldiers, southern China in the 1920s. Dramatic slightly low-angle close up of a young adult Chinese army bugler in a light blue-grey peaked summer cap, matching field tunic, leather strap, blowing a golden brass bugle with deep red cord. Billowing plain vermilion cloth and troops in the morning haze. Fierce ochre, cerulean and vermilion.
BOTTOM LEFT: Garrison on the ancient Beijing city walls. A soldier in blue-black heavy wool overcoat and dark flat peaked cap resting with a wood-stock rifle beside him, prominently lit by amber brazier glow, another sentry walking away on the crenellations. Ice-blue winter evening with snowflakes blowing diagonally. Moonlit Chinese gate tower in the distance through mist.
BOTTOM RIGHT: Newly reorganized brigade, winter Manchuria. A long rank of uniformed 1920s Fengtian infantry in dark blue tunics with fur collars and brown double leather bandoliers, arranged in a strong diagonal, standing at disciplined attention with long period rifles over shoulders, matching tall fur hats with no symbols. One windswept young veteran seen in sharp side profile in the foreground, the rest recede toward distant brick parade grounds below a gold and pale coral sky. Dark umber, glowing pink clouds and flecks of cold reflected sunlight.
```

## 两广

两张派系代表像均为虚构人物。以下三组提示词分别独立使用，图块顺序从左到右、从上到下。历史照片的来源和人物称号见[传奇人物目录](../../docs/legends.md)。

### [yue.webp](yue.webp)

图块依次为救粤军代表、邓铿、广州市政厅、粤军第一师、海珠桥、粤军回师。人物参考[邓铿](deng.jpg)的历史照片。

```text
Use case: historical-scene. Paint a new LANDSCAPE 3:2 game texture atlas for an original historical tabletop card game, early Republic of China, Guangdong province. EXACTLY SIX precisely square illustrations in a grid, 3 COLUMNS by 2 ROWS, each full bleed, boundaries exactly 1/3, 2/3 width and 1/2 height, edge-to-edge NO gutters NO borders or frames. Each tile will be used separately, keep subjects distinct and central to their own tile. No lettering, symbols, logos, legible text, badges with text, flags, captions, seals, signatures, typography, calligraphy, or watermarks.
Art direction: Chinese narrative historical painting, luminous deeply saturated mineral gouache, subtle ink edges, dark confident silhouettes and lively dry brush that catches gold sunlight, crisp and exquisitely rendered human faces, atmospheric depth, bold diagonals. Exuberant subtropical Lingnan, 1918–1933. Credible proportions of individual adult Cantonese characters, vivid jade, tobacco gold, indigo, lacquer red, ivory accents; dramatically DIFFERENT colour and composition per scene. No modern architecture, fantasy, anime, plastic 3D, grunge or photographs. The one supplied photo guides the physiognomy, uniform and cap of the young officer in the TOP MIDDLE illustration only. All other people fictional.
TOP LEFT: Emblematic close portrait of a fictional middle-aged clean-shaven Chinese civic planner in an ivory high-collared Zhongshan suit and small round wire spectacles, hair combed back, looking towards the sunlit harbor from a Guangzhou arcade. Confident visionary eyes, city plans rolled under one arm. Rich red kapok blooms above his right shoulder, jade green water, cream Cantonese qilou arcades in the sun. Strongly lit face at center, looking three-quarter right, no hat. Keep details away from bottom for cropping.
TOP MIDDLE: Deng Keng, a young army commander circa 1921, close chest-up portrait. Look closely at the supplied historical photo to paint the same young officer, broad cheeks, very faint moustache, dark alert eyes, peaked cap with ivory band, clean light gray tropical military tunic with narrow gold edged stand collar. Set against hazy indigo mountain layers and warm light at dawn on a camp of canvas tents and troops. Pale flame of rim light on his shoulders. Head and cap entirely within frame, his eyes at center x 53% y 40%. No captions.
TOP RIGHT: Guangzhou municipal administration inside a lofty open arcade, view over a rolled engineering drawing of a new boulevard spread over a teak desk with a brass compass in the foreground, a Chinese surveyor in rolled-up white sleeves and vest pointing out the emerging tree-lined avenue of cream arcaded shop houses beyond, a few rickshaws. Dramatic sunbeams across geometric shadows. Ochre gold and green.
BOTTOM LEFT: Guangdong First Division, disciplined adult infantry in pale green-grey cotton uniforms and peaked caps drilling with period bolt-action rifles at shoulder, diagonal row of differently posed faces, close-up of the leading infantryman marching across a field, behind him silhouettes of palms in morning mist. Striking turquoise sky, white clouds, warm olive shadows. Clear silhouette, no slogans.
BOTTOM MIDDLE: Haizhu bridge, Guangzhou, 1933. A single majestic iron through-truss bridge on masonry piers crossing the Pearl River from lower left to upper right. Gracefully bowed top chords, detailed crisscross lattice of dark steel, its roadway close to the water, a lone wooden junk with ochre sails approaching with rippling reflections at golden sunset. Shop houses on the bank beyond. Dominant orange sky, lapis blue water. No cable towers, no suspension wires, no modern skyline.
BOTTOM RIGHT: Guangdong troops returning from Fujian, 1920. Epic wide landscape of winding army columns with two mounted officers seen from behind riding down a mountain pass toward a glowing distant walled Cantonese town in a valley, tropical banana leaves, violet and red late monsoon thunderclouds broken by dramatic rays of light, orange campfires, rich red earth. Clear foreground silhouette of the back of a commander on a horse against the clouds, no banners.
```

### [iron.webp](iron.webp)

图块依次为李济深、张发奎、第四军、汀泗桥之战。人物参考[李济深](jishen.jpg)和[张发奎](fakui.jpg)的历史照片。

```text
Use case: historical scene. Create ONE square game texture atlas, 2 by 2 grid of FOUR distinct precisely equal square illustrations in landscape painting style edge to edge. Boundaries exactly at half of each axis. The four images will be displayed separately as original artwork in a card game about early Republican China. Full bleed. No white lines, grids, gutters, borders, lettering, numbers, logos, calligraphy, typography, writing, seals or watermarks. Keep key subjects in the middle 60% of each tile.
Art direction: masterly Chinese historical narrative illustration. Tactile opaque gouache with calligraphic ink contours on textured paper, dry brush edges and specks of gold mineral pigment. Striking cinema-quality natural rim light. Dramatic diagonals and richly designed strokes in landscape, uniforms and clouds, meticulous and expressive individual faces. No modern technology or buildings, fantasy, anime, photographic realism, 3D, flags or weapons from later eras. No repetition between panels.
TOP LEFT: only reference image 1 is Li Jishen, circa 1927. Reinterpret his old photo as a vivid portrait painting of this particular forty-something Chinese general with his wide cheekbones, short receding hair parted on the left, narrow lips, clean-shaven jaw. The same dark gray stand collar cotton tunic, rough tan leather diagonal Sam Browne strap, no hat. Seen from the chest up against the brightly lit turquoise water of the Pearl River, ochre sails and the tall windows of a Guangzhou command room in morning light, scarlet kapok flowers on a branch, a folded map at lower right. Subtle warm gold edge-light. Sturdy and thoughtful. Eyes centered around x 53% y 40%, leave space above head.
TOP RIGHT: only reference image 2 is Zhang Fakui in 1929. A lean, clean-shaven, younger Chinese man with high close-cropped hair, slim angular chin and very distinctive prominent ears just as reference. Determined, calm, looking toward a distant horizon seen from slightly below, wearing his light khaki fold-down military collar shirt with buttoned epaulettes and dark binoculars hanging at chest. No hat. Windswept escarpment at dusk, deep red-orange light and smoky manganese violet clouds behind him, diagonal silhouettes of infantry with period rifles far behind. Strongly modelled face centered on x 53% y 40%.
BOTTOM LEFT: Guangdong's Fourth Army infantry marching north in spring 1926. Bold low-angle view of a compact file of adult Chinese soldiers in cool blue-grey 1920s uniforms with matching peaked field caps hauling a small field gun on large wooden spoked wheels by thick ropes through knee-deep mud. One soldier in profile fills foreground and pulls at the rope. Gold and green storm light on distant rice terraces. An indomitable sense of teamwork and weight. Accurate anatomy. Fictional faces.
BOTTOM RIGHT: Tingsiqiao 1926, sweeping storm-blue nocturnal landscape of a small dark steel railway truss bridge across a river in central China surrounded by wooded hills. A bright signal flare bursting in the evening sky casts red reflected light on water and picks out the outline of an adult Chinese scouting party viewed from behind just above the near bank. Slashes of rain in the flare light. Low horizontal bridge a strong silhouette through the mist. No visible enemies, no gore, no modern electric wires or streetlights.
```

### [newgui.webp](newgui.webp)

图块依次为新桂系代表、黄绍竑、广西省政府、第七军、广西大学、龙潭之战。人物参考[黄绍竑](shaohong.jpg)的历史照片。

```text
Use case: historical-scene. Paint a new LANDSCAPE 3:2 game texture atlas for an original historical tabletop card game, 1920s Republican China, the New Guangxi clique. EXACTLY SIX precisely square illustrations 3 COLUMNS by 2 ROWS, each full bleed, boundaries exactly 1/3, 2/3 width and 1/2 height, edge-to-edge NO gutters NO borders or frames. Each tile is used separately, keep subjects central to their own tile, distinct and bold. No lettering, symbols, logos, legible text, insignia, flags, captions, seals, signatures, typography, calligraphy or watermarks.
Chinese narrative historical painting, luminous richly saturated mineral gouache, crisp ink edges, confident silhouettes and lively dry brush that catches gold sunlight, exquisitely rendered human faces, deep atmospheric perspective, bold diagonals. Dominant jade and blue limestone mountains with warm ochre-gold and copper accents, river mist. Period accurate 1920s southern Chinese clothes, military peaked caps, original characters. Each subject must be clearly legible at postage stamp size.
TOP LEFT: Bold half-portrait of a fictional young Guangxi Chinese field officer in blue gray uniform with a matching peaked cap silhouetted against brilliant golden light, holding heavy brass binoculars at chest height, eyes turned to left, against towering jade karst peaks in the rising sun.
TOP MIDDLE: Historical painted portrait Huang Shaohong, the ONLY tile using the attached historical photo, replicate his distinctive facial features, short cropped black hair, lips, nose, pose and direct gaze faithfully, black suit and tie, against dark jade map background lit with warm light on face. Portrait large enough to read, full head and shoulders.
TOP RIGHT: Guangxi provincial government. Three adult Chinese administrators in dark long gowns discussing a large hand-drawn provincial map on a wooden table in a Chinese administrative office, open windows overlooking a green river city and distant karst towers, warm streaming light.
BOTTOM LEFT: The Seventh Army. Dramatic low angle view of a marching column of Chinese soldiers in blue-grey peaked caps and cloth uniforms, leather belts, puttees, long wooden rifles over shoulders winding up a narrow path between towering jade karst cliffs. One soldier large in foreground. Golden dawn.
BOTTOM MIDDLE: Guangxi University in Wuzhou in 1928. Two adult Chinese scholars, a teacher in a long navy robe and his pupil in dark high-collared tunic, studying a scientific optical microscope at a wooden table under the arched verandah of a 1920s brick college, red tiled roof, warm sunlight, plants.
BOTTOM RIGHT: Battle of Longtan 1927. Panoramic dramatic defense on the southern bank of the Yangtze, fighting over a railway by the river, a steam train behind, small wooden ferries with skiffs below. One advancing blue-grey uniformed soldier in foreground, orange smoke billowing over the water reflects luminous golden sky. No blood, no gore.
Polished painterly six independent illustrations in a perfectly aligned 3 by 2 sheet.
```
