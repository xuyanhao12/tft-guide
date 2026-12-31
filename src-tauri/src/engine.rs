// ═══════════════════════════════════════════════════════════════
// ▌DATA 数据区 —— 版本更新只改这里
// ═══════════════════════════════════════════════════════════════
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

// —— 基础装备（10件，S19 含金锅锅）——
pub struct BasicDef {
    pub n: &'static str,
    pub e: &'static str,
    pub c: &'static str,
    /// 官方图标 URL（UI 端 BASICS 自带同源图标；Rust 侧供测试与后续 UI 改造使用）
    #[allow(dead_code)]
    pub i: &'static str,
}

pub const BASIC_ORDER: [&str; 10] = [
    "sword", "bow", "rod", "tear", "vest", "cloak", "belt", "glove", "shovel", "pan",
];

pub fn basics() -> &'static HashMap<&'static str, BasicDef> {
    static MAP: OnceLock<HashMap<&'static str, BasicDef>> = OnceLock::new();
    MAP.get_or_init(|| {
        let icon = |name: &str| {
            crate::items_db::BASIC_ICONS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, u)| *u)
                .unwrap_or("")
        };
        let mut m = HashMap::new();
        m.insert("sword", BasicDef { n: "暴风大剑", e: "⚔️", c: "#e5534b", i: icon("暴风大剑") });
        m.insert("bow", BasicDef { n: "反曲之弓", e: "🏹", c: "#ffb02e", i: icon("反曲之弓") });
        m.insert("rod", BasicDef { n: "无用大棒", e: "🪄", c: "#a26bff", i: icon("无用大棒") });
        m.insert("tear", BasicDef { n: "女神之泪", e: "💧", c: "#4ea1ff", i: icon("女神之泪") });
        m.insert("vest", BasicDef { n: "锁子甲", e: "🛡️", c: "#9aa7bd", i: icon("锁子甲") });
        m.insert("cloak", BasicDef { n: "负极斗篷", e: "🧿", c: "#3fd0c9", i: icon("负极斗篷") });
        m.insert("belt", BasicDef { n: "巨人腰带", e: "❤️", c: "#3ecf8e", i: icon("巨人腰带") });
        m.insert("glove", BasicDef { n: "拳套", e: "🥊", c: "#ff6fa5", i: icon("拳套") });
        m.insert("shovel", BasicDef { n: "金铲铲", e: "🥄", c: "#f0b23e", i: icon("金铲铲") });
        m.insert("pan", BasicDef { n: "金锅锅", e: "🍳", c: "#e88b3e", i: icon("金锅锅") });
        m
    })
}

// —— 成装目录 ——
/// 全部由官方 equip.js 生成（items_db::ITEMS_DB，128 条），本表只收可合成成装用于配方/打分；
/// 神器、光明版、辅助装等不可合成件经 items_list() 下发给 UI 录入。
pub struct ItemDef {
    pub n: &'static str,
    pub c: [&'static str; 2],
    pub icon: &'static str,
}

pub fn items() -> &'static HashMap<&'static str, ItemDef> {
    static MAP: OnceLock<HashMap<&'static str, ItemDef>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for r in crate::items_db::ITEMS_DB {
            if r.cat == "craft" && r.c.len() == 2 {
                m.insert(r.k, ItemDef { n: r.n, c: [r.c[0], r.c[1]], icon: r.icon });
            }
        }
        m
    })
}

// —— 海克斯库 ——
pub struct AugDef {
    pub n: &'static str,
    pub tier: &'static str, // silver / gold / prism
    pub base_t: f64,
    pub tags: &'static [&'static str],
    pub stage: &'static str, // early / mid / any
    pub key: Option<&'static str>,
    pub icon: &'static str, // 官方 CDN 图标，空串时 UI 用徽章兜底
    pub desc: &'static str,
}

