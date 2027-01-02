# Work that `develop` already held, among the longest waits of the kept looks (S3778)

Taken by `laid.py 2026-12-30T00:00:00Z` on 2027-01-02, before the change landed, over the 178 longest waits that the looks kept since then name.
One counts where it is a merge that brings `develop`'s own work back, or where every file of it had been laid onto `develop` over 5 minutes before the
end that the look gave it.

```
LAID-AMONG-LONGEST 55
LOOKS-WITHOUT-A-WAIT 0
PAPERWORK-TOLD 0
```

The look of 2026-12-31T00:00:00Z to 2027-01-01T00:00:00Z, by `make pace SINCE= UNTIL= JUDGE=review-promotion` with the code before and after
(both on 2027-01-02):

| | before | after |
|---|---|---|
| changes that promotion carried | 459 | 286 |
| paperwork laid past it, told beside | not told | 189 |
| `wait-to-develop-min` | 32.8 | 32.6 |
| changes with Rust in them | 175 | 150 |
| `compile-min-a-change` | 1.0 | 1.2 |

The mean hardly moves on that day, since most paperwork had stood there as waiting for about as long as the work did; which waits are named does.
The 25 Rust changes that no longer count are 14 mends put straight onto `develop` by a fixed promotion and the 11 merges that brought them back onto
`staging`: none waited there. `compile-min-a-change` reads higher for it with no more compiled; its limit, 1.4, was set under the old count.

`make pace-report SINCE=2026-12-29T00:00:00Z`, the stretches over an hour in which `develop` took nothing while a change waited: 10 before (287, 496, 65,
112, 78, 74, 82, 76, 64 and 73 min), 4 after (82, 76, 64 and 73), the same four that `make promotion-wait` tells. In the six that went, all that waited for
over an hour was records laid onto `develop` long before: in the 496 minutes to 2026-12-30T16:15Z the first other work landed at 16:14Z.
