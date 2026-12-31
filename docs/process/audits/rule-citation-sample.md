# Rule citations, a random sample of 10 (S3160, the GM, 2026-12-30)

**Result:** 0 of 10 places were wrong. All 10 were IN-STEP, so the audit stopped at 10, as its task says; no second draw of 20.

**What that allows.** With 0 of 10, the exact 95% range of the true share of wrong places is 0% to 31%, for serious mismatches and edge cases
alike. It does not show that serious mismatches are under 5% or edge cases under 20% (the GM's bars). Had 19% been wrong, the share the
earlier checks found (F534 `agreed.md`, "Reviews by a model"; their places were not drawn at random), 10 clean ones would come up about 12% of
the time.

**By seriousness:** serious 0, edge case 0, wording only 0. No mismatch to list.

**The draw.** The list is `make claims-owed KIND=process` at 3054ea3f84a, summary lines dropped: 5,864 places (F534 counted 5,907; the
difference was not traced). These are the places owed a check, not every citation. Every line equally likely:
`LC_ALL=C shuf --random-source=<(openssl enc -aes-256-ctr -pass pass:3160 -nosalt -md sha256 </dev/zero) list.txt | head -30`, lines 1-10
used; run again on 2026-12-30 it gave the same 30.

**The judge.** One `process-drift` agent (a57e0fd90c292d304) on a bundle of those 10 alone, one reading each; its IN-STEPs were not
read again by anyone.

**Cost.** 138k tokens in (63k cached) and 4.6k out, 35 s. At the same batch of 10, the whole 5,907 would be about 84 M tokens in and out,
cached ones counted in full; bigger batches would share the fixed part, so less. F534's estimate, from 218 earlier checks, was about 34 M weighted.

**Files** (`specs/open/standalone-tasks/measurements/`): `S3160-places.txt` (the list), `S3160-draw.txt` (the 30 in draw order),
`S3160-reply.md` (the verdicts).

**Decided:** nothing. Whether an overhaul feature is filed is the GM's call; none was filed and nothing mended.
