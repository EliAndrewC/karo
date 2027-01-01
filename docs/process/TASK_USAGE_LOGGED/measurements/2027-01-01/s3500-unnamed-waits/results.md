# The waits that `make ttt` tells with no word of what they were for (2027-01-01, S3500)

`python3 -I unnamed.py 2026-12-31T20:00:00Z`, over the pages kept in the git common directory's `karo-ttt-pages`: 15.4% of 5,078 min, on 71 pages, before
the change. A task told on two pages counts twice. The steps of three tasks told by hand, before and after, are in
`docs/process/CHECK_OUTLIVES_ITS_CALL/measurements/2027-01-01/s3500-waits/results.md`: 67.9 min and 0.1.

The new lookup costs 0.032 s in all for 204 waits, the slowest 2.2 ms, by a timer put around it for one run over 22:00Z to 05:42Z, built with no
optimizing. In the whole report's processor seconds it cannot be seen: 196 and 154 without it, 115 and 208 with it, the machine loaded. On the page of that
window the share with no name was 3.8% of 178 min before and is 0.1%.