pub fn augments() -> &'static HashMap<&'static str, AugDef> {
    static MAP: OnceLock<HashMap<&'static str, AugDef>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m: HashMap<&'static str, AugDef> = HashMap::new();
        let mut add = |k: &'static str, n: &'static str, tier: &'static str, base_t: f64,
                       tags: &'static [&'static str], stage: &'static str,
                       key: Option<&'static str>, desc: &'static str| {
            m.insert(k, AugDef { n, tier, base_t, tags, stage, key, icon: "", desc });
        };
        // 银色
        add("equipAdvent", "基础装备大冒险", "silver", 6.5, &["装备", "经济"], "early", None, "随机基础装+连胜返馈");
        add("didiBlock", "嘀嘀街区", "silver", 6.0, &["刷新", "经济"], "any", None, "刷新收益");
        add("aegis", "能量圣杯", "silver", 6.0, &["战力", "回复"], "any", None, "团队辅助战力");
        add("starbless", "星界赐福", "silver", 6.5, &["战力", "回复"], "any", None, "全能回复战力");
        add("oneSweep", "一波带走俩", "silver", 6.0, &["战力"], "mid", None, "收割型战力");
        add("staffCraft", "杖之工匠", "silver", 6.0, &["装备", "战力"], "any", None, "装备+法系战力");
        // 金色
        add("compound", "利滚利", "gold", 7.0, &["经济"], "early", None, "经济滚雪球");
        add("buyout", "买定离手", "gold", 6.5, &["经济", "刷新"], "early", None, "刷新换棱彩法球");
        add("didiBall", "嘀嘀彩球", "gold", 6.5, &["经济", "刷新"], "early", None, "刷新法球收益");
        add("treasureBag", "百宝袋", "gold", 6.5, &["装备"], "mid", None, "成装补充");
        add("pearls", "珠光莲花", "gold", 7.5, &["战力"], "any", None, "法系暴击强化");
        add("refreshExe", "刷新.exe", "gold", 7.0, &["刷新", "经济"], "any", None, "刷新机制强化");
        add("prismTicket", "棱彩门票", "gold", 6.5, &["经济", "羁绊"], "mid", None, "棱彩海克斯机会");
        add("twinCity", "双城赢家", "gold", 6.5, &["经济", "连胜"], "mid", None, "连胜收益");
        add("unexpected", "意料之中的意外", "gold", 6.0, &["经济", "装备"], "any", None, "随机奖励");
        // 彩色 / 羁绊转职
        add("zzZhen", "真实伤害纹章", "prism", 6.0, &["羁绊", "转职"], "any", Some("真实伤害"), "真伤体系核心转职");
        add("zzJueshi", "爵士乐纹章", "prism", 6.0, &["羁绊", "转职"], "any", Some("爵士乐"), "爵士堆羁绊体系");
        add("zzXin", "心之钢纹章", "prism", 5.5, &["羁绊", "转职"], "any", Some("心之钢"), "心之钢体系");
        add("zzKda", "K/DA纹章", "prism", 5.5, &["羁绊", "转职"], "any", Some("K/DA"), "K/DA体系");
        add("zzBianwu", "编舞师纹章", "prism", 5.5, &["羁绊", "转职"], "any", Some("编舞师"), "编舞师体系");
        add("zzHuwei", "护卫纹章", "prism", 5.0, &["羁绊", "转职"], "any", Some("护卫"), "护卫前排体系");
        add("zzYinyue", "音乐制作人纹章", "prism", 6.0, &["羁绊", "转职"], "any", Some("音乐制作人"), "音乐制作人体系");
        add("zzZhuzai", "主宰纹章", "prism", 5.5, &["羁绊", "转职"], "any", Some("主宰"), "主宰体系");
        add("zzWuzhe", "舞者纹章", "prism", 5.5, &["羁绊", "转职"], "any", Some("舞者"), "舞者体系");
        add("tourXin", "棱彩巡演:心之钢", "prism", 7.0, &["羁绊", "经济", "装备"], "any", Some("心之钢"), "心之钢棱彩任务+资源");
        // —— 官方全量库合并 ——
        // 1) 图标回填：手写条目按归一化名字从官方库匹配图标
        for a in m.values_mut() {
            let norm = a.n.replace('：', ":").trim().to_string();
            if let Some(hit) = crate::augments_db::AUGMENTS_DB.iter().find(|r| r.n == norm.as_str()) {
                a.icon = hit.icon;
            }
        }
        // 2) 追加官方条目（重名条目生成时已剔除，运行时再兜底）
        let names: HashSet<&str> = m.values().map(|a| a.n).collect();
        for r in crate::augments_db::AUGMENTS_DB {
            if names.contains(r.n) {
                continue;
            }
            let base_t = match r.tier {
                "gold" => 6.5,
                "prism" => 7.0,
                _ => 6.0,
            };
            m.insert(r.k, AugDef {
                n: r.n, tier: r.tier, base_t, tags: r.tags,
                stage: "any", key: r.key, icon: r.icon, desc: r.desc,
            });
        }
        m
    })
}

// —— 阵容库 ——
pub struct CoreDef {
    pub u: &'static str,
    pub role: &'static str, // C 主C / S 副C / T 主坦
    pub items: &'static [&'static str],
}

pub struct CompDef {
    pub name: &'static str,
    pub tier: &'static str,
    pub breaks: &'static [&'static str],
    pub aug_tags: &'static [&'static str],
    pub key_hexes: &'static [&'static str],
    pub cores: &'static [CoreDef],
    /// 完整卡牌清单：(卡名, 费用, 类型 core/trans/fill, 备注)
    pub roster: &'static [(&'static str, &'static str, &'static str, &'static str)],
    pub note: &'static str,
    pub stage_fit: [f64; 3], // [early, mid, late]
}

#[derive(Serialize, Clone)]
pub struct RosterOut {
    pub name: String,
    pub cost: String,
    pub kind: String, // core / trans / fill
    pub note: String,
}

