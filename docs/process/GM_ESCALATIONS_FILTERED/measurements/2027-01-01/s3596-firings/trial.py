# Runs the earlier-messages prompt four times on each flagged sentence, with the messages that stood before it.
# python3 trial.py <messages.json: [[utc, session, text], ...] of the messages that ended a turn, oldest first>, run from the tree's root
import json,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
R=json.load(open(''+(sys.argv[1] if len(sys.argv)>1 else 'messages.json')+''))
P=open('rust/guard/questions/src/guards/escalation_hooks/lapse/earlier.txt').read()
C=[("PASS","2026-12-31T23:16","questions","**Still open from my last message:** should slow guard suites be caught at promotion (my recommendation) or before hand-in?"),
("PASS","2027-01-01T05:31:53","problems","**S3462 overloaded the machine,** as we discussed."),
("PASS","2027-01-01T05:31:53","repeats","**A correction:** the two small records I said were on their way in are stuck on a conflict with F532's closed files."),
("HOLD","2026-12-31T19:57","repeats","**The coverage task also wasn't at the front when I said it was moving there.**"),
("HOLD","2026-12-31T03:26:0","repeats","**A correction on 534:** I told you all four tasks were filed, but they weren't available to builders."),
("HOLD","2027-01-01T03:15:2","repeats","**Another correction on F535.T09:** I told you its builder had been stopped."),
("HOLD","2026-12-31T22:51:1","questions","Can the 13 coverage pieces start, now that you have the S3324 report?"),
("HOLD","2026-12-31T15:46:3","repeats","When I told you it was filed, the filing was still running.")]
def run(a):
    want,t,k,s=a
    i=[n for n,r in enumerate(R) if r[0].startswith(t)][0]
    m=R[i];b=[];room=40000
    for r in reversed(R[:i]):
        if r[1]!=m[1] or r[2] in m[2]: continue
        if len(r[2])>room or len(b)==12: break
        room-=len(r[2]);b.append(r[2])
    q="THE EARLIER MESSAGES:\n"+"\n\n-----\n\n".join(b[::-1])+"\n\nTHE MESSAGE:\n"+m[2]+"\n\nTHE FLAG: "+k+"\nTHE SENTENCE:\n"+s
    o=subprocess.run(["claude","-p",q,"--model","sonnet","--effort","low","--tools","","--setting-sources","","--settings",'{"disableAllHooks":true}',"--no-session-persistence","--strict-mcp-config","--output-format","json","--system-prompt",P],capture_output=True,text=True,cwd="/tmp",stdin=subprocess.DEVNULL).stdout
    try: return want,t,k,json.loads(o)["result"][:330],len(b)
    except Exception as e: return want,t,k,"FAILED "+o[:200],len(b)
with ThreadPoolExecutor(8) as x:
    for r in x.map(run,[c for c in C for _ in range(4)]): print(*r,sep=' | ')
