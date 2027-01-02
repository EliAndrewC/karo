// How much of each of our libraries' machine code was made there from generic code of another of our crates: the most dyn Trait at the boundaries could take out.
// usage: node generic.js <target dir>/debug/deps
const fs=require('fs'),{execFileSync}=require('child_process');const dir=process.argv[2],rows=[],top={};
for(const f of fs.readdirSync(dir).filter(f=>/^libkaro_.*\.rlib$/.test(f))){const own=f.slice(3).replace(/-\w+\.rlib$/,''),r={own,all:0,mine:0,other:0,n:0,rust:0,rest:0};
 for(const l of execFileSync('nm',['-C','-S','--defined-only',dir+'/'+f],{maxBuffer:1e9,stdio:['ignore','pipe','ignore']}).toString().split('\n')){
  const m=l.match(/^\w+ (\w+) [tTwW] (.*)$/);if(!m)continue;const s=parseInt(m[1],16),name=m[2],c=(name.replace(/^<+/,'').replace(/^&(mut )?/,'').match(/^\w+/)||[''])[0];
  // `<A as of::another::Trait>::f`: A's crate; a function of ours by the crate its path begins with
  r.all+=s;if(c===own)r.mine+=s;else if(c.startsWith('karo_')){r.other+=s;r.n++;const k=name.replace(/<.*/,'');top[k]=(top[k]||0)+s}else if(/^(core|alloc|std)$/.test(c))r.rust+=s;else r.rest+=s}
 rows.push(r)}
const t=k=>rows.reduce((a,r)=>a+r[k],0),p=k=>(100*t(k)/t('all')).toFixed(2)+'%';
console.log(`${rows.length} libraries, ${t('all')} bytes of functions: the crate's own ${p('mine')}, made from another of our crates ${p('other')} (${t('n')} functions), from the standard library ${p('rust')}, from outside crates ${p('rest')}`);
console.log('most from another of our crates:');for(const r of rows.sort((a,b)=>b.other/b.all-a.other/a.all).slice(0,6))console.log(' ',r.own,(100*r.other/r.all).toFixed(1)+'%',r.other,'bytes');
console.log('the functions made most, by bytes:');for(const [k,v] of Object.entries(top).sort((a,b)=>b[1]-a[1]).slice(0,8))console.log(' ',k||'(methods of a type, all together)',v);