pub fn comps() -> &'static Vec<CompDef> {
    static VEC: OnceLock<Vec<CompDef>> = OnceLock::new();
    VEC.get_or_init(|| {
        vec![
            CompDef {
                name: "真伤亚索", tier: "T0",
                breaks: &["真实伤害 6独特", "舞者", "音乐制作人"],
                aug_tags: &["羁绊", "战力", "装备"],
                key_hexes: &["zzZhen", "zzYinyue", "zzZhuzai", "zzHuwei", "zzWuzhe"],
                cores: &[
                    CoreDef { u: "亚索", role: "C", items: &["deathblade", "handofjustice", "bloodthirster", "quicksilver"] },
                    CoreDef { u: "阿卡丽(真伤)", role: "S", items: &["hextechgunblade", "jeweledgauntlet"] },
                    CoreDef { u: "阿利斯塔(牛头)", role: "T", items: &["bramblevest", "dragonsclaw", "spiritvisage"] },
                ],
                note: "转职优先：真伤/音乐制作人/主宰/天才",
                roster: &[
                    ("亚索", "4费", "core", "主C·追三目标"),
                    ("阿卡丽", "5费", "core", "副C·吃真伤转职"),
                    ("阿利斯塔", "4费", "core", "主坦·乡村音乐前排"),
                    ("凯南", "1费", "trans", "前期打工·真伤+护卫"),
                    ("赛娜", "3费", "trans", "中期过渡·真伤/音乐制作人"),
                    ("贝蕾亚", "3费", "fill", "凑舞者·中期补充"),
                    ("卢锡安", "2费", "fill", "音乐制作人·触发羁绊"),
                    ("纳什男爵", "7费", "fill", "后期补充·9级上"),
                    ],
                stage_fit: [0.55, 0.9, 0.95],
            },
            CompDef {
                name: "爵士金克丝", tier: "T0",
                breaks: &["爵士乐", "9+ 非单人羁绊(解锁史密奇)", "音乐制作人"],
                aug_tags: &["战力", "羁绊", "刷新"],
                key_hexes: &["zzJueshi", "refreshExe", "zzYinyue", "zzBianwu"],
                cores: &[
                    CoreDef { u: "金克丝", role: "C", items: &["lastwhisper", "guinsoosrageblade", "infinityedge"] },
                    CoreDef { u: "梅尔", role: "S", items: &["hextechgunblade", "bluebuff"] },
                    CoreDef { u: "盖伦", role: "T", items: &["bramblevest", "warmogsarmor"] },
                ],
                note: "7级给离子火花/音乐制作人棋子带3装解锁金克丝；9级激活9羁绊解锁史密奇",
                roster: &[
                    ("金克丝", "4费", "core", "主C·追三目标"),
                    ("梅尔", "4费", "core", "副C·法系输出"),
                    ("盖伦", "4费", "core", "主坦·合成器浪潮前排"),
                    ("卢锡安", "2费", "fill", "爵士乐+音乐制作人·触发羁绊"),
                    ("娑娜", "7费", "fill", "后期补充·合奏"),
                    ("蕾欧娜", "4费", "trans", "中期前排·护卫"),
                    ("崔丝塔娜", "2费", "trans", "前期过渡·音乐制作人"),
                    ("纳什男爵", "7费", "fill", "后期前排补充"),
                    ],
                stage_fit: [0.7, 0.9, 0.85],
            },
            CompDef {
                name: "高能流行萨勒芬妮", tier: "T1",
                breaks: &["高能流行 5", "编舞师 3"],
                aug_tags: &["刷新", "战力", "经济"],
                key_hexes: &["refreshExe", "staffCraft", "didiBlock", "prismTicket"],
                cores: &[
                    CoreDef { u: "萨勒芬妮", role: "C", items: &["archangelsstaff", "rabadonsdeathcap", "bluebuff"] },
                    CoreDef { u: "可酷伯", role: "T", items: &["bramblevest", "dragonsclaw", "sunfirecape"] },
                    CoreDef { u: "璐璐/崔丝塔娜", role: "S", items: &["nashorstooth", "guinsoosrageblade"] },
                ],
                note: "优先刷新.exe/杖之工匠/嘀嘀街区/棱彩门票；低费三星过渡",
                roster: &[
                    ("萨勒芬妮", "2费", "core", "主C·追三目标"),
                    ("可酷伯", "1费", "core", "主坦"),
                    ("璐璐", "2费", "core", "副C·与崔丝塔娜二选一"),
                    ("崔丝塔娜", "2费", "trans", "前期过渡·追三·带攻速装"),
                    ("阿狸", "4费", "fill", "凑编舞师 3"),
                    ("提莫", "5费", "fill", "高能流行补充·7级上"),
                    ("塔里克", "1费", "trans", "前期前排"),
                    ],
                stage_fit: [0.75, 0.85, 0.8],
            },
            CompDef {
                name: "护卫狗头(大天使)", tier: "T1",
                breaks: &["护卫", "古典乐"],
                aug_tags: &["经济", "战力", "羁绊"],
                key_hexes: &["zzHuwei", "zzZhuzai"],
                cores: &[
                    CoreDef { u: "内瑟斯(狗头)", role: "C", items: &["archangelsstaff", "warmogsarmor", "dragonsclaw"] },
                    CoreDef { u: "烈娜塔", role: "S", items: &["rabadonsdeathcap", "jeweledgauntlet"] },
                    CoreDef { u: "蕾欧娜", role: "T", items: &["gargoylestoneplate", "sunfirecape"] },
                ],
                note: "护卫转职给盖伦/前排；大天使是狗头核心",
                roster: &[
                    ("内瑟斯(狗头)", "2费", "core", "主C·大天使必做"),
                    ("烈娜塔", "2费", "core", "副C·古典乐/编舞师输出"),
                    ("蕾欧娜", "4费", "core", "主坦·护卫"),
                    ("贾克斯", "2费", "fill", "凑护卫·前排"),
                    ("烬", "4费", "fill", "凑古典乐·安可补充"),
                    ("璐璐", "2费", "trans", "前期过渡·编舞师挂件"),
                    ("纳什男爵", "7费", "fill", "后期前排补充"),
                    ],
                stage_fit: [0.6, 0.85, 0.85],
            },
            CompDef {
                name: "K/DA 阿卡丽", tier: "T1",
                breaks: &["K/DA 12独特星级", "编舞师"],
                aug_tags: &["羁绊", "战力"],
                key_hexes: &["zzKda", "pearls", "zzBianwu"],
                cores: &[
                    CoreDef { u: "阿卡丽(K/DA)", role: "C", items: &["infinityedge", "bloodthirster", "quicksilver"] },
                    CoreDef { u: "阿狸", role: "S", items: &["jeweledgauntlet", "rabadonsdeathcap"] },
                    CoreDef { u: "蕾欧娜", role: "T", items: &["protectorsvow", "gargoylestoneplate"] },
                ],
                note: "星级总和21星触发K/DA新曲；阿卡丽需要AD刺客三件套",
                roster: &[
                    ("阿卡丽", "5费", "core", "主C·AD刺客三件套"),
                    ("阿狸", "4费", "core", "副C·K/DA/编舞师"),
                    ("蕾欧娜", "4费", "core", "主坦·护卫"),
                    ("辛德拉", "3费", "fill", "凑编舞师"),
                    ("璐璐", "2费", "fill", "K/DA星级拼图"),
                    ("卡莎", "3费", "fill", "K/DA星级拼图·凑21星"),
                    ("纳什男爵", "7费", "fill", "后期补充·9级上"),
                    ],
                stage_fit: [0.5, 0.8, 0.9],
            },
            CompDef {
                name: "心之钢 厄斐琉斯", tier: "T1.5",
                breaks: &["心之钢 7", "主宰 2"],
                aug_tags: &["经济", "羁绊", "装备"],
                key_hexes: &["zzXin", "tourXin", "treasureBag"],
                cores: &[
                    CoreDef { u: "厄斐琉斯", role: "C", items: &["giantslayer", "lastwhisper", "infinityedge"] },
                    CoreDef { u: "约里克", role: "T", items: &["titansresolve", "bramblevest"] },
                    CoreDef { u: "赛娜", role: "S", items: &["morellonomicon", "nashorstooth"] },
                ],
                note: "棱彩巡演任务给心之钢资源；靠心之钢回血打后期",
                roster: &[
                    ("厄斐琉斯", "5费", "core", "主C·物理三件套"),
                    ("约里克", "4费", "core", "主坦"),
                    ("赛娜", "3费", "core", "副C·追三可选"),
                    ("奎桑提", "3费", "trans", "前期前排·心之钢/护卫"),
                    ("伊泽瑞尔", "2费", "trans", "前期过渡·心之钢"),
                    ("永恩", "4费", "fill", "凑心之钢 7"),
                    ("凯隐", "1费", "fill", "心之钢·前期挂件"),
                    ],
                stage_fit: [0.65, 0.8, 0.9],
            },
            CompDef {
                name: "合奏娑娜(7费后期)", tier: "T2",
                breaks: &["合奏", "音乐制作人"],
                aug_tags: &["经济", "羁绊", "战力"],
                key_hexes: &["zzYinyue", "compound", "prismTicket"],
                cores: &[
                    CoreDef { u: "娑娜(7费)", role: "C", items: &["archangelsstaff", "rabadonsdeathcap", "jeweledgauntlet"] },
                    CoreDef { u: "洛(7费)", role: "S", items: &["protectorsvow", "titansresolve"] },
                    CoreDef { u: "纳什男爵", role: "T", items: &["warmogsarmor", "dragonsclaw"] },
                ],
                note: "经济海克斯+速9追7费巨星；娑娜额外攻速转法强",
                roster: &[
                    ("娑娜(7费)", "7费", "core", "主C·速9目标"),
                    ("洛(7费)", "7费", "core", "副C·编舞师"),
                    ("纳什男爵", "7费", "core", "主坦"),
                    ("卢锡安", "2费", "trans", "中期过渡·音乐制作人"),
                    ("厄运小姐", "5费", "fill", "音乐制作人·补充"),
                    ("盖伦", "4费", "fill", "前排补充·编舞师"),
                    ("阿狸", "4费", "fill", "凑编舞师"),
                    ],
                stage_fit: [0.35, 0.6, 0.95],
            },
        ]
    })
}

