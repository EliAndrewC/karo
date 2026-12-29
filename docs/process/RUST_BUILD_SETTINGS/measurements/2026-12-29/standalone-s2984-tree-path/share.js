// The share of what builders' runs asked the shared compiler cache for that it served, an hour a line.
// usage: node share.js <event logs> <from, ISO> <to, ISO>
const fs = require('fs');
const [dir, from, to] = process.argv.slice(2);
const hours = {};
for (const f of fs.readdirSync(dir)) {
  const p = `${dir}/${f}`;
  if (!f.endsWith('.jsonl') || fs.statSync(p).mtimeMs < Date.parse(from)) continue;
  for (const l of fs.readFileSync(p, 'utf8').split('\n')) {
    if (!l.includes('"shared-build"')) continue;
    let v; try { v = JSON.parse(l); } catch { continue; }
    const at = Date.parse(v.t1);
    if (v.step !== 'shared-build' || !/\/b\d+$/.test(v.clone) || !(at >= Date.parse(from) && at < Date.parse(to))) continue;
    const h = hours[v.t1.slice(0, 13)] ??= [0, 0];
    h[0] += v.hits; h[1] += v.misses;
  }
}
let all = [0, 0];
for (const h of Object.keys(hours).sort()) {
  const [a, b] = hours[h]; all = [all[0] + a, all[1] + b];
  console.log(`${h}Z served ${a} of ${a + b}, ${Math.round(100 * a / (a + b))}%`);
}
console.log(`all: served ${all[0]} of ${all[0] + all[1]}, ${Math.round(100 * all[0] / (all[0] + all[1]))}%`);
