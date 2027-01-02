// S3776's three figures since a time: what a task's first compile of a test program costs once a manifest moved cargo's name for it, against
// the same crates' other first compiles; how often a link failed on a mixed session; and how many such compiles there were.
// usage: node look.js <from, ISO> [<to, ISO>]
const fs = require('fs'), path = require('path'), { execSync } = require('child_process');
const [from, to = '9999'] = process.argv.slice(2);
const logs = path.join(execSync('git rev-parse --path-format=absolute --git-common-dir').toString().trim(), 'karo-events');
const builds = [];
let heals = 0;
for (const f of fs.readdirSync(logs).filter((f) => f.endsWith('.jsonl'))) {
  for (const part of lines(path.join(logs, f))) {
    const heal = part.includes('"step":"link-heal"');
    if (!heal && !(part.includes('"step":"build"') && part.includes('"units"'))) continue;
    let r; try { r = JSON.parse(part); } catch { continue; }
    if (!/\/b\d+$/.test(r.clone || '')) continue;
    if (heal) { if (r.t0 >= from && r.t0 < to) heals++; } else builds.push(r);
  }
}
function* lines(file) {
  const fd = fs.openSync(file), buf = Buffer.alloc(1 << 24);
  let rest = '';
  for (let n; (n = fs.readSync(fd, buf));) {
    const all = (rest + buf.toString('latin1', 0, n)).split('\n');
    rest = all.pop();
    yield* all;
  }
  if (rest) yield rest;
}
builds.sort((a, b) => (a.t0 < b.t0 ? -1 : 1));
const last = new Map(), seen = new Set(), by = new Map();
const why = {};
for (const r of builds) for (const u of r.units) {
  if (!u.kind.startsWith('test') || u.made === false) continue;
  const thing = [r.clone, u.crate, u.kind, (u.features || []).join()].join(), first = [r.task, thing].join();
  const was = last.get(thing), t = Date.parse(r.t0);
  last.set(thing, { unit: u.unit, t });
  if (!r.task || seen.has(first)) continue;
  seen.add(first);
  if (r.t0 < from || r.t0 >= to) continue;
  const none = (u.why || '').startsWith('none');
  const k = !none ? 'found' : !was ? 'never built here' : was.unit === u.unit ? 'swept or dropped' : 'moved name';
  (why[k] ??= [0, 0])[0]++; why[k][1] += u.secs || 0;
  const c = by.get(u.crate + u.kind) ?? { moved: [], found: [] };
  by.set(u.crate + u.kind, c);
  if (k === 'moved name' && t - was.t < 48 * 3600e3) c.moved.push(u.secs || 0);
  if (k === 'found') c.found.push(u.secs || 0);
}
const mean = (v) => v.reduce((a, b) => a + b, 0) / v.length;
let moved = 0, peers = 0, n = 0;
for (const c of by.values()) if (c.moved.length && c.found.length) {
  n += c.moved.length; moved += mean(c.moved) * c.moved.length; peers += mean(c.found) * c.moved.length;
}
for (const [k, [c, s]] of Object.entries(why)) console.log(`${k}: ${c} first compiles, ${Math.round(s)} s`);
console.log(`MOVED COSTS ${peers ? Math.round((100 * moved) / peers) : 100} of 100 of the same crates' other first compiles (${Math.round(moved)} s, ${n} compiles)`);
console.log(`HEALS ${heals}`);
console.log(`MOVED ${n}`);
