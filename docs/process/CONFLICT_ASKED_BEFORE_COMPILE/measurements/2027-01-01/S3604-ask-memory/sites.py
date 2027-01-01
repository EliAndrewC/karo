# lists the sites that allocate the most, by their nearest karo callers: sites.py <a file of valgrind --tool=dhat --num-callers=40> <callers>
import json,sys,re,collections
d=json.load(open(sys.argv[1]));ft=d['ftbl'];tot=collections.Counter();n=collections.Counter();big=collections.Counter()
def short(f):
    f=re.sub(r'^0x[0-9A-F]+: ','',f);m=re.match(r'(.*) \(([^()]*)\)$',f);a,b=(m[1],m[2]) if m else (f,'')
    return a,b
for p in d['pps']:
    fr=[short(ft[i]) for i in p['fs']]
    k=[f'{b}' for a,b in fr if ('karo' in a or re.search(r'(sections|status|held|kept|once|refusal|plan_text|task_view|archive|inside|small|tick|approach|answers|lane_log)[a-z_]*\.rs',b)) and not re.search('raw_vec|alloc',b)][:int(sys.argv[2])]
    k=' < '.join(k); tot[k]+=p['tb'];n[k]+=p['tbk']
    if p['tb']/max(1,p['tbk'])>130000: big[k]+=p['tb']
print('total MB',sum(tot.values())/1e6,'in blocks over 128K',sum(big.values())/1e6)
print('## big');[print(f'{v/1e6:7.1f}M {n[k]:5} {k}') for k,v in big.most_common(45)]
print('## all');[print(f'{v/1e6:7.1f}M {n[k]:7} {k}') for k,v in tot.most_common(30)]
