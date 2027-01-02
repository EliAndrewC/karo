// Clean builds read from cargo's --timings pages, each unit at its least seconds over them (a shared machine only adds): the longest chains, and what of a library's seconds the crates above wait for.
// usage: node clean.js <cargo metadata json> <out json> <cargo-timing html>...
const fs=require('fs'),{load,lay,under,forget}=require('./graph.js');const [,,meta,out,...pages]=process.argv;const g=load(meta);
const read=html=>JSON.parse(fs.readFileSync(html,'utf8').match(/const UNIT_DATA = (\[[\s\S]*?\]);\n/)[1]);const all=pages.map(read);
const sum=a=>a.reduce((x,y)=>x+y,0),id=u=>u.name+u.version+u.target+u.mode+(u.features||[]).join();
all.forEach((U,i)=>{const wall=Math.max(...U.map(u=>u.start+u.duration)),s=sum(U.map(u=>u.duration));console.log(`build ${i+1}: ${U.length} units, ${s.toFixed(0)} s in all; wall ${wall.toFixed(0)} s, ${(s/wall).toFixed(1)} at work on average`)});
const least={};for(const U of all)for(const u of U){const k=id(u);if(!least[k]||u.duration<least[k].duration)least[k]=u}const U=Object.values(least);
const own=U.filter(u=>g[u.name]),units=own.map(u=>{const lib=!/test|bin|example/.test(u.target);return {crate:u.name,target:u.target,lib,secs:u.duration,meta:lib?(u.rmeta_time??u.duration):u.duration}});
console.log(`at the least seconds: ${U.length} units, ${sum(U.map(u=>u.duration)).toFixed(0)} s. Our crates: ${units.length} units, ${units.filter(u=>u.lib).length} libraries ${sum(units.filter(u=>u.lib).map(u=>u.secs)).toFixed(0)} s, tests and programs ${sum(units.filter(u=>!u.lib).map(u=>u.secs)).toFixed(0)} s`);
const libs={};const dup=units.filter(u=>u.lib&&libs[u.crate]||(u.lib&&!(libs[u.crate]=u)));console.log('libraries compiled twice:',dup.map(u=>u.crate).join(' ')||'none');
const share={};for(const u of Object.values(libs))share[u.crate]=u.meta/u.secs;const sh=Object.values(share).sort((a,b)=>a-b);
console.log('of a library\'s seconds, those before its metadata: middle',sh[sh.length>>1].toFixed(2),'of all seconds',(sum(Object.values(libs).map(u=>u.meta))/sum(Object.values(libs).map(u=>u.secs))).toFixed(2));
fs.writeFileSync(out,JSON.stringify({share,units}));
for(const n of [1,2,6,8,12,22,99]){const a=lay(g,units,n).end,f=lay(g,units,n,{free:1}).end;console.log(`${n} places: as it is ${a.toFixed(0)} s, none waiting ${f.toFixed(0)} s, the chains' cost ${(a-f).toFixed(0)} s`)}
// every chain, by the unit it ends in: its seconds on places without end
const ends=units.filter(u=>!u.lib).map(u=>{const us=Object.values(libs).filter(l=>under(g,[u.crate,...g[u.crate].lib,...g[u.crate].dev]).has(l.crate)).concat([u]);const r=lay(g,us,999);return {u,end:r.end,path:r.path.map(i=>us[i]),n:us.length}}).sort((a,b)=>b.end-a.end);
const depth={},d=n=>depth[n]??=1+Math.max(0,...g[n].lib.map(d));Object.keys(g).forEach(d);console.log(`deepest: ${Math.max(...Object.values(depth))} libraries one on another; ${ends.length} tests and programs, each the end of a longest chain: middle ${ends[ends.length>>1].end.toFixed(0)} s, longest ${ends[0].end.toFixed(0)} s`);
for(const e of ends.slice(0,10))console.log(`${e.end.toFixed(0)} s: ${e.path.map((u,i)=>u.crate.replace('karo_','')+(u.lib?'':' ['+(u.target.trim()||'test')+']')+' '+(i<e.path.length-1&&e.path[i+1].lib?u.meta:u.secs).toFixed(0)).join(' > ')}`);
console.log('on how many of those chains each library stands:');const c={};ends.forEach(e=>e.path.forEach(u=>u.lib&&(c[u.crate]=(c[u.crate]||0)+1)));console.log(Object.entries(c).sort((a,b)=>b[1]-a[1]).slice(0,14).map(x=>x.join(' ')).join(', '));
console.log('\na change at a foot, all above compiled whole: crate, units, seconds of work, longest chain s, at 6 places s, none waiting at 6 places s');
for(const f of Object.keys(g).filter(f=>libs[f])){const us=units.filter(u=>under(g,u.lib?[u.crate]:[u.crate,...g[u.crate].dev]).has(f));(c.feet??=[]).push([f,us.length,sum(us.map(u=>u.secs)),lay(g,us,999).end,lay(g,us,6).end,lay(g,us,6,{free:1}).end])}
for(const r of c.feet.sort((a,b)=>b[3]-a[3]).slice(0,14))console.log(r[0].padEnd(26),String(r[1]).padStart(4),...r.slice(2).map(x=>x.toFixed(0).padStart(6)));
const long=lay(g,units,999).end,at6=lay(g,units,6).end,E=Object.entries(g).flatMap(([a,v])=>v.lib.map(x=>a+'>'+x));
const cut=E.map(k=>(forget(),[k,long-lay(g,units,999,{cut:k}).end,at6-lay(g,units,6,{cut:k}).end])).sort((a,b)=>b[1]-a[1]);console.log(`\nof ${E.length} dependencies, each left out alone: s off the longest chain, s off the build at 6 places`);for(const x of cut.slice(0,6))console.log(x[0].padEnd(50),x[1].toFixed(1).padStart(6),x[2].toFixed(1).padStart(6));
