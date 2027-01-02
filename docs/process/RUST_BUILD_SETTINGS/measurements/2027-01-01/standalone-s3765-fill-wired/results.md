# No move of `make promotion-fix` had filled the compiler cache (S3765, 2027-01-01)

Method: `look.sh 2027-01-02T01:03:49Z`, from S3585's landing on; `develop`'s reflog over the 24 hours before 2027-01-02T02:32Z.

- FILLED 0 of 3 (r838, r839, r840), each `rust-fill` with `not_run` "promotion-fix works in the builder's tree alone": the command's wiring gave it no tree.
- `develop` moved 522 times in the day, and within 48% of the spans of 148 s, a fill's median by S3758. A fill made again at each lost swap would
  spend all three tries in about one repair of nine (0.48 cubed, were the spans independent).
- Not read yet: a fill in real use. `look.sh` reads it after the landing.
