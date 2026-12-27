# 战斗引擎代码索引（按武将 / 宝物 / 缘分聚合）

> 本索引由当前 `rust_sim/src/engine/` 源码自动扫描生成，用于快速核对任意武将、宝物或缘分在引擎中的全部实现位置。
> 架构：**纯内核零实体分支 + 三大 Behavior Trait 静态分发**——核心引擎（[`mod.rs`](./mod.rs) / [`effects.rs`](./effects.rs) / [`damage.rs`](./damage.rs) / [`phases.rs`](./phases.rs) / [`skills.rs`](./skills.rs)）零实体分支且零专属状态直读；
> - 79 名武将各自封装为 [`heroes/`](./heroes) 下的零大小结构体（`impl HeroBehavior`），经 [`heroes/mod.rs`](./heroes/mod.rs) `dispatch_hero!` 静态分发；
> - 111 件已实现宝物各自封装为 [`treasures/`](./treasures)（`active.rs` / `pursuit.rs` / `passive.rs`）下的零大小结构体（`impl TreasureBehavior`），经 [`treasures/mod.rs`](./treasures/mod.rs) `dispatch_treasure!` 与固定优先级钩子调度，零 `HeroId::` 依赖；
> - 51 条已实现缘分（含【魏之肱骨】）各自封装为 [`bonds.rs`](./bonds.rs) 下的零大小结构体（`impl BondBehavior`），经 `dispatch_bond!` 与固定优先级钩子调度，零 `HeroId::` 依赖。

---

## 一、79 名武将实现索引（按阵营分组）

### 魏国（[`heroes/wei.rs`](./heroes/wei.rs)）

