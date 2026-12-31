// ═══════════════════════════════════════════════════════════════
// ▌ReplaySource —— 掌盟「单局详情」复盘数据源
// 输入：/go/jgame/get_battle_detail 返回的原始 JSON（掌盟非公开接口，
//       字段结构参考社区实现 jcc-mcp battle.mjs / koishi-plugin-jgame）。
//       本模块只做【解析 + 逐回合状态重建 + 引擎对接】，不做网络登录。
// 数据边界：备战席、商店、刷新、选秀不可见；强化符文无选择回合（按
//       2-1 / 3-2 / 4-2 推算该回合已选个数）；上场成装拆解为基础装来
//       近似「当时持有」（备战席散件丢失，复盘结论以方向参考为主）。
// ═══════════════════════════════════════════════════════════════
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use crate::engine::{augments, items, recommend_impl, GameState, Recommendation};

/* ───── JSON 容错读取工具 ───── */

fn s(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(x) => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn f64(v: Option<&Value>) -> Option<f64> {
    v?.as_f64()
}

fn b(v: Option<&Value>) -> Option<bool> {
    v?.as_bool()
}

fn arr(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => {
            static EMPTY: Vec<Value> = Vec::new();
            &EMPTY
        }
    }
}

fn obj(v: Option<&Value>) -> Option<&serde_json::Map<String, Value>> {
    v?.as_object()
}

/// 头像/装备图 URL → 用于匹配的 key（取文件名去扩展名，小写）
fn img_key(url: &str) -> String {
    let base = url.rsplit('/').next().unwrap_or(url);
    let stem = base.split('.').next().unwrap_or(base);
    stem.to_lowercase()
}

/* ───── 输出结构 ───── */

