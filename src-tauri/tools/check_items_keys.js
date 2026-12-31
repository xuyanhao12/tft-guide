const fs = require('fs');
const eng = fs.readFileSync('src/engine.rs', 'utf8');
const db = fs.readFileSync('src/items_db.rs', 'utf8');
// 抽取 items_db 里所有 craft key
const craftKeys = new Set([...db.matchAll(/k: "([a-z0-9_]+)", n: "[^"]*", cat: "craft"/g)].map(m => m[1]));
const allKeys = new Set([...db.matchAll(/k: "([a-z0-9_]+)"/g)].map(m => m[1]));
// 抽取 engine.rs 里 items: &[...] 的 key
const bad = [];
for (const m of eng.matchAll(/items: &\[([^\]]*)\]/g)) {
  for (const k of m[1].matchAll(/"([a-z0-9_]+)"/g)) {
    if (!craftKeys.has(k[1])) bad.push(k[1]);
  }
}
console.log('craft keys:', craftKeys.size);
console.log('core 引用不存在的 key:', bad.length ? [...new Set(bad)] : '无 ✓');
// 基础装引用检查
const basicsKeys = new Set(['sword','bow','rod','tear','vest','cloak','belt','glove','shovel','pan']);
const badB = [...db.matchAll(/c: &\[([^\]]*)\]/g)].flatMap(m => [...m[1].matchAll(/"([a-z]+)"/g)].map(x=>x[1])).filter(k => !basicsKeys.has(k));
console.log('配方引用不存在的基础装:', badB.length ? [...new Set(badB)] : '无 ✓');
