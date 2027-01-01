# replays the finding over 2026-12-26 to 2027-01-01, with and without the runs that name no task
grep -rh '"step":"shared-build"' /karo/.git/karo-events --include=*.jsonl | jq -c '{t1,clone,make,task,hits,misses,step}' > /tmp/standalone-s3259-all.jsonl
node -e '
const rows=require("fs").readFileSync("/tmp/standalone-s3259-all.jsonl","utf8").trim().split("\n").map(JSON.parse).filter(r=>/\/b\d+$/.test(r.clone)&&r.t1).sort((a,b)=>a.t1<b.t1?-1:1);
console.log(rows[0].t1,rows.length);
for(const [n,f] of [["all",()=>1],["with a task",r=>r.task]]){let last=0,o=[];const use=rows.filter(f).map(r=>({...r,t:Date.parse(r.t1)}));
for(const r of use){const s=Math.max(last,r.t-36e5);let h=0,a=0;for(const q of use)if(q.t>s&&q.t<=r.t){h+=q.hits;a+=q.hits+q.misses} if(a>=100&&h*100<a*25){o.push(r.t1.slice(5,16)+" "+h+"/"+a);last=r.t}}
console.log(n,o.length,o.join(", "))}'
