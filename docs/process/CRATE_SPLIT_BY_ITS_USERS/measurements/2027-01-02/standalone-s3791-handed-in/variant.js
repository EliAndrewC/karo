// Writes the crates' metadata with dependencies moved: node variant.js <in> <out> 'upper>lower[:dev]' ...
const fs=require('fs');const [,,i,o,...cuts]=process.argv;const m=JSON.parse(fs.readFileSync(i,'utf8'));
for(const c of cuts){const [e,dev]=c.split(':'),[a,b]=e.split('>');const p=m.packages.find(p=>p.name===a);const was=p.dependencies.length;
 const d=p.dependencies.find(x=>x.name===b&&!x.kind);if(!d)throw Error('no '+c);if(dev)d.kind='dev';else p.dependencies=p.dependencies.filter(x=>x!==d)}
fs.writeFileSync(o,JSON.stringify(m));