/* ═══════════════════════════════════════════════════════════════
   ▌引擎区
   ═══════════════════════════════════════════════════════════════ */

#[derive(Deserialize, Serialize, Clone)]
pub struct GameState {
    pub items: HashMap<String, u32>,
    pub chosen: Vec<String>,
    pub pending: Vec<String>,
    pub stage: String,
    pub streak: String,
    /// 已持有的成品装备（item key，如 "deathblade"=死亡之刃）：组件已消耗，需求按已满足计
    #[serde(default)]
    pub crafted: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct ItemStateOut {
    pub name: String,
    pub state: String, // ok / half / none
    pub recipe: String,
    pub icon: String,
}

#[derive(Serialize, Clone)]
pub struct CoreOut {
    pub u: String,
    pub role_label: String,
    pub items: Vec<ItemStateOut>,
}

#[derive(Serialize, Clone)]
pub struct CompOut {
    pub name: String,
    pub tier: String,
    pub breaks: Vec<String>,
    pub total: i64,
    pub hex_pts: i64,
    pub key_pts: i64,
    pub item_pts: i64,
    pub stage_pts: i64,
    pub cores: Vec<CoreOut>,
    pub roster: Vec<RosterOut>,
    pub note: String,
}

#[derive(Serialize, Clone)]
pub struct PartOut {
    pub k: String,
    pub v: i64,
    pub d: String,
}

#[derive(Serialize, Clone)]
pub struct AugOut {
    pub name: String,
    pub tier: String,
    pub total: i64,
    pub parts: Vec<PartOut>,
    pub top: bool,
    pub icon: String,
    pub desc: String,
}

#[derive(Serialize, Clone)]
pub struct PickupOut {
    pub id: String,
    pub name: String,
    pub emoji: String,
    pub color: String,
    pub reason: String,
}

#[derive(Serialize, Clone)]
pub struct CraftEntry {
    pub k: String,
    pub name: String,
    pub who: String,
    pub recipe: String,
    pub icon: String,
}

#[derive(Serialize, Clone)]
pub struct CraftHalf {
    pub name: String,
    pub who: String,
    pub miss: String,
    pub recipe: String,
    pub icon: String,
}

#[derive(Serialize, Clone)]
pub struct CraftOut {
    pub now: Vec<CraftEntry>,
    pub half: Vec<CraftHalf>,
}

#[derive(Serialize, Clone)]
pub struct Recommendation {
    pub has_input: bool,
    pub comps: Vec<CompOut>,
    pub augs: Vec<AugOut>,
    pub pickup: Vec<PickupOut>,
    pub craft: CraftOut,
    pub shovel_tip: String,
}

fn held_basics(state: &GameState) -> HashMap<String, u32> {
    state
        .items
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| (k.clone(), *n))
        .collect()
}

fn basics_count(state: &GameState) -> u32 {
    BASIC_ORDER.iter().map(|b| state.items.get(*b).copied().unwrap_or(0)).sum()
}

fn can_craft(item_id: &str, supply: &HashMap<String, u32>) -> bool {
    let it = match items().get(item_id) {
        Some(i) => i,
        None => return false,
    };
    it.c.iter().all(|b| supply.get(*b).copied().unwrap_or(0) >= 1)
}

fn missing_for(item_id: &str, supply: &HashMap<String, u32>) -> Vec<&'static str> {
    let it = match items().get(item_id) {
        Some(i) => i,
        None => return vec![],
    };
    it.c.iter().filter(|b| supply.get(**b).copied().unwrap_or(0) < 1).copied().collect()
}

fn stage_band(stage: &str) -> &'static str {
    let major: u32 = stage
        .split('-')
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    if major <= 2 {
        "early"
    } else if major <= 4 {
        "mid"
    } else {
        "late"
    }
}

fn band_cn(band: &str) -> &'static str {
    match band {
        "early" => "前期",
        "mid" => "中期",
        _ => "后期",
    }
}

