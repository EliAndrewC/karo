# price of finished runs, in k of fresh Opus tokens, by S2536's weights: usage: price.py <run.json>...
import json,sys
for f in sys.argv[1:]:
    try: r=json.load(open(f))
    except ValueError: print(f.split('trial/')[-1],'unfinished'); continue
    tot=0
    for m,u in r['modelUsage'].items():
        z=.5 if 'sonnet' in m else .025 if 'haiku' in m else 1
        w1=u.get('cacheCreationEphemeral1hInputTokens',0); w=u['cacheCreationInputTokens']
        tot+=z*(u['inputTokens']+2*w1+1.25*(w-w1)+.05*u['cacheReadInputTokens']+5*u['outputTokens'])
    print(f.split('trial/')[-1],','.join(r['modelUsage']),'turns',r['num_turns'],'out',sum(u['outputTokens'] for u in r['modelUsage'].values()),'s',round(r['duration_ms']/1000),'price_k',round(tot/1000))
