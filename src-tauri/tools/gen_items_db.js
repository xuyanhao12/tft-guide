const fs = require('fs');
const j = JSON.parse(fs.readFileSync(__dirname + '/equip_official_S19_16.24.js', 'utf8'));
const COMP_MAP = {
  DA_Component_BFSword: 'sword',
  DA_Component_RecurveBow: 'bow',
  DA_Component_NeedlesslyLargeRod: 'rod',
  DA_Component_TearOfTheGoddess: 'tear',
  DA_Component_ChainVest: 'vest',
  DA_Component_NegatronCloak: 'cloak',
  DA_Component_GiantsBelt: 'belt',
  DA_Component_SparringGloves: 'glove',
  DA_Component_Spatula: 'shovel',
  DA_Component_FryingPan: 'pan',
};
const URL_BASE = 'https://game.gtimg.cn/images/lol/act/img/tft';

function slug(e) {
  let s = e.englishName || ('id' + e.equipId);
  s = s.replace(/^DA_/, '').toLowerCase();
  s = s.replace(/^artifact_/, '').replace(/^component_/, '');
  return s;
}
function stripTags(s) {
  return (s || '').replace(/<br\s*\/?>/g, ' ').replace(/<[^>]+>/g, '').replace(/\s+/g, ' ').trim();
}

const SUPPORT_NAMES = new Set(['能量圣杯', '兰顿之兆', '基克的先驱', '兹若特传送门']);
const rows = [];
const warnings = [];
const seen = new Set();

for (const e of j.data) {
  const t = e.type;
  let cat = null;
  if (t === '2') cat = 'craft';
  else if (t === '3') cat = 'radiant';
  else if (t === '4') cat = 'unique';
  else if (t === '6') cat = 'artifact';
  else if (t === '9') { if (SUPPORT_NAMES.has(e.name)) cat = 'support'; else continue; }
  else continue;
  // 排除不可穿戴的杂项
  if (e.name.includes('幸运装备宝箱')) continue;
  if (e.name.includes('棱彩任务') || e.name.includes('绘卷')) continue; // type=4 任务道具不入录
  if (cat === 'unique' && (e.name.includes('棱彩任务') || e.name.includes('绘卷'))) continue;

  // 配方
  let comps = [];
  if (cat === 'craft') {
    const parts = (e.formula || '').split(',').map(x => x.trim()).filter(Boolean);
    comps = parts.map(p => {
      if (!COMP_MAP[p]) { warnings.push(`未映射组件 ${p} <- ${e.name}`); return null; }
      return COMP_MAP[p];
    });
    if (comps.some(x => x === null) || comps.length !== 2) {
      warnings.push(`配方异常 ${e.name}: formula="${e.formula}"`);
      comps = [];
    }
  }
  const k = slug(e);
  if (seen.has(k)) { warnings.push(`slug 重复: ${k} (${e.name})`); continue; }
  seen.add(k);
  // 图标用 imagePath（equip/da_xxx.png，实测可达）；json_image_url 的 item_shared 路径线上 404
  let icon = (e.imagePath || '').trim();
  if (!icon) icon = URL_BASE + (e.json_image_url || '');
  rows.push({
    k, n: e.name, cat,
    icon,
    comps,
    desc: stripTags(e.effect),
  });
}

console.log('total rows:', rows.length);
const byCat = {};
for (const r of rows) (byCat[r.cat] ||= []).push(r.n);
for (const [c, list] of Object.entries(byCat)) console.log(`  ${c}: ${list.length}`);
console.log('warnings:', warnings.length);
warnings.forEach(w => console.log('  !', w));

// —— 生成 Rust —— 
const esc = s => s.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
let out = `// 由官方数据自动生成：S19 equip.js（${j.version}，${j.season}）全量装备目录
// 重新生成：抓取 https://game.gtimg.cn/images/lol/act/img/tft/js/equip.js
// cat 分类：craft=可合成成装(含纹章/冠冕) artifact=奥恩神器 radiant=光明版 support=辅助装 unique=专属装备

pub struct ItemRow {
    pub k: &'static str,
    pub n: &'static str,
    pub cat: &'static str,
    pub icon: &'static str,
    /// 可合成件的两件基础装 key；不可合成件为空
    pub c: &'static [&'static str],
    pub desc: &'static str,
}

pub static ITEMS_DB: &[ItemRow] = &[
`;
for (const r of rows) {
  const c = r.comps.length === 2 ? `&["${r.comps[0]}", "${r.comps[1]}"]` : `&[]`;
  out += `    ItemRow { k: "${esc(r.k)}", n: "${esc(r.n)}", cat: "${r.cat}", icon: "${esc(r.icon)}", c: ${c}, desc: "${esc(r.desc)}" },\n`;
}
out += `];

/// 基础装 名称 → 官方图标
pub static BASIC_ICONS: &[(&str, &str)] = &[
`;
const basicNames = ['暴风大剑','反曲之弓','无用大棒','女神之泪','锁子甲','负极斗篷','巨人腰带','拳套','金铲铲','金锅锅'];
const basicByName = Object.fromEntries(j.data.filter(e => e.type === '1').map(e => [e.name, (e.imagePath || '').trim()]));
for (const n of basicNames) out += `    ("${n}", "${basicByName[n] || ''}"),\n`;
out += `];
`;
fs.writeFileSync('src/items_db.rs', out);
console.log('written src/items_db.rs,', fs.statSync('src/items_db.rs').size, 'bytes');