fn comp_score(c: &CompDef, state: &GameState) -> (i64, i64, i64, i64, i64) {
    // (total, hex_pts, key_pts, item_pts, stage_pts)
    let mut chosen_tags: HashSet<&str> = HashSet::new();
    for id in &state.chosen {
        if let Some(a) = augments().get(id.as_str()) {
            for t in a.tags {
                chosen_tags.insert(t);
            }
        }
    }
    let mut hex_pts: i64 = 0;
    for t in chosen_tags.iter() {
        if c.aug_tags.contains(t) {
            hex_pts += 12;
        }
    }
    hex_pts += state.chosen.len() as i64 * 3;

    let mut key_pts: i64 = 0;
    for id in c.key_hexes {
        if state.chosen.iter().any(|x| x == id) {
            key_pts += 10;
        }
    }

    let supply = held_basics(state);
    let mut want = 0i64;
    let mut have = 0i64;
    let mut half = 0i64;
    for core in c.cores {
        for it in core.items {
            want += 1;
            // 已持有该成装（直接录入成品）视为完全满足
            if state.crafted.iter().any(|x| x == *it) || can_craft(it, &supply) {
                have += 1;
            } else if missing_for(it, &supply).len() == 1 {
                half += 1;
            }
        }
    }
    let mut item_pts: i64 = 0;
    if want > 0 {
        item_pts = ((have as f64 + half as f64 * 0.5) / want as f64 * 30.0) as i64;
    }
    let item_pts2 = ((basics_count(state) as f64 * 1.2).min(12.0)) as i64;
    let item_pts_total = item_pts + item_pts2;

    let band = stage_band(&state.stage);
    let idx = match band {
        "early" => 0,
        "mid" => 1,
        _ => 2,
    };
    let stage_pts = (c.stage_fit[idx] * 18.0) as i64;

    let total = ((hex_pts + key_pts + item_pts_total + stage_pts) as f64)
        .round() as i64;
    (total.min(100), hex_pts, key_pts, item_pts_total, stage_pts)
}

fn augment_score(id: &str, state: &GameState) -> (i64, Vec<PartOut>) {
    let a = augments().get(id).expect("augment must exist");
    let mut parts: Vec<PartOut> = Vec::new();
    let mut score: f64 = 0.0;

    // 1. 基础强度
    let base = a.base_t * 4.0;
    score += base;
    let tier_cn = match a.tier {
        "silver" => "银",
        "gold" => "金",
        _ => "彩",
    };
    parts.push(PartOut {
        k: "基础强度".into(),
        v: base.round() as i64,
        d: format!("{}色基准 {}/10", tier_cn, a.base_t),
    });

    // 2. 阵容契合
    let comps = comps();
    let mut ranked: Vec<(&CompDef, i64)> = comps.iter().map(|c| (c, comp_score(c, state).0)).collect();
    ranked.sort_by(|x, y| y.1.cmp(&x.1));
    let best = ranked[0].0;

    let mut chosen_tags: HashSet<&str> = HashSet::new();
    for cid in &state.chosen {
        if let Some(ca) = augments().get(cid.as_str()) {
            for t in ca.tags {
                chosen_tags.insert(t);
            }
        }
    }
    let mut comp_fit: f64 = 0.0;
    for t in best.aug_tags {
        if a.tags.contains(t) {
            comp_fit += 9.0;
        }
    }
    if best.key_hexes.contains(&id) {
        comp_fit += 12.0;
    } else if let Some(tr) = a.key {
        // 官方条目按羁绊名匹配（如「真实伤害之魂」命中 key_hexes 中转职纹章的 key）
        let comp_traits: HashSet<&str> = best
            .key_hexes
            .iter()
            .filter_map(|k| augments().get(*k).and_then(|x| x.key))
            .collect();
        if comp_traits.contains(tr) {
            comp_fit += 12.0;
        }
    }
    for t in chosen_tags.iter() {
        if a.tags.contains(t) {
            comp_fit += 3.0;
        }
    }
    let capped = comp_fit.min(30.0);
    score += capped;
    if comp_fit > 0.0 {
        parts.push(PartOut {
            k: "阵容契合".into(),
            v: capped.round() as i64,
            d: format!("与「{}」方向及已选海克斯的匹配", best.name),
        });
    } else {
        parts.push(PartOut {
            k: "阵容契合".into(),
            v: 0,
            d: "与当前阵容方向关联弱".into(),
        });
    }

    // 3. 装备契合
    let nb = basics_count(state);
    let mut eq_fit: f64 = 0.0;
    if a.tags.contains(&"装备") {
        if nb >= 4 {
            eq_fit += 8.0;
        }
        if nb == 0 {
            eq_fit += 4.0;
        }
    }
    if a.tags.contains(&"战力") && nb <= 2 {
        eq_fit += 5.0;
    }
    if a.tags.contains(&"经济") && nb <= 1 {
        eq_fit += 3.0;
    }
    score += eq_fit;
    if eq_fit > 0.0 {
        parts.push(PartOut {
            k: "装备契合".into(),
            v: eq_fit as i64,
            d: format!("当前持有 {} 件基础装", nb),
        });
    }

    // 4. 阶段适配
    let band = stage_band(&state.stage);
    let mut st_fit: f64 = 0.0;
    if a.stage == "any" {
        st_fit = 6.0;
    } else if a.stage == band {
        st_fit = 10.0;
    } else if (a.stage == "early" && band == "mid")
        || (a.stage == "mid" && (band == "early" || band == "late"))
    {
        st_fit = 4.0;
    }
    if state.streak == "win" && a.tags.contains(&"连胜") {
        st_fit += 6.0;
    }
    if state.streak == "lose" && a.tags.contains(&"经济") {
        st_fit += 6.0;
    }
    score += st_fit;
    let streak_note = match state.streak.as_str() {
        "win" => "·连胜",
        "lose" => "·连败",
        _ => "",
    };
    parts.push(PartOut {
        k: "阶段适配".into(),
        v: st_fit as i64,
        d: format!("{}（{}）{}", state.stage, band_cn(band), streak_note),
    });

    // 5. 协同/冲突
    let mut syn: f64 = 0.0;
    for cid in &state.chosen {
        if cid == id {
            continue;
        }
        if let Some(ca) = augments().get(cid.as_str()) {
            if let (Some(ck), Some(ak)) = (ca.key, a.key) {
                if ck == ak {
                    syn += 6.0;
                }
            }
            if a.tags.contains(&"羁绊") && ca.tags.contains(&"羁绊") {
                syn -= 4.0;
            }
        }
    }
    score += syn;
    if syn != 0.0 {
        parts.push(PartOut {
            k: "协同/冲突".into(),
            v: syn as i64,
            d: "与已选海克斯联动".into(),
        });
    }

    (score.round().clamp(0.0, 100.0) as i64, parts)
}

