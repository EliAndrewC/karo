// What builders' trees and promotion's second tree compiled, after each develop-fix move and before promotion's next fill, of the
// libraries the fix's scratch tree compiled; and how long promotion's fills take. The method of S3585's cost.js.
// usage: node count.js <git common dir>
const fs=require('fs');const c=process.argv[2]+'/';
const read=(f,has)=>fs.readFileSync(f,'utf8').split('\n').filter(l=>has.test(l)).flatMap(l=>{try{return[JSON.parse(l)]}catch{return[]}});
const moves=read(c+'karo-lane/lane.jsonl',/"develop-fix"/).filter(l=>l.event==='develop-fix');
const ev=[];for(const f of fs.readdirSync(c+'karo-events')){const p=c+'karo-events/'+f;if(!f.endsWith('.jsonl')||fs.statSync(p).mtimeMs<Date.parse('2026-12-30'))continue;
for(const e of read(p,/"units"|"shared-fill"/))if((e.t1||'')>'2026-12-30')ev.push({t0:e.t0,t1:e.t1,make:e.make,step:e.step,clone:e.clone,units:e.units,standing:e.standing,libraries:e.libraries})}
ev.sort((a,b)=>a.t1<b.t1?-1:1);
const fills=ev.filter(e=>e.step==='shared-fill'&&/\/check$/.test(e.clone));
const d=fills.map(e=>(Date.parse(e.t1)-Date.parse(e.t0))/1000).sort((a,b)=>a-b);
console.log('fills',d.length,'median s',d[d.length>>1].toFixed(0),'p90 s',d[d.length*9/10|0].toFixed(0));
const lib=u=>/^lib/.test(u.kind)&&u.content&&!u.served;const key=u=>[u.crate,u.content,u.profile,(u.features||[]).join()].join('|');
for(const m of moves){const T=Date.parse(m.utc);const next=fills.find(f=>f.t1>m.utc);
const S=new Set();for(const e of ev)if(e.make==='develop-fix'&&Date.parse(e.t1)<=T&&Date.parse(e.t1)>T-18e5)for(const u of e.units||[])if(lib(u))S.add(key(u));
let n=0,s=0;for(const e of ev){if(e.t1<=m.utc||(next&&e.t1>next.t1)||!/\/(b\d+|check-develop)$/.test(e.clone))continue;for(const u of e.units||[])if(lib(u)&&S.has(key(u))){n++;s+=u.secs||0}}
console.log(m.utc,'crates',JSON.stringify(m.crates),'compiled by the fix',S.size,'again',n,s.toFixed(0)+' s','next fill after',next?((Date.parse(next.t1)-T)/6e4).toFixed(1)+' min, '+next.standing+'/'+next.libraries+' standing':'none')}
