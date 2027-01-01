# traces one start of a launcher N times and prints each line's least gap to the next, dearest first: tr.sh <n> <launcher> <word>...
n=$1; shift; d=$(mktemp -d ${TMPDIR:-/tmp}/tr.XXXX)
for i in $(seq $n); do PS4='+${EPOCHREALTIME} ${BASH_SOURCE##*/}:${LINENO} ' BASH_XTRACEFD=9 bash -x "$@" 9> $d/$i > /dev/null 2>&1; done
echo "lines $(grep -c . $d/1) in $d"
python3 - $d $n <<'P'
import sys,re,glob,collections
tot=[];per=collections.defaultdict(list);cnt={}
for i in range(1,int(sys.argv[2])+1):
  L=[m.groups() for m in (re.match(r'\++(\d+\.\d+) (\S+) ?(.*)',l) for l in open(f'{sys.argv[1]}/{i}')) if m]
  a=collections.Counter();c=collections.Counter();tx={}
  for x,y in zip(L,L[1:]): a[x[1]]+=float(y[0])-float(x[0]);c[x[1]]+=1;tx.setdefault(x[1],x[2][:110])
  tot.append(float(L[-1][0])-float(L[0][0]))
  for k in a: per[k].append(a[k]);cnt[k]=(c[k],tx[k])
print('wall least %.1f ms'%(1000*min(tot)))
for k,v in sorted(per.items(),key=lambda t:-min(t[1]))[:32]: print('%6.1f ms %4d %s  %s'%(1000*min(v),cnt[k][0],k,cnt[k][1]))
P