fn equipment_advice(state: &GameState) -> Vec<PickupOut> {
    let supply = held_basics(state);
    let mut ranked: Vec<(&CompDef, i64)> =
        comps().iter().map(|c| (c, comp_score(c, state).0)).collect();
    ranked.sort_by(|x, y| y.1.cmp(&x.1));

    let mut need: HashMap<&str, f64> = HashMap::new();
    let mut reason_for: HashMap<&str, Vec<String>> = HashMap::new();
    for (c, s) in ranked.iter().take(3) {
        let w = *s as f64 / 100.0;
        for core in c.cores {
            for it in core.items {
                // 已持有成装的棋子装不再产生拾取需求（组件已消耗在成装里）
                if state.crafted.iter().any(|x| x == *it) {
                    continue;
                }
                if let Some(idf) = items().get(*it) {
                    for b in idf.c {
                        *need.entry(b).or_insert(0.0) += w;
                        let v = reason_for.entry(b).or_default();
                        let r = format!("{}的{}", core.u, idf.n);
                        if !v.contains(&r) {
                            v.push(r);
                        }
                    }
                }
            }
        }
    }

    let mut pickup: Vec<(f64, &str, String)> = Vec::new();
    for b in BASIC_ORDER.iter() {
        // 铲子/锅子只用于纹章与冠冕，不产生常规拾取需求
        if *b == "shovel" || *b == "pan" {
            continue;
        }
        let raw = need.get(*b).copied().unwrap_or(0.0);
        let sup = supply.get(*b).copied().unwrap_or(0) as f64;
        let gap = (raw - sup.min(raw)).max(0.0);
        if gap > 0.001 {
            let reasons = reason_for.get(*b).map(|v| {
                v.iter().take(2).cloned().collect::<Vec<_>>().join("、")
            }).unwrap_or_default();
            pickup.push((gap, b, reasons));
        }
    }
    pickup.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    pickup.truncate(5);

    if pickup.is_empty() {
        return vec![
            PickupOut {
                id: "sword".into(),
                name: basics()["sword"].n.into(),
                emoji: basics()["sword"].e.into(),
                color: basics()["sword"].c.into(),
                reason: "无明确阵容：大剑通用性最高".into(),
            },
            PickupOut {
                id: "bow".into(),
                name: basics()["bow"].n.into(),
                emoji: basics()["bow"].e.into(),
                color: basics()["bow"].c.into(),
                reason: "无明确阵容：弓适配物理/攻速双C位".into(),
            },
        ];
    }

    pickup
        .into_iter()
        .map(|(_, b, reason)| PickupOut {
            id: b.into(),
            name: basics()[b].n.into(),
            emoji: basics()[b].e.into(),
            color: basics()[b].c.into(),
            reason,
        })
        .collect()
}

fn craft_advice(state: &GameState) -> (Vec<CraftEntry>, Vec<CraftHalf>) {
    let supply = held_basics(state);
    let mut ranked: Vec<(&CompDef, i64)> =
        comps().iter().map(|c| (c, comp_score(c, state).0)).collect();
    ranked.sort_by(|x, y| y.1.cmp(&x.1));
    let best = ranked[0].0;

    let mut now = Vec::new();
    let mut half = Vec::new();
    for core in best.cores {
        for it in core.items {
            // 已持有成装不再提示合成
            if state.crafted.iter().any(|x| x == *it) {
                continue;
            }
            let idf = match items().get(*it) {
                Some(i) => i,
                None => continue,
            };
            let recipe = idf
                .c
                .iter()
                .map(|b| basics()[*b].n)
                .collect::<Vec<_>>()
                .join("+");
            if can_craft(it, &supply) {
                now.push(CraftEntry {
                    k: (*it).to_string(),
                    name: idf.n.into(),
                    who: core.u.into(),
                    recipe,
                    icon: idf.icon.into(),
                });
            } else {
                let miss = missing_for(it, &supply);
                if miss.len() == 1 {
                    half.push(CraftHalf {
                        name: idf.n.into(),
                        who: core.u.into(),
                        miss: basics()[miss[0]].n.into(),
                        recipe,
                        icon: idf.icon.into(),
                    });
                }
            }
        }
    }
    (now, half)
}

fn item_state(item_id: &str, supply: &HashMap<String, u32>, crafted: &[String]) -> ItemStateOut {
    let idf = items().get(item_id).expect("item must exist");
    let recipe = idf
        .c
        .iter()
        .map(|b| basics()[*b].n)
        .collect::<Vec<_>>()
        .join(" + ");
    // 已录入成装：视为已持有
    if crafted.iter().any(|x| x == item_id) {
        return ItemStateOut {
            name: idf.n.into(),
            state: "held".into(),
            recipe,
            icon: idf.icon.into(),
        };
    }
    let st = if can_craft(item_id, supply) {
        "ok"
    } else if missing_for(item_id, supply).len() == 1 {
        "half"
    } else {
        "none"
    };
    ItemStateOut {
        name: idf.n.into(),
        state: st.into(),
        recipe,
        icon: idf.icon.into(),
    }
}