| 武将 | 自带宝物 | sk1 / sk2 | 实现位置 |
|---|---|---|---|
| **典韦** (`DianWei`) | 逐虎戟 | 逐虎过涧 / 咒虎甲兵 | [wei.rs:198](./heroes/wei.rs#L198) |
| **司马懿** (`SiMaYi`) | 麈尾扇 | 指洛为誓 / 韬晦却辱 | [wei.rs:51](./heroes/wei.rs#L51) |
| **张辽** (`ZhangLiao`) | 沥泉枪 | 勇者得前 / 持麾若定 | [wei.rs:135](./heroes/wei.rs#L135) |
| **曹操** (`CaoCao`) | 青衿氅 | 横槊赋诗 / 奉天令臣 | [wei.rs:8](./heroes/wei.rs#L8) |
| **郭嘉** (`GuoJia`) | 游龙珏 | 十胜十败 / 遗计定辽 | [wei.rs:325](./heroes/wei.rs#L325) |
| **夏侯惇** (`XiaHouDun`) | 忠侯剑 | 拔矢啖睛 / 刚烈不屈 | [wei.rs:536](./heroes/wei.rs#L536) |
| **夏侯渊** (`XiaHouYuan`) | 虎步鹖冠 | 千里袭人 / 虎步关右 | [wei.rs:291](./heroes/wei.rs#L291) |
| **曹仁** (`CaoRen`) | 雁翅刀 | 福泽三军 | [wei.rs:569](./heroes/wei.rs#L569) |
| **荀彧** (`XunYu`) | 令君香囊 | 持正守节 / 机鉴先识 | [wei.rs:386](./heroes/wei.rs#L386) |
| **邓艾** (`DengAi`) | 济河论 | 积谷强兵 | [wei.rs:245](./heroes/wei.rs#L245) |
| **于禁** (`YuJin`) | 肃军刀 | 讨暴坚垒 | [wei.rs:434](./heroes/wei.rs#L434) |
| **张春华** (`ZhangChunHua`) | 九星笄 | 相夫教子 | [wei.rs:610](./heroes/wei.rs#L610) |
| **徐晃** (`XuHuang`) | 亚夫剑 | 橐弓戢戈 | [wei.rs:460](./heroes/wei.rs#L460) |
| **李典** (`LiDian`) | 愍侯剑 |  | [wei.rs:278](./heroes/wei.rs#L278) |
| **许褚** (`XuChu`) | 狼牙锤 | 倒拖蛮牛 / 虎痴咆哮 | [wei.rs:493](./heroes/wei.rs#L493) |
| **曹彰** (`CaoZhang`) | 朔风烈弓 |  | [wei.rs:682](./heroes/wei.rs#L682) |
| **曹洪** (`CaoHong`) | 赎龙盔 |  | [wei.rs:665](./heroes/wei.rs#L665) |
| **乐进** (`LeJin`) | 贯石枪 |  | [wei.rs:645](./heroes/wei.rs#L645) |
| **牛金** (`NiuJin`) | 断马刀 |  | [wei.rs:702](./heroes/wei.rs#L702) |
| **陈群** (`ChenQun`) | 魏律 |  | [wei.rs:719](./heroes/wei.rs#L719) |

### 蜀国（[`heroes/shu.rs`](./heroes/shu.rs)）

| 武将 | 自带宝物 | sk1 / sk2 | 实现位置 |
|---|---|---|---|
| **关羽** (`GuanYu`) | 忠义愤 | 一骑当千 / 单刀赴会 | [shu.rs:8](./heroes/shu.rs#L8) |
| **刘备** (`LiuBei`) | 蜀主剑 | 携民渡江 / 以德服人 | [shu.rs:46](./heroes/shu.rs#L46) |
| **诸葛亮** (`ZhuGeLiang`) | 卧龙铛 | 奇门遁甲 / 观星知命 | [shu.rs:103](./heroes/shu.rs#L103) |
| **马超** (`MaChao`) | 玉狮银盔 | 铁骑突袭 / 血战八方 | [shu.rs:157](./heroes/shu.rs#L157) |
| **关平** (`GuanPing`) | 关刀 |  | [shu.rs:648](./heroes/shu.rs#L648) |
| **庞统** (`PangTong`) | 昭烈袍 | 雏凤清声 / 西川三计 | [shu.rs:244](./heroes/shu.rs#L244) |
| **张飞** (`ZhangFei`) | 吞山铠 | 据水断桥 / 独退曹兵 | [shu.rs:276](./heroes/shu.rs#L276) |
| **法正** (`FaZheng`) | 蜀科 | 睹事知机 / 奇画策算 | [shu.rs:329](./heroes/shu.rs#L329) |
| **赵云** (`ZhaoYun`) | 明光铠 | 龙胆银枪 / 枪出如龙 | [shu.rs:383](./heroes/shu.rs#L383) |
| **黄忠** (`HuangZhong`) | 八宝麒麟弓 | 摧峰登难 / 百步穿杨 | [shu.rs:439](./heroes/shu.rs#L439) |
| **黄月英** (`HuangYueYing`) | 天工簪 | 冰心玉壶 / 机巧慧心 | [shu.rs:479](./heroes/shu.rs#L479) |
| **关银屏** (`GuanYinPing`) | 眉心坠 | 剑胆琴心 / 将门武继 | [shu.rs:595](./heroes/shu.rs#L595) |
| **陈到** (`ChenDao`) | 白毦兜鍪 | 因形用权 / 白毦先锋 | [shu.rs:533](./heroes/shu.rs#L533) |
| **马云禄** (`MaYunLu`) | 白狼绦 | 红妆武弁 / 蛾眉不让 | [shu.rs:556](./heroes/shu.rs#L556) |
| **马岱** (`MaDai`) | 厚格剑 |  | [shu.rs:672](./heroes/shu.rs#L672) |
| **张苞** (`ZhangBaoShu`) | 虎翼旗 |  | [shu.rs:695](./heroes/shu.rs#L695) |
| **孟达** (`MengDa`) | 环首剑 |  | [shu.rs:638](./heroes/shu.rs#L638) |
| **马良** (`MaLiang`) | 经纬卷 |  | [shu.rs:719](./heroes/shu.rs#L719) |
| **马谡** (`MaSu`) | 空节剑 |  | [shu.rs:736](./heroes/shu.rs#L736) |

### 吴国（[`heroes/wu.rs`](./heroes/wu.rs)）

| 武将 | 自带宝物 | sk1 / sk2 | 实现位置 |
|---|---|---|---|
| **吕蒙** (`LvMeng`) | 知止剑 | 吴下阿蒙 / 刮目相看 | [wu.rs:404](./heroes/wu.rs#L404) |
| **周泰** (`ZhouTai`) | 衔钢槊 | 不惜躯命 | [wu.rs:169](./heroes/wu.rs#L169) |
| **周瑜** (`ZhouYu`) | 赤霄笛 | 火舞横江 / 拒吞万军 | [wu.rs:110](./heroes/wu.rs#L110) |
| **孙权** (`SunQuan`) | 射虎珏 | 投鞭断流 / 孙刘之好 | [wu.rs:39](./heroes/wu.rs#L39) |
| **甘宁** (`GanNing`) | 缚蛟索 | 裹甲衔枚 / 言笑解惧 | [wu.rs:237](./heroes/wu.rs#L237) |
| **太史慈** (`TaiShiCi`) | 七尺具剑 | 猎挽天狼 / 神射破谋 | [wu.rs:455](./heroes/wu.rs#L455) |
| **孙坚** (`SunJian`) | 烈虎披风 | 吴室雄风 / 魂佑江东 | [wu.rs:8](./heroes/wu.rs#L8) |
| **孙尚香** (`SunShangXiang`) | 枭姬铃 | 明珠步障 / 凌云枭姬 | [wu.rs:496](./heroes/wu.rs#L496) |
| **孙策** (`SunCe`) | 赤锋剑 | 鹰扬虎视 / 神兵东驱 | [wu.rs:197](./heroes/wu.rs#L197) |
| **徐盛** (`XuSheng`) | 断江刀 |  | [wu.rs:687](./heroes/wu.rs#L687) |
| **鲁肃** (`LuSu`) | 榻上策 | 鸱视乌林 / 盟约同舟 | [wu.rs:286](./heroes/wu.rs#L286) |
| **黄盖** (`HuangGai`) | 焚江雷 | 陆拔山岳 / 水断虬龙 | [wu.rs:360](./heroes/wu.rs#L360) |
| **丁奉** (`DingFeng`) | 裁江刀 |  | [wu.rs:701](./heroes/wu.rs#L701) |
| **凌操** (`LingCao`) | 贯鳞枪 |  | [wu.rs:711](./heroes/wu.rs#L711) |
| **大乔** (`DaQiao`) | 玉骨伞 | 流绪微梦 / 瑶林琼树 | [wu.rs:544](./heroes/wu.rs#L544) |
| **小乔** (`XiaoQiao`) | 合欢结 | 春树暮云 / 晓风残月 | [wu.rs:580](./heroes/wu.rs#L580) |
| **张昭** (`ZhangZhao`) | 刚谏笏 | 匡谬正俗 | [wu.rs:649](./heroes/wu.rs#L649) |
| **程普** (`ChengPu`) | 镇军佩 | 后勇勃发 | [wu.rs:627](./heroes/wu.rs#L627) |
| **韩当** (`HanDang`) | 解烦兜鍪 |  | [wu.rs:741](./heroes/wu.rs#L741) |
| **潘璋** (`PanZhang`) | 固陵刀 |  | [wu.rs:760](./heroes/wu.rs#L760) |
| **诸葛瑾** (`ZhuGeJin`) | 止戈珏 |  | [wu.rs:781](./heroes/wu.rs#L781) |

### 群国（[`heroes/qun.rs`](./heroes/qun.rs)）

| 武将 | 自带宝物 | sk1 / sk2 | 实现位置 |
|---|---|---|---|
| **吕布** (`LvBu`) | 红锦百花袍 | 辕门射戟 / 虎牢神威 | [qun.rs:8](./heroes/qun.rs#L8) |
| **张角** (`ZhangJiao`) | 黄天法袍 | 荧惑守心 / 沸反盈天 | [qun.rs:292](./heroes/qun.rs#L292) |
| **袁绍** (`YuanShao`) | 思召剑 | 布衣之雄 / 悍夫争命 | [qun.rs:60](./heroes/qun.rs#L60) |
| **貂蝉** (`DiaoChan`) | 惊鸿披帛 | 玉碎朱砂 / 芳魂永烈 | [qun.rs:183](./heroes/qun.rs#L183) |
| **公孙瓒** (`GongSunZan`) | 破虏犁 | 弓锐箭疾 / 威震边疆 | [qun.rs:252](./heroes/qun.rs#L252) |
| **华佗** (`HuaTuo`) | 灵枢九针 | 仁心博采 / 悬壶济世 | [qun.rs:124](./heroes/qun.rs#L124) |
| **张宝** (`ZhangBaoQun`) | 太平幡 | 驱雷役电 / 黑风妖术 | [qun.rs:325](./heroes/qun.rs#L325) |
| **张梁** (`ZhangLiang`) | 伏魔刀 | 祈禳之术 / 集军成方 | [qun.rs:380](./heroes/qun.rs#L380) |
| **高顺** (`GaoShun`) | 攒鳞甲 | 形兵之极 | [qun.rs:433](./heroes/qun.rs#L433) |
| **文丑** (`WenChou`) | 烈鍪盔 | 折节盈矜 | [qun.rs:466](./heroes/qun.rs#L466) |
| **李儒** (`LiRu`) | 鸩羽笔 | 阴枭架策 / 郿坞献计 | [qun.rs:500](./heroes/qun.rs#L500) |
| **蔡琰** (`CaiYan`) | 悲愤诗 | 文音双绝 | [qun.rs:552](./heroes/qun.rs#L552) |
| **颜良** (`YanLiang`) | 万军刀 | 刚猛破敌 | [qun.rs:578](./heroes/qun.rs#L578) |
| **张鲁** (`ZhangLu`) | 天师冠 |  | [qun.rs:611](./heroes/qun.rs#L611) |
| **高览** (`GaoLan`) | 裂胆槊 |  | [qun.rs:636](./heroes/qun.rs#L636) |
| **审配** (`ShenPei`) | 蝶形佩 |  | [qun.rs:647](./heroes/qun.rs#L647) |
| **张燕** (`ZhangYan`) | 飞燕刀 |  | [qun.rs:673](./heroes/qun.rs#L673) |
| **管亥** (`GuanHai`) | 棘皮铠 |  | [qun.rs:626](./heroes/qun.rs#L626) |
| **胡车儿** (`HuCheEr`) | 双环流星锤 |  | [qun.rs:695](./heroes/qun.rs#L695) |

---

## 二、113 件宝物实现索引（[`treasures/`](./treasures)）

| 宝物 | 品质 | 类型/概率 | 实现位置 |
|---|---|---|---|
| **云尘双枪** (`YunChenShuangQiang`) | 稀世(橙) | 被动 100% | [passive.rs:8](./treasures/passive.rs#L8) |
| **古锭刀** (`GuDingDao`) | 稀世(橙) | 被动 100% | [passive.rs:27](./treasures/passive.rs#L27) |
| **游侠双戟** (`YouXiaShuangJi`) | 稀世(橙) | 被动 100% | [passive.rs:48](./treasures/passive.rs#L48) |
| **飞将紫金冠** (`FeiJiangZiJinGuan`) | 稀世(橙) | 被动 100% | [passive.rs:63](./treasures/passive.rs#L63) |
| **丈八蛇矛** (`ZhangBaSheMao`) | 稀世(橙) | 主动 50% | [active.rs:45](./treasures/active.rs#L45) |
| **养由基弓** (`YangYouJiGong`) | 稀世(橙) | 主动 60% | [active.rs:179](./treasures/active.rs#L179) |
| **宣花斧** (`XuanHuaFu`) | 稀世(橙) | 主动 60% | [active.rs:66](./treasures/active.rs#L66) |
| **方天画戟** (`FangTianHuaJi`) | 稀世(橙) | 主动 60% | [active.rs:25](./treasures/active.rs#L25) |
| **火云刀** (`HuoYunDao`) | 稀世(橙) | 主动 50% | [active.rs:200](./treasures/active.rs#L200) |
| **碧蛟长刀** (`BiJiaoChangDao`) | 稀世(橙) | 主动 50% | [active.rs:86](./treasures/active.rs#L86) |
| **红鸢弓** (`HongYuanGong`) | 稀世(橙) | 主动 50% | [active.rs:107](./treasures/active.rs#L107) |
| **镇泣戟** (`ZhenQiJi`) | 稀世(橙) | 主动 50% | [active.rs:223](./treasures/active.rs#L223) |
| **霸王枪** (`BaWangQiang`) | 稀世(橙) | 主动 55% | [active.rs:235](./treasures/active.rs#L235) |
| **青龙偃月刀** (`QingLongYanYueDao`) | 稀世(橙) | 主动 45% | [active.rs:8](./treasures/active.rs#L8) |
| **龙胆枪** (`LongDanQiang`) | 稀世(橙) | 主动 40% | [active.rs:163](./treasures/active.rs#L163) |
| **义从弓** (`YiCongGong`) | 稀世(橙) | 追击 30% | [pursuit.rs:64](./treasures/pursuit.rs#L64) |
| **定北枪** (`DingBeiQiang`) | 稀世(橙) | 追击 20% | [pursuit.rs:78](./treasures/pursuit.rs#L78) |
| **截头大刀** (`JieTouDaDao`) | 稀世(橙) | 追击 25% | [pursuit.rs:96](./treasures/pursuit.rs#L96) |
| **横江刀** (`HengJiangDao`) | 稀世(橙) | 追击 30% | [pursuit.rs:8](./treasures/pursuit.rs#L8) |
| **虎头湛金枪** (`HuTouZhanJinQiang`) | 稀世(橙) | 追击 20% | [pursuit.rs:26](./treasures/pursuit.rs#L26) |
| **虎步弓** (`HuBuGong`) | 稀世(橙) | 追击 30% | [pursuit.rs:112](./treasures/pursuit.rs#L112) |
| **铁脊蛇矛** (`TieJiSheMao`) | 稀世(橙) | 追击 30% | [pursuit.rs:41](./treasures/pursuit.rs#L41) |
| **连环秘策** (`LianHuanMiCe`) | 稀世(橙) | 被动 100% | [passive.rs:746](./treasures/passive.rs#L746) |
| **夜研铃** (`YeYanLing`) | 稀世(橙) | 主动 40% | [active.rs:409](./treasures/active.rs#L409) |
| **孔雀羽扇** (`KongQueYuShan`) | 稀世(橙) | 主动 50% | [active.rs:351](./treasures/active.rs#L351) |
| **玉杯** (`YuBei`) | 稀世(橙) | 主动 40% | [active.rs:369](./treasures/active.rs#L369) |
| **韩信剑** (`HanXinJian`) | 稀世(橙) | 主动 60% | [active.rs:391](./treasures/active.rs#L391) |
| **鸿鹄羽扇** (`HongHuYuShan`) | 稀世(橙) | 主动 40% | [active.rs:425](./treasures/active.rs#L425) |
| **驱虎策** (`QuHuCe`) | 稀世(橙) | 追击 20% | [pursuit.rs:129](./treasures/pursuit.rs#L129) |
| **西园校尉印** (`XiYuanXiaoWeiYin`) | 稀世(橙) | 被动 100% | [passive.rs:153](./treasures/passive.rs#L153) |
| **双刃狂剑** (`ShuangRenKuangJian`) | 稀世(橙) | 主动 60% | [active.rs:439](./treasures/active.rs#L439) |
| **镇军印** (`ZhenJunYin`) | 稀世(橙) | 指挥 100% | [passive.rs:390](./treasures/passive.rs#L390) |
| **九节杖** (`JiuJieZhang`) | 稀世(橙) | 被动 100% | [passive.rs:834](./treasures/passive.rs#L834) |
| **先登虎符** (`XianDengHuFu`) | 稀世(橙) | 被动 100% | [passive.rs:411](./treasures/passive.rs#L411) |
| **天人橹** (`TianRenLu`) | 稀世(橙) | 被动 100% | [passive.rs:634](./treasures/passive.rs#L634) |
| **天子冕** (`TianZiMian`) | 稀世(橙) | 被动 100% | [passive.rs:136](./treasures/passive.rs#L136) |
| **赤罽帻** (`ChiJiZe`) | 稀世(橙) | 被动 100% | [passive.rs:601](./treasures/passive.rs#L601) |
| **闭月钗** (`BiYueChai`) | 稀世(橙) | 被动 100% | [passive.rs:424](./treasures/passive.rs#L424) |
| **八面汉剑** (`BaMianHanJian`) | 稀世(橙) | 主动 50% | [active.rs:544](./treasures/active.rs#L544) |
| **睚眦枪** (`YaZiQiang`) | 稀世(橙) | 主动 50% | [active.rs:601](./treasures/active.rs#L601) |
| **节钺** (`JieYue`) | 稀世(橙) | 主动 50% | [active.rs:580](./treasures/active.rs#L580) |
| **黄金帅甲** (`HuangJinShuaiJia`) | 稀世(橙) | 主动 60% | [active.rs:564](./treasures/active.rs#L564) |
| **狂歌戟** (`KuangGeJi`) | 稀世(橙) | 追击 25% | [pursuit.rs:145](./treasures/pursuit.rs#L145) |
| **凤凰步摇** (`FengHuangBuYao`) | 稀世(橙) | 指挥 100% | [passive.rs:291](./treasures/passive.rs#L291) |
| **吴都督印** (`WuDuDuYin`) | 稀世(橙) | 指挥 100% | [passive.rs:275](./treasures/passive.rs#L275) |
| **太平要术** (`TaiPingYaoShu`) | 稀世(橙) | 指挥 100% | [passive.rs:350](./treasures/passive.rs#L350) |
| **獬豸冠** (`XieZhiGuan`) | 稀世(橙) | 指挥 100% | [passive.rs:371](./treasures/passive.rs#L371) |
| **白毦兵符** (`BaiErBingFu`) | 稀世(橙) | 指挥 100% | [passive.rs:311](./treasures/passive.rs#L311) |
| **皇羲篇** (`HuangXiPian`) | 稀世(橙) | 指挥 100% | [passive.rs:332](./treasures/passive.rs#L332) |
| **郎将印** (`LangJiangYin`) | 稀世(橙) | 指挥 100% | [passive.rs:509](./treasures/passive.rs#L509) |
| **龟钮金印** (`GuiNiuJinYin`) | 稀世(橙) | 指挥 100% | [passive.rs:724](./treasures/passive.rs#L724) |
| **传国玉玺** (`ChuanGuoYuXi`) | 稀世(橙) | 被动 100% | [passive.rs:80](./treasures/passive.rs#L80) |
| **太清丹经** (`TaiQingDanJing`) | 稀世(橙) | 被动 100% | [passive.rs:467](./treasures/passive.rs#L467) |
| **奇策集** (`QiCeJi`) | 稀世(橙) | 被动 100% | [passive.rs:793](./treasures/passive.rs#L793) |
| **巾帼素衣** (`JinGuoSuYi`) | 稀世(橙) | 被动 100% | [passive.rs:865](./treasures/passive.rs#L865) |
| **狮盔兽带** (`ShiKuiShouDai`) | 稀世(橙) | 被动 100% | [passive.rs:661](./treasures/passive.rs#L661) |
| **玉具剑** (`YuJuJian`) | 稀世(橙) | 被动 100% | [passive.rs:585](./treasures/passive.rs#L585) |
| **苍竹璧** (`CangZhuBi`) | 稀世(橙) | 被动 100% | [passive.rs:777](./treasures/passive.rs#L777) |
| **锦帆铃** (`JinFanLing`) | 稀世(橙) | 被动 100% | [passive.rs:478](./treasures/passive.rs#L478) |
| **隐晦白衣** (`YinHuiBaiYi`) | 稀世(橙) | 被动 100% | [passive.rs:437](./treasures/passive.rs#L437) |
| **青罗伞** (`QingLuoSan`) | 稀世(橙) | 被动 100% | [passive.rs:210](./treasures/passive.rs#L210) |
| **鹦鹉战袍** (`YingWuZhanPao`) | 稀世(橙) | 被动 100% | [passive.rs:482](./treasures/passive.rs#L482) |
| **伏波长鞭** (`FuBoChangBian`) | 稀世(橙) | 主动 50% | [active.rs:696](./treasures/active.rs#L696) |
| **焚天琴** (`FenTianQin`) | 稀世(橙) | 主动 55% | [active.rs:620](./treasures/active.rs#L620) |
| **燧象带钩** (`SuiXiangDaiGou`) | 稀世(橙) | 主动 50% | [active.rs:642](./treasures/active.rs#L642) |
| **百辟刀令** (`BaiPiDaoLing`) | 稀世(橙) | 主动 50% | [active.rs:660](./treasures/active.rs#L660) |
| **碧血佩** (`BiXuePei`) | 稀世(橙) | 主动 50% | （未单独实现） |
| **纸人草马** (`ZhiRenCaoMa`) | 稀世(橙) | 主动 40% | [active.rs:755](./treasures/active.rs#L755) |
| **覆舟铁鞭** (`FuZhouTieBian`) | 稀世(橙) | 主动 45% | [active.rs:727](./treasures/active.rs#L727) |
| **项羽刀** (`XiangYuDao`) | 稀世(橙) | 主动 50% | [active.rs:680](./treasures/active.rs#L680) |
| **天香扇** (`TianXiangShan`) | 稀世(橙) | 追击 35% | [pursuit.rs:162](./treasures/pursuit.rs#L162) |
| **遁甲天书** (`DunJiaTianShu`) | 稀世(橙) | 指挥 100% | [passive.rs:548](./treasures/passive.rs#L548) |
| **七星灯** (`QiXingDeng`) | 稀世(橙) | 被动 100% | [passive.rs:649](./treasures/passive.rs#L649) |
| **伤寒杂病论** (`ShangHanZaBingLun`) | 稀世(橙) | 被动 100% | [passive.rs:706](./treasures/passive.rs#L706) |
| **卧龙丹** (`WoLongDan`) | 稀世(橙) | 主动 50% | [active.rs:845](./treasures/active.rs#L845) |
| **屯田令** (`TunTianLing`) | 稀世(橙) | 主动 45% | [active.rs:809](./treasures/active.rs#L809) |
| **漆木书帙** (`QiMuShuZhi`) | 稀世(橙) | 主动 50% | [active.rs:830](./treasures/active.rs#L830) |
| **祛疾符水** (`QuJiFuShui`) | 稀世(橙) | 主动 50% | [active.rs:861](./treasures/active.rs#L861) |
| **麻沸散** (`MaFeiSan`) | 稀世(橙) | 主动 50% | [active.rs:874](./treasures/active.rs#L874) |
| **卅炼环刀** (`SaLianHuanDao`) | 珍贵(紫) | 主动 43% | [active.rs:255](./treasures/active.rs#L255) |
| **双头矛** (`ShuangTouMao`) | 珍贵(紫) | 主动 43% | [active.rs:270](./treasures/active.rs#L270) |
| **宝雕弓** (`BaoDiaoGong`) | 珍贵(紫) | 主动 43% | [active.rs:285](./treasures/active.rs#L285) |
| **新月戟** (`XinYueJi`) | 珍贵(紫) | 主动 51% | （未单独实现） |
| **袖箭** (`XiuJian`) | 珍贵(紫) | 主动 51% | [active.rs:303](./treasures/active.rs#L303) |
| **擘张弩** (`BoZhangNu`) | 珍贵(紫) | 追击 21% | [pursuit.rs:170](./treasures/pursuit.rs#L170) |
| **书法九势** (`ShuFaJiuShi`) | 珍贵(紫) | 主动 43% | [active.rs:453](./treasures/active.rs#L453) |
| **左氏春秋** (`ZuoShiChunQiu`) | 珍贵(紫) | 主动 51% | [active.rs:467](./treasures/active.rs#L467) |
| **战国策** (`ZhanGuoCe`) | 珍贵(紫) | 主动 50% | [active.rs:487](./treasures/active.rs#L487) |
| **玄白棋子** (`XuanBaiQiZi`) | 珍贵(紫) | 主动 43% | [active.rs:503](./treasures/active.rs#L503) |
| **日月双刀** (`RiYueShuangDao`) | 珍贵(紫) | 追击 17% | [pursuit.rs:184](./treasures/pursuit.rs#L184) |
| **丹心石** (`DanXinShi`) | 珍贵(紫) | 被动 100% | [passive.rs:199](./treasures/passive.rs#L199) |
| **先锋铠** (`XianFengKai`) | 珍贵(紫) | 被动 100% | [passive.rs:181](./treasures/passive.rs#L181) |
| **貔貅罐** (`PiXiuGuan`) | 珍贵(紫) | 被动 100% | [passive.rs:107](./treasures/passive.rs#L107) |
| **勤王诏** (`QinWangZhao`) | 珍贵(紫) | 指挥 100% | [passive.rs:264](./treasures/passive.rs#L264) |
| **孙子残篇** (`SunZiCanPian`) | 珍贵(紫) | 指挥 100% | [passive.rs:494](./treasures/passive.rs#L494) |
| **大汉宗亲谱** (`DaHanZongQinPu`) | 珍贵(紫) | 被动 100% | [passive.rs:891](./treasures/passive.rs#L891) |
| **昭武盔** (`ZhaoWuKui`) | 珍贵(紫) | 被动 100% | [passive.rs:231](./treasures/passive.rs#L231) |
| **青蟒抹额** (`QingMangMoE`) | 珍贵(紫) | 被动 100% | [passive.rs:824](./treasures/passive.rs#L824) |
| **明月珰** (`MingYueDang`) | 珍贵(紫) | 主动 26.2% | [active.rs:773](./treasures/active.rs#L773) |
| **博雅爵** (`BoYaJue`) | 珍贵(紫) | 被动 100% | [passive.rs:695](./treasures/passive.rs#L695) |
| **诗经** (`ShiJing`) | 珍贵(紫) | 主动 43% | [active.rs:896](./treasures/active.rs#L896) |
| **马矟** (`MaShuo`) | 普通(蓝) | 被动 100% | [passive.rs:684](./treasures/passive.rs#L684) |
| **檀木弓** (`TanMuGong`) | 普通(蓝) | 主动 40% | [active.rs:314](./treasures/active.rs#L314) |
| **眉尖刀** (`MeiJianDao`) | 普通(蓝) | 主动 32% | [active.rs:326](./treasures/active.rs#L326) |
| **铁胎弓** (`TieTaiGong`) | 普通(蓝) | 主动 48% | [active.rs:339](./treasures/active.rs#L339) |
| **钢鞭** (`GangBian`) | 普通(蓝) | 追击 28% | [pursuit.rs:200](./treasures/pursuit.rs#L200) |
| **尚书** (`ShangShu`) | 普通(蓝) | 主动 40% | [active.rs:524](./treasures/active.rs#L524) |
| **掩心镜** (`YanXinJing`) | 普通(蓝) | 被动 100% | [passive.rs:855](./treasures/passive.rs#L855) |
| **杂诗** (`ZaShi`) | 普通(蓝) | 指挥 100% | [passive.rs:453](./treasures/passive.rs#L453) |
| **通天冠** (`TongTianGuan`) | 普通(蓝) | 被动 100% | [passive.rs:96](./treasures/passive.rs#L96) |
| **重型长槊** (`ZhongXingChangShuo`) | 普通(蓝) | 被动 100% | [passive.rs:252](./treasures/passive.rs#L252) |
| **缚将索** (`FuJiangSuo`) | 普通(蓝) | 主动 25.5% | [active.rs:798](./treasures/active.rs#L798) |
| **青铜爵** (`QingTongJue`) | 普通(蓝) | 主动 36% | [active.rs:909](./treasures/active.rs#L909) |

---

## 三、54 条缘分实现索引（[`bonds.rs`](./bonds.rs)）

| 缘分 | 人数 | 成员 | 实现位置 |
|---|---|---|---|
| **三分天下** (`SanFenTianXia`) | 3 | 刘备/曹操/孙权 | [bonds.rs:109](./bonds.rs#L109) |
| **桃园结义** (`TaoYuanJieYi`) | 3 | 刘备/关羽/张飞 | [bonds.rs:127](./bonds.rs#L127) |
| **五虎上将** (`WuHuShangJiang`) | 3 | 关羽/张飞/马超/黄忠/赵云 | [bonds.rs:162](./bonds.rs#L162) |
| **赤壁功成** (`ChiBiGongCheng`) | 3 | 周瑜/黄盖/孙权/庞统/鲁肃/程普 | [bonds.rs:193](./bonds.rs#L193) |
| **东吴都督** (`DongWuDuDu`) | 3 | 周瑜/鲁肃/吕蒙 | [bonds.rs:203](./bonds.rs#L203) |
| **江表虎臣** (`JiangBiaoHuChen`) | 3 | 周泰/甘宁/程普/黄盖/韩当/丁奉/徐盛 | [bonds.rs:229](./bonds.rs#L229) |
| **孙氏江山** (`SunShiJiangShan`) | 3 | 孙权/孙策/孙坚/孙尚香 | [bonds.rs:242](./bonds.rs#L242) |
| **江东二乔** (`JiangDongErQiao`) | 2 | 大乔/小乔 | [bonds.rs:253](./bonds.rs#L253) |
| **弯弓饮羽** (`WanGongYinYu`) | 2 | 甘宁/太史慈 | [bonds.rs:265](./bonds.rs#L265) |
| **琴瑟和鸣** (`QinSeHeMing`) | 2 | 周瑜/小乔 | [bonds.rs:275](./bonds.rs#L275) |
| **内外之佐** (`NeiWaiZhiZuo`) | 2 | 周瑜/张昭 | （未单独实现） |
| **英雄美人** (`YingXiongMeiRen`) | 2 | 孙策/大乔 | [bonds.rs:285](./bonds.rs#L285) |
| **肝胆相照** (`GanDanXiangZhao`) | 2 | 孙策/太史慈 | [bonds.rs:295](./bonds.rs#L295) |
| **大帝之壁** (`DaDiZhiBi`) | 2 | 孙权/周泰 | [bonds.rs:305](./bonds.rs#L305) |
| **甘露良缘** (`GanLuLiangYuan`) | 2 | 刘备/孙尚香 | [bonds.rs:315](./bonds.rs#L315) |
| **谋取西川** (`MouQuXiChuan`) | 3 | 刘备/法正/庞统 | [bonds.rs:325](./bonds.rs#L325) |
| **西蜀之智** (`XiShuZhiZhi`) | 3 | 诸葛亮/庞统/法正 | [bonds.rs:335](./bonds.rs#L335) |
| **才堪相配** (`CaiKanXiangPei`) | 2 | 诸葛亮/黄月英 | [bonds.rs:356](./bonds.rs#L356) |
| **定军斩将** (`DingJunZhanJiang`) | 2 | 黄忠/法正 | [bonds.rs:376](./bonds.rs#L376) |
| **武圣遗风** (`WuShengYiFeng`) | 2 | 关羽/关银屏/关平 | [bonds.rs:390](./bonds.rs#L390) |
| **先父遗烈** (`XianFuYiLie`) | 2 | 关平/张苞 | [bonds.rs:404](./bonds.rs#L404) |
| **烈胆承嗣** (`LieDanChengSi`) | 2 | 张飞/张苞 | [bonds.rs:414](./bonds.rs#L414) |
| **云起龙骧** (`YunQiLongXiang`) | 2 | 赵云/马云禄 | [bonds.rs:424](./bonds.rs#L424) |
| **驰骑西凉** (`ChiQiXiLiang`) | 3 | 马超/马腾/马云禄/马岱 | [bonds.rs:446](./bonds.rs#L446) |
| **左膀右臂** (`ZuoBangYouBi`) | 2 | 马超/庞德/马岱 | [bonds.rs:457](./bonds.rs#L457) |
| **马氏二常** (`MaShiErChang`) | 2 | 马良/马谡 | [bonds.rs:467](./bonds.rs#L467) |
| **巾帼英豪** (`JinGuoYingHao`) | 2 | 关银屏/马云禄/孙尚香 | [bonds.rs:477](./bonds.rs#L477) |
| **巾帼智士** (`JinGuoZhiShi`) | 2 | 黄月英/大乔/小乔/张春华/蔡琰/貂蝉 | [bonds.rs:488](./bonds.rs#L488) |
| **刮骨疗毒** (`GuaGuLiaoDu`) | 2 | 关羽/华佗 | [bonds.rs:499](./bonds.rs#L499) |
| **英雄相惜** (`YingXiongXiangXi`) | 2 | 关羽/张辽 | [bonds.rs:510](./bonds.rs#L510) |
| **白马骁骑** (`BaiMaXiaoQi`) | 2 | 公孙瓒/赵云 | [bonds.rs:520](./bonds.rs#L520) |
| **群雄割据** (`QunXiongGeJu`) | 3 | 董卓/曹操/公孙瓒/袁绍/袁术/张角/马腾/刘表 | [bonds.rs:530](./bonds.rs#L530) |
| **黄天当立** (`HuangTianDangLi`) | 3 | 张角/张宝/张梁/管亥/张燕 | [bonds.rs:545](./bonds.rs#L545) |
| **飞将羽翼** (`FeiJiangYuYi`) | 3 | 吕布/张辽/陈宫/高顺 | [bonds.rs:556](./bonds.rs#L556) |
| **曹氏家族** (`CaoShiJiaZu`) | 3 | 曹操/曹仁/夏侯惇/夏侯渊/曹彰/曹洪 | [bonds.rs:573](./bonds.rs#L573) |
| **曹魏智囊** (`CaoWeiZhiNang`) | 3 | 郭嘉/荀彧/荀攸 | [bonds.rs:584](./bonds.rs#L584) |
| **五子良将** (`WuZiLiangJiang`) | 3 | 张辽/张郃/徐晃/于禁/乐进 | [bonds.rs:605](./bonds.rs#L605) |
| **北定乌桓** (`BeiDingWuHuan`) | 2 | 张辽/郭嘉 | [bonds.rs:620](./bonds.rs#L620) |
| **虎贲护主** (`HuBenHuZhu`) | 3 | 曹操/典韦/许褚 | [bonds.rs:630](./bonds.rs#L630) |
| **狼顾龙吟** (`LangGuLongYin`) | 2 | 诸葛亮/司马懿 | [bonds.rs:640](./bonds.rs#L640) |
| **韬晦同谋** (`TaoHuiTongMou`) | 2 | 司马懿/张春华 | [bonds.rs:656](./bonds.rs#L656) |
| **士族沉浮** (`ShiZuChenFu`) | 2 | 荀彧/荀攸/陈群 | [bonds.rs:667](./bonds.rs#L667) |
| **相得益彰** (`XiangDeYiZhang`) | 2 | 李典/乐进 | [bonds.rs:677](./bonds.rs#L677) |
| **迅捷无伦** (`XunJieWuLun`) | 2 | 乐进/张燕 | [bonds.rs:687](./bonds.rs#L687) |
| **驱戎荡狄** (`QuRongDangDi`) | 2 | 公孙瓒/曹彰 | [bonds.rs:697](./bonds.rs#L697) |
| **河北双雄** (`HeBeiShuangXiong`) | 2 | 颜良/文丑 | [bonds.rs:707](./bonds.rs#L707) |
| **有凤来仪** (`YouFengLaiYi`) | 2 | 吕布/貂蝉 | [bonds.rs:720](./bonds.rs#L720) |
| **表面父子** (`BiaoMianFuZi`) | 2 | 董卓/吕布 | [bonds.rs:760](./bonds.rs#L760) |
| **狼狈为奸** (`LangBeiWeiJian`) | 2 | 董卓/李儒 | [bonds.rs:771](./bonds.rs#L771) |
| **蔡氏父女** (`CaiShiFuNv`) | 2 | 蔡琰/蔡邕 | [bonds.rs:781](./bonds.rs#L781) |
| **济世伐生** (`JiShiFaSheng`) | 2 | 张仲景/华佗 | （未单独实现） |
| **起死回生** (`QiSiHuiSheng`) | 2 | 华佗/周泰 | [bonds.rs:791](./bonds.rs#L791) |
| **四世三公** (`SiShiSanGong`) | 2 | 袁绍/袁术 | （未单独实现） |
| **魏之肱骨** (`WeiZhiGongGu`) | 2 | 夏侯惇/夏侯渊 | [bonds.rs:804](./bonds.rs#L804) |
