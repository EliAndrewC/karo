# The rates of a launcher start that builds (535 T45, 2027-01-01)

**Decides**: the `build` and `stored-build` rates of `tests/hooks/expected-rates.tsv`.

`rates.sh`, processor seconds a start, 7 rounds by turns, on 535 T42's two fixtures (a stand-in compiler).

| at | load, 22 cores | shell | kept build | builds | builds and stores |
|---|---|---|---|---|---|
| 19:59Z, least | 32 | 0.0015 | 0.0328 | 0.0976 | 0.2860 |
| 19:59Z, middle | 32 | 0.0059 | 0.1056 | 0.3378 | 0.8106 |
| 19:56Z, least (no shell timed) | 67 | - | 0.0448 | 0.1520 | 0.3470 |
| 535 T42, 19:40Z, least ms at 17.5 W | 20 to 28 | - | 0.025 | 0.075 | 0.208 |

**The speed**: the other rates were timed with a shell start at 0.0026; here it read 0.0015, so each figure is taken 1.73 times: kept 0.057, builds 0.17, builds and stores 0.50.
The kept start so scaled agrees with the table's `launcher`, 0.059. Beside the kept start, building takes 3.0, 3.4 and 3.0 times it, and storing 8.7, 7.7 and 8.3 times.
The power cap was not set or read for these runs; the shell yardstick stands in for it.

**Not used**: the real guard's launcher in this builder's tree read 0.16 at the least (0.28 scaled), for a builder's tree compares its sources.

**Two kinds, not one**: a start that stores takes 2.5 to 3 times one that only builds, so one rate would be that far off for one of the two.

**Not yet read**: the three suites' expected times, which the blind readers write again. `look.py` gives the look's figures.