pub fn recommend_impl(state: &GameState) -> Recommendation {
    let has_input = !state.chosen.is_empty() || basics_count(state) > 0;
    let supply = held_basics(state);

    // 阵容推荐
    let mut ranked: Vec<(&CompDef, i64, i64, i64, i64, i64)> = comps()
        .iter()
        .map(|c| {
            let (t, h, k, i, s) = comp_score(c, state);
            (c, t, h, k, i, s)
        })
        .collect();
    ranked.sort_by(|x, y| y.1.cmp(&x.1));

    let comps_out: Vec<CompOut> = ranked
        .iter()
        .take(3)
        .map(|(c, t, h, k, i, s)| CompOut {
            name: c.name.into(),
            tier: c.tier.into(),
            breaks: c.breaks.iter().map(|b| b.to_string()).collect(),
            total: *t,
            hex_pts: *h,
            key_pts: *k,
            item_pts: *i,
            stage_pts: *s,
            cores: c
                .cores
                .iter()
                .map(|core| CoreOut {
                    u: core.u.into(),
                    role_label: match core.role {
                        "C" => "主C".into(),
                        "S" => "副C".into(),
                        _ => "主坦".into(),
                    },
                    items: core.items.iter().map(|it| item_state(it, &supply, &state.crafted)).collect(),
                })
                .collect(),
            roster: c
                .roster
                .iter()
                .map(|(n, cost, kind, note)| RosterOut {
                    name: n.to_string(),
                    cost: cost.to_string(),
                    kind: kind.to_string(),
                    note: note.to_string(),
                })
                .collect(),
            note: c.note.into(),
        })
        .collect();

    // 待选海克斯评分
    let mut augs: Vec<(i64, String, String, Vec<PartOut>, String, String)> = Vec::new();
    for id in &state.pending {
        if augments().contains_key(id.as_str()) {
            let (total, parts) = augment_score(id, state);
            let a = augments().get(id.as_str()).unwrap();
            augs.push((total, a.n.into(), a.tier.into(), parts, a.icon.into(), a.desc.into()));
        }
    }
    augs.sort_by(|x, y| y.0.cmp(&x.0));
    let augs_out: Vec<AugOut> = augs
        .into_iter()
        .enumerate()
        .map(|(i, (total, name, tier, parts, icon, desc))| AugOut {
            name,
            tier,
            total,
            parts,
            top: i == 0,
            icon,
            desc,
        })
        .collect();

    let pickup = if has_input { equipment_advice(state) } else { Vec::new() };
    let (now, half) = craft_advice(state);

    let shovel_tip = if supply.get("shovel").copied().unwrap_or(0) > 0 {
        let best = comps_out
            .first()
            .map(|c| (c.name.clone(), c.breaks.first().cloned().unwrap_or_default()))
            .unwrap_or_default();
        format!(
            "🥄 持有金铲铲：铲 + 散件可合成羁绊纹章。当前最优方向「{}」→ 优先考虑铲+散件转职（{}方向）",
            best.0, best.1
        )
    } else {
        String::new()
    };

    Recommendation {
        has_input,
        comps: comps_out,
        augs: augs_out,
        pickup,
        craft: CraftOut { now, half },
        shovel_tip,
    }
}

#[tauri::command]
pub fn recommend(state: GameState) -> Result<Recommendation, String> {
    Ok(recommend_impl(&state))
}

#[derive(Serialize, Clone)]
pub struct AugBrief {
    pub k: String,
    pub n: String,
    pub tier: String,
    pub icon: String,
    pub desc: String,
}

/// 全量装备清单（供 UI「已持有装备」选择器）：成装 / 神器 / 光明版 / 辅助装 / 专属
#[derive(Serialize, Clone)]
pub struct ItemBrief {
    pub k: String,
    pub n: String,
    pub cat: String,
    pub icon: String,
    pub recipe: String,
    pub desc: String,
}

#[tauri::command]
pub fn items_list() -> Vec<ItemBrief> {
    let mut out: Vec<ItemBrief> = crate::items_db::ITEMS_DB
        .iter()
        .map(|r| ItemBrief {
            k: r.k.to_string(),
            n: r.n.to_string(),
            cat: r.cat.to_string(),
            icon: r.icon.to_string(),
            recipe: r
                .c
                .iter()
                .map(|b| basics()[b].n)
                .collect::<Vec<_>>()
                .join(" + "),
            desc: r.desc.to_string(),
        })
        .collect();
    let ord = |c: &str| match c {
        "craft" => 0,
        "artifact" => 1,
        "radiant" => 2,
        "support" => 3,
        _ => 4,
    };
    out.sort_by(|x, y| ord(&x.cat).cmp(&ord(&y.cat)).then(x.n.cmp(&y.n)));
    out
}

/// 一键合成：消耗背包散件、成品加入已持有。
/// 语义约定：合成成功后作为材料的散件从背包中删除（避免散件残留/重复消耗）；
/// 材料不足或已持有该成装的 key 自动跳过，不产生误删。
#[derive(Serialize, Clone)]
pub struct CraftReport {
    pub state: GameState,
    pub applied: Vec<String>,
    pub skipped: Vec<String>,
}

#[tauri::command]
pub fn apply_craft(state: GameState, keys: Vec<String>) -> CraftReport {
    let mut supply = held_basics(&state);
    let mut crafted = state.crafted.clone();
    let mut inv = state.items.clone();
    let mut applied = Vec::new();
    let mut skipped = Vec::new();

    for k in keys {
        if crafted.iter().any(|x| *x == k) {
            skipped.push(k);
            continue;
        }
        let idf = match items().get(k.as_str()) {
            Some(i) => i,
            None => {
                skipped.push(k);
                continue;
            }
        };
        // 同种散件可能在配方中出现两次（如死亡之刃 = 剑+剑），按出现次数校验与扣除
        let mut need: HashMap<&str, u32> = HashMap::new();
        for b in idf.c {
            *need.entry(b).or_insert(0) += 1;
        }
        if !need.iter().all(|(b, n)| supply.get(*b).copied().unwrap_or(0) >= *n) {
            skipped.push(k);
            continue;
        }
        for (b, n) in need {
            let left = supply.get_mut(b).unwrap();
            *left -= n;
            if *left == 0 {
                inv.remove(b);
            } else {
                inv.insert(b.to_string(), *left);
            }
        }
        crafted.push(k.clone());
        applied.push(k);
    }

    CraftReport {
        state: GameState {
            items: inv,
            chosen: state.chosen.clone(),
            pending: state.pending.clone(),
            stage: state.stage.clone(),
            streak: state.streak.clone(),
            crafted,
        },
        applied,
        skipped,
    }
}

