import { readFile } from 'node:fs/promises';
import { glossaryNames } from './assets/glossary/terms.js';

const cast = await readFile(new URL('./src/cast.rs', import.meta.url), 'utf8');
const literal = String.raw`"(?:[^"\\]|\\.)*"`;
// CAST and its fallback personas use the same p(name, role, camp, stance, portrait, term) constructor.
const persona = new RegExp(String.raw`\bp\(\s*(${literal})\s*,\s*${literal}\s*,\s*${literal}\s*,\s*${literal}\s*,\s*\d+\s*,\s*(${literal})\s*\)`, 'g');
const candidates = cast.match(/\bp\(\s*"/g) || [];
const entries = [...cast.matchAll(persona)];
if (!entries.length || entries.length !== candidates.length) {
  throw new Error('人物卡检查无法读取所有 p(...) 项，请更新检查脚本。');
}

const missing = [];
for (const [, rawName, rawTerm] of entries) {
  const name = JSON.parse(rawName);
  const term = JSON.parse(rawTerm);
  if (term && !glossaryNames.has(term)) missing.push(`${name} → ${term}`);
}
if (missing.length) {
  throw new Error(`人物卡星图词未登记：\n${missing.join('\n')}`);
}
console.log(`人物卡星图词通过：${entries.length} 张人物卡。`);
