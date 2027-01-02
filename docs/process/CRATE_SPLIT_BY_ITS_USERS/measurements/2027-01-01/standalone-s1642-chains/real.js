// What the chains cost in the builds that really ran: each build's units laid on N places, as the crates stand on one another and then as if none did.
// usage: node real.js <cargo metadata json> <builds.jsonl of builds.js> <clean.json of clean.js, or -> [cuts]
const fs=require('fs'),{load,lay,under,forget}=require('./graph.js');const [,,meta,file,clean,cuts]=process.argv;const g=load(meta);
const share=clean==='-'?{}:JSON.parse(fs.readFileSync(clean,'utf8')).share;
const builds=[];let left;for(const l of fs.readFileSync(file,'utf8').trim().split('\n')){const e=JSON.parse(l);if(!e.units){left=e;continue}
 // one library compiled twice in a build (two feature sets) is laid once, at its longer
 const seen={};e.units=e.units.map(([c,l,s,why])=>({crate:c,lib:!!l,secs:s,meta:l?s*(share[c]??1):s,why})).filter(u=>{if(!u.lib)return true;if(seen[u.crate]){seen[u.crate].secs=Math.max(seen[u.crate].secs,u.secs);return false}seen[u.crate]=u;return true});builds.push(e)}
const {red,odd}=left;const from=builds.map(b=>b.t).sort()[0];
const min=x=>(x/60).toFixed(0).padStart(6),sum=a=>a.reduce((x,y)=>x+y,0);
console.log(`${builds.length} green builds from ${from} to ${builds.map(b=>b.t).sort().pop()}; left out: ${red} red, ${odd} with no crate of today's`);
for(const who of ['builders','promotion'])for(const whole of [0,1]){const bs=builds.filter(b=>b.who===who);
 console.log(`\n${who}, ${bs.length} builds, ${min(sum(bs.map(b=>b.wall)))} min of wall, ${min(sum(bs.flatMap(b=>b.units.map(u=>u.secs))))} min of units; a library above starts at ${whole?'the whole of':'the metadata of'} the one below`);
 for(const n of [2,6,99]){const a=bs.map(b=>lay(g,b.units,n,{whole}).end),f=bs.map(b=>lay(g,b.units,n,{free:1}).end);const c=a.map((x,i)=>x-f[i]).sort((x,y)=>y-x);
  console.log(` ${n} places: as it is ${min(sum(a))}  none waiting ${min(sum(f))}  the chains' cost ${min(sum(c))} min, ${(100*sum(c)/sum(a)).toFixed(1)}%; a build's middle ${c[c.length>>1].toFixed(1)} s, slowest tenth ${c[Math.floor(c.length/10)].toFixed(1)} s, most ${c[0].toFixed(0)} s`)}}
const feet={};for(const b of builds){const e=new Set(b.units.filter(u=>u.why.startsWith('file')).map(u=>u.crate));if(e.size!==1||!b.units.some(u=>u.lib&&u.crate===[...e][0]&&u.why.startsWith('file')))continue;const c=[...e][0];(feet[c]??=[]).push(b)}
console.log('\nbuilds in which one library alone had been edited: crate, builds, middle units, middle wall s, all wall min, middle longest chain s');
const mid=a=>a.sort((x,y)=>x-y)[a.length>>1];for(const [c,bs] of Object.entries(feet).sort((a,b)=>sum(b[1].map(x=>x.wall))-sum(a[1].map(x=>x.wall))).slice(0,25))console.log(c.padEnd(28),String(bs.length).padStart(5),String(mid(bs.map(b=>b.units.length))).padStart(4),mid(bs.map(b=>b.wall)).toFixed(0).padStart(5),min(sum(bs.map(b=>b.wall))),mid(bs.map(b=>lay(g,b.units,99).end)).toFixed(0).padStart(5));
if(cuts){ // each dependency left out alone: what is then not compiled, and not waited for, at 6 places. The most a cut of it could spare.
 const edges=Object.entries(g).flatMap(([a,v])=>v.lib.map(d=>a+'>'+d)),base=builds.map(b=>lay(g,b.units,6).end),all=sum(base);const out=[];
 let idle=0;const whole=Object.fromEntries(Object.keys(g).map(c=>[c,under(g,[c]).size]));
 for(const cut of edges){forget();
  // where every crate still stands on all it stood on, by way of another, dropping this one changes nothing
  if(Object.keys(g).every(c=>under(g,[c],cut).size===whole[c])){idle++;continue}
  const [a,d]=cut.split('>');let order=0,full=0,n=0;builds.forEach((b,i)=>{const u=b.units;if(!u.some(x=>x.crate===d&&x.lib)||!u.some(x=>x.crate===a))return;
   const o=base[i]-Math.min(base[i],lay(g,u,6,{cut}).end);order+=o;
   // what began it: a library with a cause of its own, or one a unit names as its cause that an earlier build had compiled
   const here=new Set(u.filter(x=>x.lib).map(x=>x.crate)),dep=x=>x.why.startsWith('dep ')&&g[x.why.slice(4)]?x.why.slice(4):null;
   const began=new Set(u.filter(x=>x.lib&&!dep(x)).map(x=>x.crate));u.forEach(x=>{const d=dep(x);if(d&&!here.has(d))began.add(d)});
   const met=(x,c)=>[...under(g,[x.crate,...(x.lib?[]:g[x.crate].dev)],c)].some(y=>began.has(y)&&!(x.lib&&y===x.crate));
   const need=x=>!dep(x)||met(x,cut)||!met(x);
   const keep=u.filter(need);n+=u.length-keep.length;full+=keep.length===u.length?o:base[i]-Math.min(base[i],keep.length?lay(g,keep,6,{cut}).end:0)});out.push([cut,order/60,full/60,n])}
 console.log(`\n${edges.length} dependencies, each left out alone (${idle} change nothing, the crate being needed by way of another), of ${(all/60).toFixed(0)} min at 6 places: min spared by not waiting, min spared by not compiling either, compiles spared`);
 for(const o of out.sort((a,b)=>b[2]-a[2]).slice(0,15))console.log(o[0].padEnd(52),o[1].toFixed(1).padStart(6),o[2].toFixed(1).padStart(6),(100*o[2]/(all/60)).toFixed(2)+'%',o[3]);
 console.log('by waiting alone:');for(const o of out.sort((a,b)=>b[1]-a[1]).slice(0,5))console.log(o[0].padEnd(52),o[1].toFixed(1).padStart(6),(100*o[1]/(all/60)).toFixed(2)+'%')}
