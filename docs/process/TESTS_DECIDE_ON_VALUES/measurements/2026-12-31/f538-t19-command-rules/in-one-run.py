# seconds each test takes inside one single-threaded run of a test program, the longest first, and their sum by module
import sys,time,subprocess,collections
p=subprocess.Popen([sys.argv[1],'--test-threads=1'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,bufsize=0)
t=time.time();r=[];buf=b''
while True:
    c=p.stdout.read(1)
    if not c:break
    buf+=c
    if c==b'\n':
        n=time.time()
        if buf.startswith(b'test guards'): r.append((n-t,buf.split()[1].decode()))
        t=n;buf=b''
r.sort(reverse=True)
m=collections.Counter()
for s,n in r: m['::'.join(n.split('::')[1:4])]+=s
for s,n in r[:40]: print('%.2f %s'%(s,n))
print('sum %.1f'%sum(s for s,_ in r))
for k,v in m.most_common(14): print('%.1f %s'%(v,k))