/// 全量海克斯清单（供 UI 选择器：名称/品级/官方图标/描述）
#[tauri::command]
pub fn augments_list() -> Vec<AugBrief> {    let mut out: Vec<AugBrief> = augments()
        .iter()
        .map(|(k, a)| AugBrief {
            k: k.to_string(),
            n: a.n.to_string(),
            tier: a.tier.to_string(),
            icon: a.icon.to_string(),
            desc: a.desc.to_string(),
        })
        .collect();
    out.sort_by(|x, y| {
        let ord = |t: &str| match t { "prism" => 0, "gold" => 1, _ => 2 };
        ord(&x.tier).cmp(&ord(&y.tier)).then(x.n.cmp(&y.n))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_augments_db_merged() {
        let m = augments();
        // 手写 22+ 条 + 官方全量 350 条，重名已去重
        assert!(m.len() >= 350, "合并后海克斯库应 ≥ 350 条，实际 {}", m.len());
        let with_icon = m.values().filter(|a| !a.icon.is_empty()).count();
        assert!(with_icon >= 300, "应有 300+ 条带官方图标，实际 {}", with_icon);
        // 官方条目按 key 可查
        assert!(m.contains_key("DA_AdvancedLoan"));
        // 手写精调条目保留原 key 与图标回填
        let zhen = m.get("zzZhen").expect("curated zzZhen must exist");
        assert_eq!(zhen.n, "真实伤害纹章");
    }

    #[test]
    fn test_items_have_icons() {
        let m = items();
        // 目录完全来自官方 S19 equip.js：55 件可合成成装全部带官方图标
        assert!(m.len() >= 55, "可合成成装应 ≥ 55 件（官方目录），实际 {}", m.len());
        let with_icon = m.values().filter(|i| !i.icon.is_empty()).count();
        assert_eq!(with_icon, m.len(), "每件成装都必须有官方图标");
        assert!(!m.get("deathblade").unwrap().icon.is_empty(), "死亡之刃应有官方图标");
        assert!(!m.get("bramblevest").unwrap().icon.is_empty(), "棘刺背心应有官方图标");
        // 基础装 10 件（含金锅锅）全部带官方图标
        assert_eq!(basics().len(), 10, "S19 基础装应有 10 件（含金锅锅）");
        for b in BASIC_ORDER.iter() {
            assert!(!basics()[b].i.is_empty(), "基础装 {} 应有官方图标", basics()[b].n);
        }
        // 全量目录覆盖：神器/光明版/辅助装
        let db = crate::items_db::ITEMS_DB;
        assert!(db.len() >= 120, "全量装备目录应 ≥ 120 条，实际 {}", db.len());
        assert!(db.iter().any(|r| r.cat == "artifact" && r.n == "三相之力"), "三相之力应作为神器收录");
        assert!(db.iter().any(|r| r.cat == "radiant"), "应收录光明版装备");
        assert!(db.iter().any(|r| r.cat == "support" && r.n == "兹若特传送门"), "辅助装应收录传送门");
    }

    #[test]
    fn test_roster_in_output() {
        let st = GameState {
            items: [("sword".to_string(), 1u32), ("bow".to_string(), 1)].into_iter().collect(),
            chosen: vec!["zzZhen".to_string()],
            pending: vec![],
            stage: "3-2".to_string(),
            streak: "win".to_string(),
            crafted: vec![],
        };
        let r = recommend_impl(&st);
        assert!(!r.comps.is_empty());
        for c in &r.comps {
            assert!(!c.roster.is_empty(), "每套阵容都必须带卡牌清单");
            assert!(c.roster.iter().any(|x| x.kind == "core"), "清单必须含核心卡");
            assert!(c.roster.iter().any(|x| x.kind == "trans" || x.kind == "fill"));
        }
        // 首推阵容的清单应含其主C
        let best = &r.comps[0];
        let mainc = comps().iter().find(|c| c.name == best.name)
            .expect("best comp must exist").cores[0].u.to_string();
        assert!(best.roster.iter().any(|x| x.name == mainc), "卡牌清单应包含主C");
    }

    #[test]
    fn test_crafted_item_counts_as_satisfied() {
        // 空 supply（散件全为 0），录入成装死亡之刃（S19 剑+剑）
        let empty: HashMap<String, u32> = HashMap::new();
        let crafted = vec!["deathblade".to_string()];
        let out = item_state("deathblade", &empty, &crafted);
        assert_eq!(out.state, "held", "已录入成装应标记为 held");
        assert_eq!(item_state("deathblade", &empty, &[]).state, "none", "无散件且无成装应为 none");

        // 阵容评分：成装持有后 have 计数应上升（item_pts 增加）
        let mk = |crafted: Vec<String>| GameState {
            items: HashMap::new(),
            chosen: vec![],
            pending: vec![],
            stage: "3-2".to_string(),
            streak: "none".to_string(),
            crafted,
        };
        let base = comp_score(&comps()[0], &mk(vec![]));
        let with_crafted = comp_score(&comps()[0], &mk(vec!["deathblade".to_string()]));
        assert!(with_crafted.3 > base.3, "持有成装后装备契合分应上升: {} -> {}", base.3, with_crafted.3);

        // 拾取优先级：死亡之刃组件（sword×2）的需求应被剔除
        let adv_crafted = equipment_advice(&mk(vec!["deathblade".to_string()]));
        let adv_base = equipment_advice(&mk(vec![]));
        assert!(
            adv_crafted.iter().all(|p| !p.reason.contains("死亡之刃")),
            "持有成装后拾取理由不应再提及该成装: {:?}",
            adv_crafted.iter().map(|p| p.reason.clone()).collect::<Vec<_>>()
        );
        assert!(
            adv_base.iter().any(|p| p.reason.contains("死亡之刃")),
            "未持有成装时拾取理由应包含核心成装需求"
        );
    }

    #[test]
    fn test_apply_craft_consumes_components() {
        let mk_state = |sword: u32| GameState {
            items: if sword > 0 {
                vec![("sword".to_string(), sword)].into_iter().collect()
            } else {
                HashMap::new()
            },
            chosen: vec![],
            pending: vec![],
            stage: "3-2".to_string(),
            streak: "none".to_string(),
            crafted: vec![],
        };
        // 剑×2 → 死亡之刃：合成成功，散件应被消耗删除
        let r = apply_craft(mk_state(2), vec!["deathblade".to_string()]);
        assert_eq!(r.applied, vec!["deathblade"]);
        assert!(r.skipped.is_empty());
        assert!(r.state.items.get("sword").is_none(), "合成后散件应被消耗删除");
        assert!(r.state.crafted.contains(&"deathblade".to_string()));
        // 剑×1 材料不足：跳过，散件不得被误删
        let r2 = apply_craft(mk_state(1), vec!["deathblade".to_string()]);
        assert!(r2.applied.is_empty());
        assert_eq!(r2.skipped, vec!["deathblade"]);
        assert_eq!(r2.state.items.get("sword").copied(), Some(1), "材料不足时散件不得被误删");
        // 已持有该成装：跳过，不再重复合成
        let mut st = mk_state(2);
        st.crafted = vec!["deathblade".to_string()];
        let r3 = apply_craft(st, vec!["deathblade".to_string()]);
        assert!(r3.applied.is_empty());
        assert_eq!(r3.state.items.get("sword").copied(), Some(2), "已持有时散件不得被消耗");
    }
}
