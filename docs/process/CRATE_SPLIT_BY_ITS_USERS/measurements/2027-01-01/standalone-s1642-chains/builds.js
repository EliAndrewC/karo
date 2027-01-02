// The green test builds of the event logs, one compact line each, read line by line so that no log is held whole.
// usage: node builds.js <cargo metadata json> <events dir> <from ISO> > builds.jsonl
const fs=require('fs'),rl=require('readline'),{load}=require('./graph.js');const [,,meta,dir,from]=process.argv;const g=load(meta);
const nm=s=>s.replace(/^l7r_/,'karo_').replace(/^l7r-/,'karo-');let red=0,odd=0;
(async()=>{for(const f of fs.readdirSync(dir).filter(f=>f.endsWith('.jsonl')&&fs.statSync(dir+'/'+f).mtimeMs>Date.parse(from)))for await(const l of rl.createInterface({input:fs.createReadStream(dir+'/'+f)})){
 if(!l.includes('"units"'))continue;let e;try{e=JSON.parse(l)}catch{continue}
 if(e.step!=='build'||e.t1<from||!/\/(b\d+|check)$/.test(e.clone||''))continue;if(e.code){red++;continue}
 const units=e.units.filter(u=>u.made!==false&&u.secs!=null&&g[nm(u.crate)]).map(u=>[nm(u.crate),/^lib/.test(u.kind)?1:0,u.secs,/^dep /.test(u.why||'')?'dep '+nm(u.why.slice(4)):(u.why||'').slice(0,4)]);if(!units.length){odd++;continue}
 console.log(JSON.stringify({who:/check$/.test(e.clone)?'promotion':'builders',wall:(Date.parse(e.t1)-Date.parse(e.t0))/1e3,t:e.t1,units}))}
console.log(JSON.stringify({red,odd}))})();
