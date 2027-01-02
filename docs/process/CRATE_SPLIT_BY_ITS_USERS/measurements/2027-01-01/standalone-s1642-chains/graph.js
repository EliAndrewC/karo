// The crates of rust/ and what each names (cargo metadata), and a build of units laid on N compiler places: when it would end.
const fs=require('fs');
exports.load=f=>{const m=JSON.parse(fs.readFileSync(f,'utf8')),own=new Set(m.workspace_members),g={};
 for(const p of m.packages){if(!own.has(p.id))continue;const d=k=>p.dependencies.filter(x=>x.path&&(x.kind||'lib')===k).map(x=>x.name);g[p.name]={lib:[...new Set(d('lib'))],dev:[...new Set(d('dev'))]}}return g};
// every library under these, by libraries alone
const kept=new Map();exports.under=(g,names,cut)=>{const key=names.join()+'|'+(cut||''),had=kept.get(key);if(had)return had;const s=new Set(),go=(n,from)=>{if(!g[n]||s.has(n))return;s.add(n);for(const d of g[n].lib)if(cut!==n+'>'+d)go(d)};names.forEach(n=>go(n));kept.set(key,s);return s};
exports.forget=()=>kept.clear();
// units: [{crate, lib: bool, secs, meta}], meta the seconds after which a library above may start. A library waits for the libraries it names
// (their metadata), a test or program for the whole of every library under it. Longest chain first on `places`; returns {end, path}.
exports.lay=(g,units,places,o={})=>{
 const libs={};units.forEach((u,i)=>{if(u.lib)libs[u.crate]=i});
 const pre=units.map((u,i)=>{if(o.free)return [];const n=g[u.crate]||{lib:[],dev:[]};
  const no=d=>o.cut===u.crate+'>'+d;
  if(u.lib)return [...exports.under(g,[u.crate],o.cut)].filter(d=>d!==u.crate&&d in libs).map(d=>[libs[d],o.whole?1:0]);
  const first=[u.crate,...n.lib,...n.dev].filter(d=>!no(d));return [...exports.under(g,first,o.cut)].filter(d=>d in libs&&libs[d]!==i).map(d=>[libs[d],1])});
 const wait=(k,w)=>w?units[k].secs:units[k].meta;
 const next=units.map(()=>[]);pre.forEach((p,i)=>p.forEach(([k,w])=>next[k].push([i,w])));
 const tail=[];const t=i=>tail[i]??=Math.max(units[i].secs,...next[i].map(([j,w])=>wait(i,w)+t(j)));units.forEach((_,i)=>t(i));
 const start=[],by=[],at=units.map(()=>0),owed=pre.map(p=>p.length);let free=Array(Math.min(places,units.length)).fill(0),open=[],now=0,left=units.length;owed.forEach((n,i)=>n||open.push(i));
 while(left){const ready=open.filter(i=>at[i]<=now+1e-9).sort((a,b)=>tail[b]-tail[a]||a-b);
  for(const i of ready){free.sort((a,b)=>a-b);if(free[0]>now+1e-9)break;start[i]=now;left--;free[0]=now+units[i].secs;open.splice(open.indexOf(i),1);
   for(const [j,w] of next[i]){const e=now+wait(i,w);if(e>at[j]){at[j]=e;by[j]=i}if(!--owed[j])open.push(j)}}
  if(!left)break;now=Math.min(...open.map(i=>at[i]).filter(x=>x>now+1e-9),...free.filter(x=>x>now+1e-9));if(!isFinite(now))throw Error('stuck')}
 let end=0,last=0;units.forEach((u,i)=>{if(start[i]+u.secs>end){end=start[i]+u.secs;last=i}});
 const path=[];for(let i=last;i!=null;i=by[i])path.unshift(i);return {end,path}};
if(require.main===module){const g={a:{lib:[],dev:[]},b:{lib:['a'],dev:[]},c:{lib:['b'],dev:[]},d:{lib:['a'],dev:[]}};
 // a known case: a 4 s (metadata at 1), b 3 (1), c's test 5: on many places 1 + 3 + 5 = 9, the test waiting for the whole of b; d's 2 s test for the whole of a; c cut off b leaves d last, 4 + 2
 const u=[{crate:'a',lib:true,secs:4,meta:1},{crate:'b',lib:true,secs:3,meta:1},{crate:'c',lib:false,secs:5,meta:5},{crate:'d',lib:false,secs:2,meta:2}];
 const r=[exports.lay(g,u,99).end,exports.lay(g,u,1).end,exports.lay(g,u,99,{free:1}).end,exports.lay(g,u,99,{cut:'c>b'}).end];
 console.log(r.join(' '),r.join()==='9,14,5,6'?'OK':'WRONG, 9 14 5 6 is right')}
