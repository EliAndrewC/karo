// What the week's builds take laid on 6 places by the crates as they stood before S3789's move and as they stand after it, by day and by who built.
// usage: node moved.js <graph.js> <metadata before> <metadata after> <builds.jsonl of builds.js> <clean.json of clean.js> [from ISO]
const fs=require('fs');const [,,graph,before,after,file,clean,from='']=process.argv;const {load,lay,forget}=require(require('path').resolve(graph));
const share=JSON.parse(fs.readFileSync(clean,'utf8')).share;
const builds=fs.readFileSync(file,'utf8').trim().split('\n').map(l=>JSON.parse(l)).filter(b=>b.units&&b.t>=from);
for(const b of builds){const seen={};b.u=b.units.map(([c,l,s])=>({crate:c,lib:!!l,secs:s,meta:l?s*(share[c]??1):s})).filter(x=>{if(!x.lib)return true;if(seen[x.crate]){seen[x.crate].secs=Math.max(seen[x.crate].secs,x.secs);return false}return seen[x.crate]=x})}
const end=f=>{forget();const g=load(f);return builds.map(b=>lay(g,b.u,6).end)};const a=end(before),z=end(after);
const say=(name,keep)=>{let was=0,now=0,sooner=[],later=0;builds.forEach((b,i)=>{if(!keep(b))return;was+=a[i];now+=z[i];const d=a[i]-z[i];if(d>0.05)sooner.push(d);if(d<-0.05)later++});
 sooner.sort((x,y)=>x-y);console.log(`${name.padEnd(10)} ${(was/60).toFixed(0).padStart(5)} min before, ${(now/60).toFixed(0).padStart(5)} after, spared ${((was-now)/60).toFixed(1)} (${(100*(was-now)/(was||1)).toFixed(2)}%); ${sooner.length} builds sooner, middle ${(sooner[sooner.length>>1]??0).toFixed(1)} s; ${later} later`)};
say('all',()=>true);say('builders',b=>b.who==='builders');say('promotion',b=>b.who==='promotion');for(const d of [...new Set(builds.map(b=>b.t.slice(0,10)))].sort())say(d,b=>b.t.startsWith(d));
