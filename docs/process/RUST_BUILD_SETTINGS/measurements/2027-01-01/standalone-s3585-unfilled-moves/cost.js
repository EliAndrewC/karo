// What builders' trees compiled, after a promotion-fix move and before the next fill, of the libraries the fixing tree compiled for that move.
const fs=require('fs'),path=require('path');const common=process.argv[2],since=process.argv[3]||'2026-12-31T03';
const moves=fs.readFileSync(common+'/karo-lane/lane.jsonl','utf8').split('\n').filter(l=>l.includes('"moved"')).map(l=>{try{return JSON.parse(l)}catch{return{}}}).filter(m=>m.event=='moved').sort((a,b)=>a.utc<b.utc?-1:1);
const ev=[];for(const f of fs.readdirSync(common+'/karo-events').filter(f=>f.endsWith('.jsonl'))){const p=path.join(common,'karo-events',f);if(fs.statSync(p).mtimeMs<Date.parse(since+':00Z'))continue;for(const l of fs.readFileSync(p,'utf8').split('\n')){if(!l.includes('"units"')&&!l.includes('"shared-fill"'))continue;let e;try{e=JSON.parse(l)}catch{continue}if(e.t1>since)ev.push(e)}}
ev.sort((a,b)=>a.t1<b.t1?-1:1);
const fills=ev.filter(e=>e.step=='shared-fill'&&/\/check$/.test(e.clone));
const lib=u=>/^lib/.test(u.kind)&&u.content;const key=u=>[u.crate,u.content,u.profile,(u.features||[]).join()].join('|');
let n=0,nofill=0,tl=0,ts=0,trees=0;const seen=new Set();
for(const m of moves.filter(m=>m.repair&&m.utc>since)){n++;
 const prev=moves.filter(x=>x.utc<m.utc).pop();const T=Date.parse(m.utc);
 const next=fills.find(f=>f.t1>m.utc);const end=next?next.t1:'9';
 const own=ev.filter(e=>e.make=='promotion-fix'&&e.t1<=m.utc&&Date.parse(e.t1)>T-3*36e5&&/\/b\d+$/.test(e.clone));
 const by={};for(const e of own)by[e.clone]=(by[e.clone]||0)+1;
 const S=new Set();for(const e of own)for(const u of e.units||[])if(lib(u)&&!u.served)S.add(key(u));
 let l=0,s=0;const t=new Set();
 for(const e of ev){if(e.t1<=m.utc||e.t1>end||!/\/(b\d+|check-develop)$/.test(e.clone))continue;for(const u of e.units||[])if(lib(u)&&!u.served&&S.has(key(u))&&!own.some(o=>o.clone==e.clone&&o.task==e.task)){const k=e.clone+e.t1+u.unit;if(seen.has(k))continue;seen.add(k);l++;s+=u.secs||0;t.add(e.clone)}}
 if(l)nofill++;tl+=l;ts+=s;
 console.log(m.utc,m.repair,'S',S.size,'again',l,s.toFixed(0)+'s',t.size,'next fill',next?((Date.parse(end)-T)/6e4).toFixed(0)+'min':'-')}
console.log(`since ${since}: ${n} repair moves, ${nofill} compiled again, ${tl} libraries, ${ts.toFixed(0)} s of compile`);
const days=(Date.parse(ev[ev.length-1].t1)-Date.parse(since+':00Z'))/864e5;console.log('days',days.toFixed(2),'per day',(ts/days).toFixed(0),'s');
const all=ev.filter(e=>/\/b\d+$/.test(e.clone)).flatMap(e=>(e.units||[]).filter(u=>lib(u)&&!u.served)).reduce((a,u)=>a+(u.secs||0),0);console.log('all library compile in builder trees',all.toFixed(0),'s');
const short=fills.filter(f=>f.standing<f.libraries);console.log('fills',fills.length,'short',short.length,'last short',short.slice(-3).map(f=>f.t1.slice(5,16)+' '+f.standing+'/'+f.libraries).join(', '),'short since 01-01T12',short.filter(f=>f.t1>'2027-01-01T12').length,'of',fills.filter(f=>f.t1>'2027-01-01T12').length);