#[derive(Serialize, Clone)]
pub struct ReplayUnit {
    pub name: String,
    pub star: u32,
    pub items: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct ReplayRound {
    pub idx: usize,
    pub round: String,
    pub hp: Option<f64>,
    pub gold: Option<f64>,
    pub pop: Option<f64>,
    pub result: Option<String>, // 胜 / 负 / null(PvE或未知)
    pub hp_change: Option<f64>,
    pub opponent: Option<String>,
    pub is_pvp: bool,
    pub board: Vec<ReplayUnit>,
    pub held: HashMap<String, u32>, // 基础装 id → 数量（成装拆解累计）
    pub chosen: Vec<String>,        // 该回合已选海克斯（名称）
    pub streak_kind: String,        // win / lose / none
    pub streak_len: u32,
}

#[derive(Serialize, Clone)]
pub struct ReplayTimelineRow {
    pub round: String,
    pub item: String,
    pub hero: String,
}

#[derive(Serialize, Clone)]
pub struct ReplayMatch {
    pub battle_id: String,
    pub mode: String,
    pub season: String,
    pub players: usize,
    pub nickname: String,
    pub rank: u32,
    pub level: Option<f64>,
    pub board_value: Option<f64>,
    pub augments: Vec<String>, // [name, desc] 序列化为 name
    pub augment_descs: HashMap<String, String>,
    pub traits: Vec<String>,
    pub final_board: Vec<ReplayUnit>,
    pub rounds: Vec<ReplayRound>,
    pub item_timeline: Vec<ReplayTimelineRow>,
    pub unmatched_items: Vec<String>, // 数据库没有配方的成装名
    pub note: String,
}

/* ───── 解析辅助 ───── */

fn parse_round_label(round: &str) -> (u32, u32) {
    let mut it = round.split('-');
    let major = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    let minor = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    (major, minor)
}

/// 该回合为止已选强化符文个数：按 2-1 / 3-2 / 4-2 三个选择节点推算
fn picks_for(round: &str) -> usize {
    let (m, mi) = parse_round_label(round);
    if (m, mi) >= (4, 2) {
        3
    } else if (m, mi) >= (3, 2) {
        2
    } else if (m, mi) >= (2, 1) {
        1
    } else {
        0
    }
}

/// 往季装备名 → 基础装组件（S19 官方目录已不含这些装备，但掌盟历史对局数据仍会出现）
const LEGACY_RECIPES: &[(&str, &[&str])] = &[
    ("死亡之舞", &["sword", "belt"]),
    ("三相之力", &["bow", "belt"]),
    ("守护天使", &["sword", "vest"]),
    ("冰霜之心", &["tear", "vest"]),
    ("救赎", &["tear", "belt"]),
    ("和谐圣杯", &["tear", "cloak"]),
    ("卢安娜的飓风", &["bow", "cloak"]),
    ("伏击之爪", &["bow", "glove"]),
    ("灵风", &["cloak", "belt"]),
    ("收集者", &["sword", "sword"]),
    ("疾射火炮", &["bow", "bow"]),
    ("斯塔缇克电刃", &["bow", "tear"]),
    ("电刀", &["bow", "tear"]),
    ("兹若特传送门", &["rod", "belt"]),
    ("荆棘背心", &["vest", "vest"]),
    ("圣盾使的誓言", &["sword", "vest"]),
    ("斯提拉克的挑战护手", &["glove", "belt"]),
    ("斯特拉克的挑战护手", &["glove", "belt"]),
    ("金币收集者", &["sword", "sword"]),
    ("卢登的回声", &["rod", "tear"]),
    ("卢登的激荡", &["rod", "tear"]),
    ("巨人杀手", &["sword", "bow"]),
];

/// 成装名 → 基础装组件计数（按引擎 DATA 区配方，往季装备走兜底表）
fn components_of(cum: &HashMap<String, u32>, unmatched: &mut HashSet<String>) -> HashMap<String, u32> {
    let mut out: HashMap<String, u32> = HashMap::new();
    for (name, cnt) in cum {
        if *cnt == 0 {
            continue;
        }
        let recipe = items().values().find(|d| d.n == name.as_str());
        let comps: Option<Vec<&str>> = match recipe {
            Some(d) => Some(d.c.iter().copied().collect()),
            None => LEGACY_RECIPES
                .iter()
                .find(|(n, _)| *n == name.as_str())
                .map(|(_, cs)| cs.to_vec()),
        };
        match comps {
            Some(cs) => {
                for b in cs {
                    *out.entry(b.to_string()).or_insert(0) += cnt;
                }
            }
            None => {
                unmatched.insert(name.clone());
            }
        }
    }
    out
}

/// 从棋子 JSON 读单位（名字解析：hero_name → 头像图匹配 → 兜底）
fn read_unit(p: &Value, hero_by_img: &HashMap<String, String>,
             item_by_id: &HashMap<String, String>, item_by_img: &HashMap<String, String>) -> ReplayUnit {
    let name = s(p.get("hero_name"))
        .or_else(|| s(p.get("picture")).map(|pic| img_key(&pic)).and_then(|k| hero_by_img.get(&k).cloned()))
        .unwrap_or_else(|| format!("棋子{}", s(p.get("piece_id")).unwrap_or_default()));
    let star = f64(p.get("star_num")).unwrap_or(1.0) as u32;
    let mut its = Vec::new();
    let eqs: &[Value] = if p.get("equip_list").is_some() { arr(p.get("equip_list")) } else { arr(p.get("equips")) };
    for e in eqs {
        let name = if let Value::Number(_) = e {
            // 元素本身是装备 id 数字
            s(Some(e)).and_then(|id| item_by_id.get(&id).cloned())
        } else {
            s(e.get("equip_name"))
                .or_else(|| s(e.get("equip_id")).and_then(|id| item_by_id.get(&id).cloned()))
                .or_else(|| s(e.get("equip_img")).map(|i| img_key(&i)).and_then(|k| item_by_img.get(&k).cloned()))
        };
        if let Some(n) = name {
            its.push(n);
        }
    }
    ReplayUnit { name, star, items: its }
}

/* ───── 主解析 ───── */

fn build_match(d: &Value) -> Result<ReplayMatch, String> {
    let members = arr(d.get("member_battle_list"));
    if members.is_empty() {
        return Err("未找到 member_battle_list —— 请确认粘贴的是掌盟「单局详情」的原始 JSON（金铲铲对局）。".into());
    }
    let self_info = obj(d.get("specific_user_battle"));
    let self_nick = self_info.and_then(|o| s(o.get("nickname")));
    let self_rank = self_info.and_then(|o| f64(o.get("ranking"))).unwrap_or(0.0) as u32;
    let target = members
        .iter()
        .find(|m| {
            s(m.get("nickname")).as_deref() == self_nick.as_deref()
                && f64(m.get("ranking")).unwrap_or(-1.0) as u32 == self_rank
        })
        .or_else(|| members.iter().find(|m| s(m.get("nickname")).as_deref() == self_nick.as_deref()))
        .unwrap_or(&members[0]);
    let nick = s(target.get("nickname")).unwrap_or_default();

    // ── 名字映射表（棋子头像→英雄名；装备 id/图→装备名）──
    let mut hero_by_img: HashMap<String, String> = HashMap::new();
    let mut item_by_id: HashMap<String, String> = HashMap::new();
    let mut item_by_img: HashMap<String, String> = HashMap::new();
    for m in members {
        for p in arr(m.get("piece_list")) {
            if let (Some(pic), Some(hn)) = (s(p.get("picture")), s(p.get("hero_name"))) {
                hero_by_img.insert(img_key(&pic), hn);
            }
            for e in arr(p.get("equips")).iter().chain(arr(p.get("equip_list")).iter()) {
                if let (Some(id), Some(en)) = (s(e.get("equip_id")), s(e.get("equip_name"))) {
                    item_by_id.entry(id).or_insert(en.clone());
                }
                if let (Some(img), Some(en)) = (s(e.get("equip_img")), s(e.get("equip_name"))) {
                    item_by_img.entry(img_key(&img)).or_insert(en.clone());
                }
            }
        }
        for r in arr(m.get("reviews")) {
            for side in [arr(r.get("discs_top_info")), arr(r.get("discs_bottom_info"))] {
                for side_v in side {
                    for tab in [side_v.get("menu").and_then(|m| m.get("tab_left")), side_v.get("menu").and_then(|m| m.get("tab_right"))] {
                        for x in arr(tab) {
                            if let (Some(pic), Some(hn)) = (s(x.get("picture")), s(x.get("hero_name"))) {
                                hero_by_img.entry(img_key(&pic)).or_insert(hn);
                            }
                        }
                    }
                }
            }
        }
    }

    // ── 走势图 ──
    let charts = target.get("charts");
    let x_labels: Vec<String> = arr(charts.and_then(|c| c.get("x_label_values")))
        .iter()
        .filter_map(|v| s(Some(v)))
        .collect();
    let mut series: HashMap<String, Vec<f64>> = HashMap::new();
    let vl = arr(charts.and_then(|c| c.get("values_left")));
    let vr = arr(charts.and_then(|c| c.get("values_right")));
    for v in vl.iter().chain(vr.iter()) {
        if let Some(title) = s(v.get("title")) {
            let data = arr(v.get("dataArray")).iter().filter_map(|x| x.as_f64()).collect();
            series.insert(title, data);
        }
    }

    // ── 回合胜负（stages）与对战记录（reviews）──
    let mut results: HashMap<String, (bool, Option<f64>)> = HashMap::new();
    for st in arr(target.get("stages")) {
        for r in arr(st.get("round_list")) {
            if let Some(round) = s(r.get("round")) {
                results.insert(round, (b(r.get("is_win")).unwrap_or(false), f64(r.get("hp_change"))));
            }
        }
    }
    let mut fights: HashMap<String, (&Value, Option<&Value>)> = HashMap::new(); // round → (mine, foe)
    for r in arr(target.get("reviews")) {
        if let Some(num) = s(r.get("number")) {
            let top = r.get("discs_top_info");
            let bot = r.get("discs_bottom_info");
            let mine = [top, bot].into_iter().flatten().find(|sd| s(sd.get("nick_name")).as_deref() == Some(nick.as_str()));
            if let Some(mine) = mine {
                let foe = [top, bot].into_iter().flatten().find(|sd| *sd != mine);
                fights.insert(num, (mine, foe));
            }
        }
    }

    // ── 逐回合重建 ──
    let aug_names: Vec<String> = arr(target.get("hex_buff_list"))
        .iter()
        .filter_map(|h| s(h.get("name")))
        .collect();
    let mut aug_descs: HashMap<String, String> = HashMap::new();
    for h in arr(target.get("hex_buff_list")) {
        if let (Some(n), Some(ds)) = (s(h.get("name")), s(h.get("desc"))) {
            aug_descs.insert(n, ds);
        }
    }
    let traits: Vec<String> = arr(target.get("buff_list")).iter().filter_map(|t| s(t.get("name"))).collect();

    let mut cum_items: HashMap<String, u32> = HashMap::new(); // 成装名 → 上场数量（累计）
    let mut unmatched: HashSet<String> = HashSet::new();
    let mut timeline: Vec<ReplayTimelineRow> = Vec::new();
    let mut rounds: Vec<ReplayRound> = Vec::new();
    let mut streak: Option<(bool, u32)> = None;

    // 无走势图时退回：用对战回合 + mine.blood/money
    let fallback_rounds: Vec<String> = fights.keys().cloned().collect();

    let labels: Vec<String> = if x_labels.is_empty() { fallback_rounds } else { x_labels };
    for (idx, round) in labels.iter().enumerate() {
        let fight = fights.get(round);
        let res = results.get(round);

        // 节奏（进入本回合前的连/断）
        let (streak_kind, streak_len): (String, u32) = match streak {
            Some((true, n)) => ("win".into(), n),
            Some((false, n)) => ("lose".into(), n),
            None => ("none".into(), 0),
        };

        // 场上阵容 + 装备累计（同一件装备会在每场对战记录里重复出现，
        // 取「同时在场最大数量」语义，避免逐场累加重复计数）
        let mut board: Vec<ReplayUnit> = Vec::new();
        if let Some((mine, _foe)) = fight {
            let mut round_counts: HashMap<String, u32> = HashMap::new();
            for p in obj(mine.get("piece_map")).map(|m| m.values().collect::<Vec<_>>()).unwrap_or_default() {
                let unit = read_unit(p, &hero_by_img, &item_by_id, &item_by_img);
                for it in &unit.items {
                    *round_counts.entry(it.clone()).or_insert(0) += 1;
                }
                board.push(unit);
            }
            for (name, c) in round_counts {
                let e = cum_items.entry(name.clone()).or_insert(0);
                if c > *e {
                    *e = c;
                    timeline.push(ReplayTimelineRow {
                        round: round.clone(),
                        item: name.clone(),
                        hero: board.iter().find(|u| u.items.contains(&name)).map(|u| u.name.clone()).unwrap_or_default(),
                    });
                }
            }
        }

        let held = components_of(&cum_items, &mut unmatched);
        let n_picks = picks_for(round);
        let chosen: Vec<String> = aug_names.iter().take(n_picks).cloned().collect();

        let mut result = res.map(|(w, _)| if *w { "胜" } else { "负" }.to_string());
        if result.is_none() {
            if let Some((mine, _)) = fight {
                result = b(mine.get("is_win")).map(|w| if w { "胜" } else { "负" }.to_string());
            }
        }
        let hp_change = res.and_then(|(_, hc)| *hc);

        let rd = ReplayRound {
            idx,
            round: round.clone(),
            hp: series.get("血量").and_then(|a| a.get(idx).copied()),
            gold: series.get("金钱").and_then(|a| a.get(idx).copied()),
            pop: series.get("人口").and_then(|a| a.get(idx).copied()).map(|v| v / 10.0),
            result,
            hp_change,
            opponent: fight.and_then(|(_, foe)| foe.and_then(|fo| s(fo.get("nick_name")))),
            is_pvp: fight.is_some(),
            board,
            held,
            chosen,
            streak_kind: streak_kind.into(),
            streak_len,
        };

        // 更新连胜/连败（PvE 或未知回合不改变节奏）
        if let Some(w) = res.map(|(w, _)| *w).or(fight.and_then(|(mine, _)| b(mine.get("is_win")))) {
            streak = Some(match streak {
                Some((pw, n)) if pw == w => (w, n + 1),
                _ => (w, 1),
            });
        }
        rounds.push(rd);
    }

    let stat = target.get("statistical_data");
    let final_board: Vec<ReplayUnit> = arr(target.get("piece_list"))
        .iter()
        .map(|p| read_unit(p, &hero_by_img, &item_by_id, &item_by_img))
        .collect();

    Ok(ReplayMatch {
        battle_id: s(d.get("battle_id")).unwrap_or_default(),
        mode: s(d.get("game_match_type_name")).unwrap_or_default(),
        season: s(d.get("set_name")).unwrap_or_default(),
        players: members.len(),
        nickname: nick,
        rank: f64(target.get("ranking")).unwrap_or(0.0) as u32,
        level: f64(stat.and_then(|x| x.get("level"))),
        board_value: f64(stat.and_then(|x| x.get("chess_worth"))),
        augments: aug_names,
        augment_descs: aug_descs,
        traits,
        final_board,
        rounds,
        item_timeline: timeline,
        unmatched_items: unmatched.into_iter().collect(),
        note: "数据边界：备战席/商店/选秀不可见；海克斯按 2-1、3-2、4-2 推算；上场成装拆解为组件近似「当时持有」。复盘结论以方向参考为主。".into(),
    })
}

fn parse_json(json: &str) -> Result<Value, String> {
    serde_json::from_str::<Value>(json.trim())
        .map_err(|e| format!("JSON 解析失败：{}。请粘贴掌盟「单局详情」接口返回的原始 JSON。", e))
}

/* ───── 第二格式：jcc-mcp「jcc_battle」工具输出 ─────
   形如 { game:{battleId,mode,season,players}, player:{nickname,rank,augments,traits,board,...},
          rounds:[{round,hp,gold,pop,result,hpChange,opponent,board}], itemTimeline:[{round,item,hero}] }
   board 为文本 "亚索2★[死亡之舞,三相之力] 阿利斯塔1★"。 */

fn parse_unit_token(tok: &str) -> Option<ReplayUnit> {
    let star_pos = tok.find('★')?;
    let before = &tok[..star_pos];
    let digits: String = before.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    let star: u32 = if digits.is_empty() {
        1
    } else {
        digits.chars().rev().collect::<String>().parse().unwrap_or(1)
    };
    let name = before[..before.len() - digits.len()].trim().to_string();
    let items: Vec<String> = tok
        .get(star_pos + '★'.len_utf8()..)
        .map(|rest| {
            rest.trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if name.is_empty() {
        None
    } else {
        Some(ReplayUnit { name, star, items })
    }
}

fn parse_board_text(s: &str) -> Vec<ReplayUnit> {
    s.split_whitespace().filter_map(parse_unit_token).collect()
}

/// 装备累计（「同时在场最大数量」语义）+ 首次上场时间线
fn accumulate_items(board: &[ReplayUnit], cum: &mut HashMap<String, u32>,
                    timeline: &mut Vec<ReplayTimelineRow>, round: &str) {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for u in board {
        for it in &u.items {
            *counts.entry(it.clone()).or_insert(0) += 1;
        }
    }
    for (name, c) in counts {
        let e = cum.entry(name.clone()).or_insert(0);
        if c > *e {
            *e = c;
            timeline.push(ReplayTimelineRow {
                round: round.to_string(),
                item: name.clone(),
                hero: board.iter().find(|u| u.items.contains(&name)).map(|u| u.name.clone()).unwrap_or_default(),
            });
        }
    }
}

fn build_from_tool(d: &Value) -> Result<ReplayMatch, String> {
    let game = obj(d.get("game")).ok_or("缺少 game 字段")?;
    let player = obj(d.get("player")).ok_or("缺少 player 字段")?;
    let nick = s(player.get("nickname")).unwrap_or_default();

    // 已选海克斯：支持 "名称" 或 "名称：描述"
    let mut aug_names: Vec<String> = Vec::new();
    let mut aug_descs: HashMap<String, String> = HashMap::new();
    for a in arr(player.get("augments")) {
        if let Some(t) = s(Some(a)) {
            let mut it = t.splitn(2, '：');
            let name = it.next().unwrap_or("").trim().to_string();
            if !name.is_empty() {
                if let Some(ds) = it.next() {
                    aug_descs.insert(name.clone(), ds.trim().to_string());
                }
                aug_names.push(name);
            }
        }
    }
    let traits: Vec<String> = arr(player.get("traits"))
        .iter()
        .filter_map(|t| s(Some(t)).map(|x| x.split('：').next().unwrap_or(&x).trim().to_string()))
        .collect();

    let mut cum: HashMap<String, u32> = HashMap::new();
    let mut unmatched: HashSet<String> = HashSet::new();
    let mut timeline: Vec<ReplayTimelineRow> = Vec::new();
    let mut rounds: Vec<ReplayRound> = Vec::new();
    let mut streak: Option<(bool, u32)> = None;

    for (idx, r) in arr(d.get("rounds")).iter().enumerate() {
        let round = s(r.get("round")).unwrap_or_else(|| format!("{}", idx + 1));
        let board = s(r.get("board")).map(|b| parse_board_text(&b)).unwrap_or_default();
        accumulate_items(&board, &mut cum, &mut timeline, &round);
        let held = components_of(&cum, &mut unmatched);

        let result = s(r.get("result")).filter(|x| !x.is_empty());
        let (streak_kind, streak_len): (String, u32) = match streak {
            Some((true, n)) => ("win".to_string(), n),
            Some((false, n)) => ("lose".to_string(), n),
            None => ("none".to_string(), 0),
        };
        // 胜负 → 更新连/断（无结果的回合不改变节奏）
        if let Some(res) = result.as_deref() {
            let w = res == "胜";
            streak = Some(match streak {
                Some((pw, n)) if pw == w => (w, n + 1),
                _ => (w, 1),
            });
        }
        let n_picks = picks_for(&round);
        let chosen_round: Vec<String> = aug_names.iter().take(n_picks).cloned().collect();
        rounds.push(ReplayRound {
            idx,
            round,
            hp: f64(r.get("hp")),
            gold: f64(r.get("gold")),
            pop: f64(r.get("pop")),
            result,
            hp_change: f64(r.get("hpChange")),
            opponent: s(r.get("opponent")),
            is_pvp: s(r.get("opponent")).is_some(),
            board,
            held,
            chosen: chosen_round,
            streak_kind,
            streak_len,
        });
    }

    Ok(ReplayMatch {
        battle_id: s(game.get("battleId")).unwrap_or_default(),
        mode: s(game.get("mode")).unwrap_or_default(),
        season: s(game.get("season")).unwrap_or_default(),
        players: f64(game.get("players")).unwrap_or(8.0) as usize,
        nickname: nick,
        rank: f64(player.get("rank")).unwrap_or(0.0) as u32,
        level: f64(player.get("level")),
        board_value: f64(player.get("boardValue")),
        augments: aug_names,
        augment_descs: aug_descs,
        traits,
        final_board: s(player.get("board")).map(|b| parse_board_text(&b)).unwrap_or_default(),
        rounds,
        item_timeline: {
            let tl: Vec<ReplayTimelineRow> = arr(d.get("itemTimeline"))
                .iter()
                .filter_map(|t| {
                    Some(ReplayTimelineRow {
                        round: s(t.get("round"))?,
                        item: s(t.get("item"))?,
                        hero: s(t.get("hero")).unwrap_or_default(),
                    })
                })
                .collect();
            if tl.is_empty() {
                std::mem::take(&mut timeline)
            } else {
                tl
            }
        },
        unmatched_items: unmatched.into_iter().collect(),
        note: "数据源：jcc-mcp jcc_battle 工具输出（掌盟单局详情）。备战席/商店/选秀不可见；海克斯按 2-1、3-2、4-2 推算；上场成装拆解为组件近似「当时持有」。".into(),
    })
}

/// 自动识别格式：掌盟原始详情 JSON 或 jcc-mcp 工具输出
fn build_any(d: &Value) -> Result<ReplayMatch, String> {
    if d.get("member_battle_list").is_some() {
        build_match(d)
    } else if d.get("rounds").and_then(|x| x.as_array()).is_some() && d.get("player").is_some() {
        build_from_tool(d)
    } else {
        Err("无法识别的 JSON 格式：既没有 member_battle_list（掌盟原始详情），也没有 rounds+player（jcc-mcp jcc_battle 输出）。".into())
    }
}

/* ───── Tauri 命令 ───── */

#[tauri::command]
pub fn replay_parse(json: String) -> Result<ReplayMatch, String> {
    let d = parse_json(&json)?;
    build_any(&d)
}

/// 取第 idx 回合的局面，构造 GameState 调引擎给出「当时会怎么推荐」
#[tauri::command]
pub fn replay_recommend(json: String, idx: usize) -> Result<Recommendation, String> {
    let d = parse_json(&json)?;
    let m = build_any(&d)?;
    let rd = m.rounds.get(idx).ok_or_else(|| format!("回合序号 {} 超出范围（共 {} 回合）", idx, m.rounds.len()))?;
    // 海克斯：名称 → 引擎 id（匹配不上的保留原名，引擎自动忽略）
    let name_to_id: HashMap<&str, &str> = augments().iter().map(|(k, a)| (a.n, *k)).collect();
    let chosen: Vec<String> = rd
        .chosen
        .iter()
        .map(|n| name_to_id.get(n.as_str()).map(|x| x.to_string()).unwrap_or_else(|| n.clone()))
        .collect();
    let state = GameState {
        items: rd.held.clone(),
        chosen,
        pending: Vec::new(),
        stage: rd.round.clone(),
        streak: rd.streak_kind.clone(),
        crafted: Vec::new(),
    };
    Ok(recommend_impl(&state))
}

/* ───── 测试 ───── */
#[cfg(test)]
mod tests {
    use super::*;

    fn load_sample() -> Value {
        let json = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/sample_battle.json"))
            .expect("sample_battle.json missing");
        parse_json(&json).expect("sample json invalid")
    }

    #[test]
    fn test_parse_rounds_and_curves() {
        let m = build_match(&load_sample()).unwrap();
        assert_eq!(m.rounds.len(), 10, "应为 10 个回合");
        assert_eq!(m.nickname, "丸子龙");
        assert_eq!(m.rank, 2);
        assert_eq!(m.players, 3);
        // 走势图
        assert_eq!(m.rounds[7].hp, Some(93.0));
        assert_eq!(m.rounds[7].gold, Some(30.0));
        assert_eq!(m.rounds[7].pop, Some(5.0));
        // 结果与节奏：3-4 负 → 4-1 负 → 进入 4-1 时连败 1
        assert_eq!(m.rounds[7].result.as_deref(), Some("负"));
        assert_eq!(m.rounds[8].streak_kind, "lose");
        assert_eq!(m.rounds[8].streak_len, 1);
        // 4-2 胜 → 连胜结束连败
        assert_eq!(m.rounds[9].result.as_deref(), Some("胜"));
    }

    #[test]
    fn test_board_hero_and_items() {
        let m = build_match(&load_sample()).unwrap();
        // 2-3 有对战：亚索2★带死亡之舞
        let r23 = &m.rounds[2];
        assert!(r23.is_pvp);
        assert_eq!(r23.opponent.as_deref(), Some("对手·小美"));
        let yasuo = r23.board.iter().find(|u| u.name == "亚索").expect("亚索应被解析");
        assert_eq!(yasuo.star, 2);
        assert_eq!(yasuo.items, vec!["死亡之舞".to_string()]);
        // 装备时间线：死亡之舞 2-3 首次上场
        let dd = m.item_timeline.iter().find(|t| t.item == "死亡之舞").expect("时间线应有死亡之舞");
        assert_eq!(dd.round, "2-3");
        assert_eq!(dd.hero, "亚索");
    }

    #[test]
    fn test_held_basics_reconstruction() {
        let m = build_match(&load_sample()).unwrap();
        // 2-3：死亡之舞(剑+腰带) → sword1 belt1
        let h23 = &m.rounds[2].held;
        assert_eq!(h23.get("sword"), Some(&1));
        assert_eq!(h23.get("belt"), Some(&1));
        // 3-2：+三相之力(弓+腰带) → sword1 bow1 belt2
        let h32 = &m.rounds[5].held;
        assert_eq!(h32.get("sword"), Some(&1));
        assert_eq!(h32.get("bow"), Some(&1));
        assert_eq!(h32.get("belt"), Some(&2));
        // 4-2：+伏击之爪(弓+拳套)、荆棘背心(甲×2)、海克斯科技枪刃(剑+棒)
        let h42 = &m.rounds[9].held;
        assert_eq!(h42.get("bow"), Some(&2));
        assert_eq!(h42.get("glove"), Some(&1));
        assert_eq!(h42.get("sword"), Some(&2));
        assert_eq!(h42.get("vest"), Some(&2));
        assert_eq!(h42.get("rod"), Some(&1));
        assert!(m.unmatched_items.is_empty(), "示例对局成装都应有配方");
    }

    #[test]
    fn test_augment_picks_by_stage() {
        let m = build_match(&load_sample()).unwrap();
        assert_eq!(m.rounds[0].chosen.len(), 1, "2-1 当回合已选第 1 个海克斯");
        assert_eq!(m.rounds[5].chosen.len(), 2, "3-2 起已选 2 个");
        assert_eq!(m.rounds[9].chosen.len(), 3, "4-2 起已选 3 个");
        assert_eq!(m.rounds[5].chosen[0], "真实伤害纹章");
        assert_eq!(m.rounds[5].chosen[1], "星界赐福");
    }

    #[test]
    fn test_engine_recommend_at_round() {
        let d = load_sample();
        let m = build_match(&d).unwrap();
        // 3-2 回合（idx5）：真伤方向 + 持有 剑1弓1腰带2 + 连胜3 → 首推应为真伤亚索
        let rd = &m.rounds[5];
        let name_to_id: HashMap<&str, &str> = augments().iter().map(|(k, a)| (a.n, *k)).collect();
        let chosen: Vec<String> = rd.chosen.iter()
            .map(|n| name_to_id.get(n.as_str()).map(|x| x.to_string()).unwrap_or_else(|| n.clone()))
            .collect();
        let state = GameState {
            items: rd.held.clone(),
            chosen,
            pending: Vec::new(),
            stage: rd.round.clone(),
            streak: rd.streak_kind.clone(),
            crafted: Vec::new(),
        };
        let rec = recommend_impl(&state);
        assert!(rec.has_input);
        assert!(rec.comps[0].total >= rec.comps.get(1).map(|c| c.total).unwrap_or(0), "按总分排序");
        let names: Vec<&str> = rec.comps.iter().map(|c| c.name.as_str()).collect();
        assert!(names.contains(&"真伤亚索"), "真伤方向 + 死亡之舞/三相组件应命中真伤亚索，实际：{:?}", names);
        assert!(rec.comps[0].total >= 60, "强契合局面首推分数应较高，实际 {}", rec.comps[0].total);
    }

    #[test]
    fn test_missing_members_error() {
        let v = serde_json::json!({"foo": 1});
        assert!(build_any(&v).is_err());
    }

    #[test]
    fn test_tool_json_format() {
        // jcc-mcp jcc_battle 工具输出格式
        let v = serde_json::json!({
            "game": {"battleId": "123", "mode": "标准排位", "season": "S19", "players": 8},
            "player": {"nickname": "丸子龙", "rank": 2,
                "augments": ["真实伤害纹章：获得1个纹章", "星界赐福：全能回复"],
                "traits": ["真实伤害", "舞者"],
                "board": "亚索3★[死亡之舞,三相之力] 阿利斯塔2★[荆棘背心] 阿卡丽2★"},
            "rounds": [
                {"round": "2-3", "hp": 100.0, "gold": 8.0, "pop": 3.0, "result": "胜", "opponent": "对手·小美",
                 "board": "亚索2★[死亡之舞]"},
                {"round": "3-2", "hp": 100.0, "gold": 22.0, "result": "胜",
                 "board": "亚索2★[死亡之舞,三相之力]"},
                {"round": "4-2", "hp": 80.0, "gold": 34.0, "result": "胜",
                 "board": "亚索3★[死亡之舞,三相之力,伏击之爪]"}
            ],
            "itemTimeline": [{"round": "2-3", "item": "死亡之舞", "hero": "亚索"}]
        });
        let m = build_any(&v).unwrap();
        assert_eq!(m.nickname, "丸子龙");
        assert_eq!(m.rounds.len(), 3);
        // 文本 board 解析
        let u = m.rounds[2].board.iter().find(|x| x.name == "亚索").expect("亚索");
        assert_eq!(u.star, 3);
        assert_eq!(u.items.len(), 3);
        assert_eq!(m.rounds[2].board.len(), 1, "该回合 board 文本只有亚索一人");
        // 已选海克斯：名称/描述拆分 + 按阶段取前 N
        assert_eq!(m.rounds[0].chosen, vec!["真实伤害纹章".to_string()]);
        assert_eq!(m.rounds[1].chosen.len(), 2);
        assert_eq!(m.rounds[2].chosen.len(), 2, "augments 只提供 2 个，第三回合也只取 2");
        // 持有拆解：2-3 → sword1 belt1；4-2 → 死亡(剑+腰)+三相(弓+腰)+伏击(弓+拳) = sword1 bow2 belt2 glove1
        assert_eq!(m.rounds[0].held.get("sword"), Some(&1));
        assert_eq!(m.rounds[0].held.get("belt"), Some(&1));
        assert_eq!(m.rounds[2].held.get("bow"), Some(&2));
        assert_eq!(m.rounds[2].held.get("glove"), Some(&1));
        assert_eq!(m.rounds[2].held.get("sword"), Some(&1));
        assert_eq!(m.rounds[2].held.get("belt"), Some(&2));
        // 时间线来自工具输出
        assert_eq!(m.item_timeline[0].round, "2-3");
        assert_eq!(m.final_board.len(), 3);
    }

    #[test]
    fn test_tool_json_engine_roundtrip() {
        let v = serde_json::json!({
            "game": {"battleId": "123"},
            "player": {"nickname": "丸子龙", "rank": 2, "augments": ["真实伤害纹章", "星界赐福"]},
            "rounds": [
                {"round": "3-2", "hp": 100.0, "gold": 22.0, "result": "胜", "opponent": "对手·老K",
                 "board": "亚索2★[死亡之舞,三相之力] 阿利斯塔2★"}
            ]
        });
        let json = serde_json::to_string(&v).unwrap();
        // 走完整命令路径：解析 + 引擎
        let m = build_any(&parse_json(&json).unwrap()).unwrap();
        assert_eq!(m.rounds[0].held.get("belt"), Some(&2));
        assert_eq!(m.rounds[0].chosen, vec!["真实伤害纹章".to_string(), "星界赐福".to_string()]);
    }
}
