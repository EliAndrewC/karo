// What several dependencies dropped at once would spare the week's builds, by no longer waiting, on 6 places.
// usage: node together.js <cargo metadata json> <builds.jsonl> <clean.json> '<upper>><lower>' ...
const fs=require('fs'),{load,lay,forget}=require('./graph.js');const [,,meta,file,clean,...cuts]=process.argv;const share=JSON.parse(fs.readFileSync(clean,'utf8')).share;
const week=g=>{forget();let t=0;for(const l of fs.readFileSync(file,'utf8').trim().split('\n')){const b=JSON.parse(l);if(!b.units)continue;const seen={};
 const u=b.units.map(([c,l,s])=>({crate:c,lib:!!l,secs:s,meta:l?s*(share[c]??1):s})).filter(x=>{if(!x.lib)return true;if(seen[x.crate]){seen[x.crate].secs=Math.max(seen[x.crate].secs,x.secs);return false}return seen[x.crate]=x});t+=lay(g,u,6).end}return t/60};
const g=load(meta),was=week(g);for(const c of cuts){const [a,b]=c.split('>');g[a].lib=g[a].lib.filter(x=>x!==b)}const now=week(g);
console.log(`${cuts.join(', ')}: ${was.toFixed(0)} min, ${now.toFixed(0)} without, ${(was-now).toFixed(0)} spared (${(100*(was-now)/was).toFixed(2)}%)`);
