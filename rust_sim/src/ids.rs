use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Faction {
    Wei = 0,
    Shu = 1,
    Wu = 2,
    Qun = 3,
}

impl Faction {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "魏" => Some(Self::Wei),
            "蜀" => Some(Self::Shu),
            "吴" => Some(Self::Wu),
            "群" => Some(Self::Qun),
            _ => None,
        }
    }
    #[allow(dead_code)]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wei => "魏",
            Self::Shu => "蜀",
            Self::Wu => "吴",
            Self::Qun => "群",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Troop {
    Qiang = 0, // 枪
    Qi = 1,    // 骑
    Gong = 2,  // 弓
    Dun = 3,   // 盾
}

impl Troop {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "枪" => Some(Self::Qiang),
            "骑" => Some(Self::Qi),
            "弓" => Some(Self::Gong),
            "盾" => Some(Self::Dun),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Qiang => "枪",
            Self::Qi => "骑",
            Self::Gong => "弓",
            Self::Dun => "盾",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Pos {
    Front = 0,
    Back = 1,
}

impl Pos {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "front" | "前" => Some(Self::Front),
            "back" | "后" => Some(Self::Back),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Back => "back",
        }
    }
    pub fn zh_short(self) -> &'static str {
        match self {
            Self::Front => "前",
            Self::Back => "后",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Gender {
    M = 0,
    F = 1,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Quality {
    Blue = 2,   // 良将(蓝) / 普通(蓝)
    Purple = 3, // 上将(紫) / 珍贵(紫)
    Orange = 4, // 名将(橙) / 稀世(橙)
}

impl Quality {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "蓝" | "良将(蓝)" | "普通(蓝)" | "blue" | "Blue" => Some(Self::Blue),
            "紫" | "上将(紫)" | "珍贵(紫)" | "purple" | "Purple" => Some(Self::Purple),
            "橙" | "金" | "名将(橙)" | "稀世(橙)" | "orange" | "Orange" | "gold" | "Gold" => {
                Some(Self::Orange)
            }
            _ => None,
        }
    }

    #[allow(dead_code)]
    #[inline]
    pub fn as_zh(self) -> &'static str {
        match self {
            Self::Blue => "蓝",
            Self::Purple => "紫",
            Self::Orange => "橙",
        }
    }

    #[allow(dead_code)]
    #[inline]
    pub fn is_orange(self) -> bool {
        self == Self::Orange
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TreasureType {
    Command = 0, // 指挥
    Passive = 1, // 被动
    Active = 2,  // 主动
    Pursuit = 3, // 追击
}

impl TreasureType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "指挥" => Some(Self::Command),
            "被动" => Some(Self::Passive),
            "主动" => Some(Self::Active),
            "追击" => Some(Self::Pursuit),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DotType {
    KuiTao = 0,   // 溃逃
    ZhuoShao = 1, // 灼烧
    ZhongDu = 2,  // 中毒
    YaoShu = 3,   // 妖术
    ShangSun = 4, // 伤损
    NiShui = 5,   // 溺水
}

impl DotType {
    pub const COUNT: usize = 6;
    pub const ALL: [DotType; 6] = [
        DotType::KuiTao,
        DotType::ZhuoShao,
        DotType::ZhongDu,
        DotType::YaoShu,
        DotType::ShangSun,
        DotType::NiShui,
    ];
    #[inline]
    pub fn is_phys(self) -> bool {
        matches!(self, DotType::KuiTao | DotType::ShangSun)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CtrlType {
    QieZhan = 0,  // 怯战
    ShiCe = 1,    // 失策
    ZhenShe = 2,  // 震慑
    HunLuan = 3,  // 混乱
    TiaoXin = 4,  // 挑衅
}

impl CtrlType {
    pub const COUNT: usize = 5;
}

/// 庞统【连环】状态模式
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LianhuanMode {
    /// 默认/【西川三计】：受到伤害时向其他连环目标传导 35% 伤害
    ShareDmg = 0,
    /// 【雏凤清声】：不传导伤害，改为目标主动概率 -25%、连击率 -50%
    Suppress = 1,
}

#[allow(dead_code)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DmgType {
    Phys = 0,
    Int = 1,
    Special = 2,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StatType {
    Atk = 0,
    Int = 1,
    Def = 2,
    Highest = 3,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BuffKind {
    AtkFlat = 0,
    AtkDebuff = 1,
    AtkPct = 2,
    AtkPctDebuff = 3,
    IntFlat = 4,
    IntDebuff = 5,
    IntPct = 6,
    IntPctDebuff = 7,
    DefFlat = 8,
    DefDebuff = 9,
    DefPct = 10,
    DefPctDebuff = 11,
    SpdFlat = 12,
    SpdDebuff = 13,
    DmgUp = 14,
    DmgUpDebuff = 15,
    PhysDmgUp = 16,
    IntDmgUp = 17,
    IntDmgUpDebuff = 18,
    DmgDown = 19,
    DmgDownDebuff = 20,
    PhysDmgDown = 21,
    IntDmgDown = 22,
    CritRate = 23,
    CritDmg = 24,
    PhysCrit = 25,
    IntCrit = 26,
    Combo = 27,
    Dodge = 28,
    AidChance = 29,
    HealOut = 30,
    HealOutDebuff = 31,
    HealIn = 32,
    HealInDebuff = 33,
    LifestealPhys = 34,
    LifestealInt = 35,
    ReflectPhys = 36,
    ReflectInt = 37,
    ActiveProb = 38,
    PursuitProb = 39,
    InnateProb = 40,
    Injured = 41,
    HyyMaleDr = 42,
    HyyTarget = 43,
    WenchouT = 44,
    ExtraNormalAtks = 45,
    PhysDmgDownDebuff = 46,
}

impl BuffKind {
    #[inline]
    pub fn is_keji_blocked(self) -> bool {
        matches!(
            self,
            BuffKind::AtkDebuff
                | BuffKind::IntDebuff
                | BuffKind::DefDebuff
                | BuffKind::DmgDownDebuff
                | BuffKind::DmgUpDebuff
                | BuffKind::AtkPctDebuff
                | BuffKind::IntPctDebuff
                | BuffKind::DefPctDebuff
                | BuffKind::PhysDmgDownDebuff
        )
    }

    #[inline]
    pub fn is_debuff(self) -> bool {
        matches!(
            self,
            BuffKind::DmgDownDebuff
                | BuffKind::DmgUpDebuff
                | BuffKind::AtkDebuff
                | BuffKind::IntDebuff
                | BuffKind::DefDebuff
                | BuffKind::HealInDebuff
                | BuffKind::HealOutDebuff
                | BuffKind::Injured
                | BuffKind::IntDmgUpDebuff
                | BuffKind::AtkPctDebuff
                | BuffKind::IntPctDebuff
                | BuffKind::DefPctDebuff
                | BuffKind::PhysDmgDownDebuff
        )
    }

    #[inline]
    pub fn is_machao_stat_debuff(self) -> bool {
        matches!(
            self,
            BuffKind::DmgDownDebuff
                | BuffKind::DmgUpDebuff
                | BuffKind::AtkDebuff
                | BuffKind::IntDebuff
                | BuffKind::DefDebuff
                | BuffKind::AtkPctDebuff
                | BuffKind::IntPctDebuff
                | BuffKind::DefPctDebuff
                | BuffKind::HealInDebuff
                | BuffKind::PhysDmgDownDebuff
        )
    }

    pub const CLEANSE_ORDER: [BuffKind; 13] = [
        BuffKind::DmgDownDebuff,
        BuffKind::DmgUpDebuff,
        BuffKind::DefDebuff,
        BuffKind::IntDebuff,
        BuffKind::AtkDebuff,
        BuffKind::HealInDebuff,
        BuffKind::HealOutDebuff,
        BuffKind::Injured,
        BuffKind::IntDmgUpDebuff,
        BuffKind::AtkPctDebuff,
        BuffKind::IntPctDebuff,
        BuffKind::DefPctDebuff,
        BuffKind::PhysDmgDownDebuff,
    ];
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RoleClass {
    Heal = 0,
    Tank = 1,
    Int = 2,
    Phys = 3,
    Sup = 4,
}

macro_rules! define_id_enum {
    ($vis:vis enum $name:ident ($count:expr) { $( $variant:ident => $zh:expr ),* $(,)? }) => {
        #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        $vis enum $name {
            $( $variant, )*
        }

        impl $name {
            pub const COUNT: usize = $count;
            #[allow(dead_code)]
            pub const ALL: [$name; $count] = [
                $( $name::$variant, )*
            ];

            pub fn from_name(s: &str) -> Option<Self> {
                match s {
                    $( $zh => Some(Self::$variant), )*
                    _ => None,
                }
            }

            #[allow(dead_code)]
            pub fn name(self) -> &'static str {
                match self {
                    $( Self::$variant => $zh, )*
                }
            }
        }
    };
}

define_id_enum! {
    pub enum HeroId (79) {
        // 魏 (20)
        DianWei => "典韦",
        SiMaYi => "司马懿",
        ZhangLiao => "张辽",
        CaoCao => "曹操",
        GuoJia => "郭嘉",
        XiaHouDun => "夏侯惇",
        XiaHouYuan => "夏侯渊",
        CaoRen => "曹仁",
        XunYu => "荀彧",
        DengAi => "邓艾",
        YuJin => "于禁",
        ZhangChunHua => "张春华",
        XuHuang => "徐晃",
        LiDian => "李典",
        XuChu => "许褚",
        CaoZhang => "曹彰",
        CaoHong => "曹洪",
        LeJin => "乐进",
        NiuJin => "牛金",
        ChenQun => "陈群",
        // 蜀 (19)
        GuanYu => "关羽",
        LiuBei => "刘备",
        ZhuGeLiang => "诸葛亮",
        MaChao => "马超",
        GuanPing => "关平",
        PangTong => "庞统",
        ZhangFei => "张飞",
        FaZheng => "法正",
        ZhaoYun => "赵云",
        HuangZhong => "黄忠",
        HuangYueYing => "黄月英",
        GuanYinPing => "关银屏",
        ChenDao => "陈到",
        MaYunLu => "马云禄",
        MaDai => "马岱",
        ZhangBaoShu => "张苞",
        MengDa => "孟达",
        MaLiang => "马良",
        MaSu => "马谡",
        // 吴 (21)
        LvMeng => "吕蒙",
        ZhouTai => "周泰",
        ZhouYu => "周瑜",
        SunQuan => "孙权",
        GanNing => "甘宁",
        TaiShiCi => "太史慈",
        SunJian => "孙坚",
        SunShangXiang => "孙尚香",
        SunCe => "孙策",
        XuSheng => "徐盛",
        LuSu => "鲁肃",
        HuangGai => "黄盖",
        DingFeng => "丁奉",
        LingCao => "凌操",
        DaQiao => "大乔",
        XiaoQiao => "小乔",
        ZhangZhao => "张昭",
        ChengPu => "程普",
        HanDang => "韩当",
        PanZhang => "潘璋",
        ZhuGeJin => "诸葛瑾",
        // 群 (19)
        LvBu => "吕布",
        ZhangJiao => "张角",
        YuanShao => "袁绍",
        DiaoChan => "貂蝉",
        GongSunZan => "公孙瓒",
        HuaTuo => "华佗",
        ZhangBaoQun => "张宝",
        ZhangLiang => "张梁",
        GaoShun => "高顺",
        WenChou => "文丑",
        LiRu => "李儒",
        CaiYan => "蔡琰",
        YanLiang => "颜良",
        ZhangLu => "张鲁",
        GaoLan => "高览",
        ShenPei => "审配",
        ZhangYan => "张燕",
        GuanHai => "管亥",
        HuCheEr => "胡车儿",
    }
}

define_id_enum! {
    pub enum TreasureId (113) {
        YunChenShuangQiang => "云尘双枪",
        GuDingDao => "古锭刀",
        YouXiaShuangJi => "游侠双戟",
        FeiJiangZiJinGuan => "飞将紫金冠",
        ZhangBaSheMao => "丈八蛇矛",
        YangYouJiGong => "养由基弓",
        XuanHuaFu => "宣花斧",
        FangTianHuaJi => "方天画戟",
        HuoYunDao => "火云刀",
        BiJiaoChangDao => "碧蛟长刀",
        HongYuanGong => "红鸢弓",
        ZhenQiJi => "镇泣戟",
        BaWangQiang => "霸王枪",
        QingLongYanYueDao => "青龙偃月刀",
        LongDanQiang => "龙胆枪",
        YiCongGong => "义从弓",
        DingBeiQiang => "定北枪",
        JieTouDaDao => "截头大刀",
        HengJiangDao => "横江刀",
        HuTouZhanJinQiang => "虎头湛金枪",
        HuBuGong => "虎步弓",
        TieJiSheMao => "铁脊蛇矛",
        LianHuanMiCe => "连环秘策",
        YeYanLing => "夜研铃",
        KongQueYuShan => "孔雀羽扇",
        YuBei => "玉杯",
        HanXinJian => "韩信剑",
        HongHuYuShan => "鸿鹄羽扇",
        QuHuCe => "驱虎策",
        XiYuanXiaoWeiYin => "西园校尉印",
        ShuangRenKuangJian => "双刃狂剑",
        ZhenJunYin => "镇军印",
        JiuJieZhang => "九节杖",
        XianDengHuFu => "先登虎符",
        TianRenLu => "天人橹",
        TianZiMian => "天子冕",
        ChiJiZe => "赤罽帻",
        BiYueChai => "闭月钗",
        BaMianHanJian => "八面汉剑",
        YaZiQiang => "睚眦枪",
        JieYue => "节钺",
        HuangJinShuaiJia => "黄金帅甲",
        KuangGeJi => "狂歌戟",
        FengHuangBuYao => "凤凰步摇",
        WuDuDuYin => "吴都督印",
        TaiPingYaoShu => "太平要术",
        XieZhiGuan => "獬豸冠",
        BaiErBingFu => "白毦兵符",
        HuangXiPian => "皇羲篇",
        LangJiangYin => "郎将印",
        GuiNiuJinYin => "龟钮金印",
        ChuanGuoYuXi => "传国玉玺",
        TaiQingDanJing => "太清丹经",
        QiCeJi => "奇策集",
        JinGuoSuYi => "巾帼素衣",
        ShiKuiShouDai => "狮盔兽带",
        YuJuJian => "玉具剑",
        CangZhuBi => "苍竹璧",
        JinFanLing => "锦帆铃",
        YinHuiBaiYi => "隐晦白衣",
        QingLuoSan => "青罗伞",
        YingWuZhanPao => "鹦鹉战袍",
        FuBoChangBian => "伏波长鞭",
        FenTianQin => "焚天琴",
        SuiXiangDaiGou => "燧象带钩",
        BaiPiDaoLing => "百辟刀令",
        BiXuePei => "碧血佩",
        ZhiRenCaoMa => "纸人草马",
        FuZhouTieBian => "覆舟铁鞭",
        XiangYuDao => "项羽刀",
        TianXiangShan => "天香扇",
        DunJiaTianShu => "遁甲天书",
        QiXingDeng => "七星灯",
        ShangHanZaBingLun => "伤寒杂病论",
        WoLongDan => "卧龙丹",
        TunTianLing => "屯田令",
        QiMuShuZhi => "漆木书帙",
        QuJiFuShui => "祛疾符水",
        MaFeiSan => "麻沸散",
        SaLianHuanDao => "卅炼环刀",
        ShuangTouMao => "双头矛",
        BaoDiaoGong => "宝雕弓",
        XinYueJi => "新月戟",
        XiuJian => "袖箭",
        BoZhangNu => "擘张弩",
        ShuFaJiuShi => "书法九势",
        ZuoShiChunQiu => "左氏春秋",
        ZhanGuoCe => "战国策",
        XuanBaiQiZi => "玄白棋子",
        RiYueShuangDao => "日月双刀",
        DanXinShi => "丹心石",
        XianFengKai => "先锋铠",
        PiXiuGuan => "貔貅罐",
        QinWangZhao => "勤王诏",
        SunZiCanPian => "孙子残篇",
        DaHanZongQinPu => "大汉宗亲谱",
        ZhaoWuKui => "昭武盔",
        QingMangMoE => "青蟒抹额",
        MingYueDang => "明月珰",
        BoYaJue => "博雅爵",
        ShiJing => "诗经",
        MaShuo => "马矟",
        TanMuGong => "檀木弓",
        MeiJianDao => "眉尖刀",
        TieTaiGong => "铁胎弓",
        GangBian => "钢鞭",
        ShangShu => "尚书",
        YanXinJing => "掩心镜",
        ZaShi => "杂诗",
        TongTianGuan => "通天冠",
        ZhongXingChangShuo => "重型长槊",
        FuJiangSuo => "缚将索",
        QingTongJue => "青铜爵",
    }
}

impl TreasureId {
    #[inline]
    pub const fn bit(self) -> u128 {
        1u128 << (self as u32)
    }
}

define_id_enum! {
    pub enum BondId (54) {
        SanFenTianXia => "三分天下",
        TaoYuanJieYi => "桃园结义",
        WuHuShangJiang => "五虎上将",
        ChiBiGongCheng => "赤壁功成",
        DongWuDuDu => "东吴都督",
        JiangBiaoHuChen => "江表虎臣",
        SunShiJiangShan => "孙氏江山",
        JiangDongErQiao => "江东二乔",
        WanGongYinYu => "弯弓饮羽",
        QinSeHeMing => "琴瑟和鸣",
        NeiWaiZhiZuo => "内外之佐",
        YingXiongMeiRen => "英雄美人",
        GanDanXiangZhao => "肝胆相照",
        DaDiZhiBi => "大帝之壁",
        GanLuLiangYuan => "甘露良缘",
        MouQuXiChuan => "谋取西川",
        XiShuZhiZhi => "西蜀之智",
        CaiKanXiangPei => "才堪相配",
        DingJunZhanJiang => "定军斩将",
        WuShengYiFeng => "武圣遗风",
        XianFuYiLie => "先父遗烈",
        LieDanChengSi => "烈胆承嗣",
        YunQiLongXiang => "云起龙骧",
        ChiQiXiLiang => "驰骑西凉",
        ZuoBangYouBi => "左膀右臂",
        MaShiErChang => "马氏二常",
        JinGuoYingHao => "巾帼英豪",
        JinGuoZhiShi => "巾帼智士",
        GuaGuLiaoDu => "刮骨疗毒",
        YingXiongXiangXi => "英雄相惜",
        BaiMaXiaoQi => "白马骁骑",
        QunXiongGeJu => "群雄割据",
        HuangTianDangLi => "黄天当立",
        FeiJiangYuYi => "飞将羽翼",
        CaoShiJiaZu => "曹氏家族",
        CaoWeiZhiNang => "曹魏智囊",
        WuZiLiangJiang => "五子良将",
        BeiDingWuHuan => "北定乌桓",
        HuBenHuZhu => "虎贲护主",
        LangGuLongYin => "狼顾龙吟",
        TaoHuiTongMou => "韬晦同谋",
        ShiZuChenFu => "士族沉浮",
        XiangDeYiZhang => "相得益彰",
        XunJieWuLun => "迅捷无伦",
        QuRongDangDi => "驱戎荡狄",
        HeBeiShuangXiong => "河北双雄",
        YouFengLaiYi => "有凤来仪",
        BiaoMianFuZi => "表面父子",
        LangBeiWeiJian => "狼狈为奸",
        CaiShiFuNv => "蔡氏父女",
        JiShiFaSheng => "济世伐生",
        QiSiHuiSheng => "起死回生",
        SiShiSanGong => "四世三公",
        WeiZhiGongGu => "魏之肱骨",
    }
}

impl BondId {
    #[inline]
    pub const fn bit(self) -> u64 {
        1u64 << (self as u32)
    }
}
