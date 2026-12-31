# Where S2277 and S2278 start under the order as built, in tasks finished after their filing.
import replay2 as r,built
for n in ('the order that stands','five classes','measurement 250, age 0'):
    s=built.W[n][0]; print(n,{i:(r.F(s[i])-r.F(r.T[i]['f']) if i in s else 'not started') for i in ('S2277','S2278')})
