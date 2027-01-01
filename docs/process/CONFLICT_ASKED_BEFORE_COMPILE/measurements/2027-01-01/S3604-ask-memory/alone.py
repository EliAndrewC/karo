# times one ask's own process apart from the git processes it starts, two programs by turns: alone.py <runs> <old> <new>, from the tree asked
import os, subprocess, sys, time

env = dict(os.environ, GIT_OPTIONAL_LOCKS="0", KARO_GATE_TREE=os.getcwd(), KARO_GATE_AS_BUILT="1", KARO_GATE_NO_BUILD="1")
tick = os.sysconf("SC_CLK_TCK")
for _ in range(int(sys.argv[1])):
    for name, program in (("old", sys.argv[2]), ("new", sys.argv[3])):
        began = time.time()
        p = subprocess.Popen([program, "meets-staging", "asks"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        os.waitid(os.P_PID, p.pid, os.WEXITED | os.WNOWAIT)
        f = open(f"/proc/{p.pid}/stat").read().rsplit(")", 1)[1].split()
        wall = time.time() - began
        _, _, used = os.wait4(p.pid, 0)
        s = lambda i: int(f[i]) / tick
        print(f"{name} wall {wall:.2f} own user {s(11):.2f} system {s(12):.2f} faults {f[7]} peak MiB {used.ru_maxrss // 1024} | git user {s(13):.2f} system {s(14):.2f} faults {f[8]}")
