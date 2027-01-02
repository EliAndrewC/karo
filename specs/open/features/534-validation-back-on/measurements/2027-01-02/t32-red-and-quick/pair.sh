# Times the three checks in two unoptimized builds by turns, b7's with the old code and b1's with the new, in processor seconds.
cd /karo/.worktrees/b1; TIMEFORMAT='%R real %U user %S sys'
C=~/.cache/l7r-cargo-target; O=$C/b7/cheap/karo-gate-checks; N=$C/b1/cheap/karo-gate-checks
for i in 1 2 3; do for c in house-style-delta md-size process-idents; do a=.; [ $c = md-size ] && a=
 echo -n "old $c "; time $O check $c $a >/tmp/534-t32-o-$c 2>&1
 echo -n "new $c "; time $N check $c $a >/tmp/534-t32-n-$c 2>&1
done; done; cat /proc/loadavg
