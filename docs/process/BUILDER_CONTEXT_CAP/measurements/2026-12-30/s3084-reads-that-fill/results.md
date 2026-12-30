# What fills a builder's context, and what was used of it (S3084, 2026-12-30)

Builders started from 2026-12-29T18Z to 12-30T16Z, 160 in all, none sampled. 19 passed 290,000 tokens: 29.2 M of the 99.4 M of price (a token's
price in units of an Opus input token, a cached read at a tenth, output at five times).

`python3 -I reads.py 2026-12-29T18` and `python3 -I wide.py <root> 2026-12-29T18`, both beside this file.

## A trap in the transcripts

The harness writes many messages into a transcript twice, the second time in an `api-request-blob` row. The script the task came with, `cap.py`, reads
both: it gives S2431's and S2457's first builders 948,000 and 685,000 characters of reads. Counted once they are 535,000 and 458,000, which agrees
with the 531,000 and 467,000 of the task's notes. Prices go by the message's id and are right either way. `make builder-turns` and `make
builder-context` read `user` and `assistant` rows alone.

## What was read, and what of it was used

| | past 290k (19) | under it (141) |
|---|---:|---:|
| Rust function text printed, characters a builder | 120,800 | 39,900 |
| of it in functions never named again | 54% | 56% |
| `.rs` files named in reads, the middle builder | 35 | 7 |
| read refusals | 42 | 106 |
| of them naming a Rust file | 36 | 64 |
| characters never named again, of files a refusal had named, a refusal | 11,700 | 10,700 |

"Never named again" means that the function's name is in no later command, edit or sentence of the builder. A function read to understand another
counts so too, and is no waste: the share is a bound from above.

13 of the 19 had a next builder of the same task. The first of each read 1,716,000 characters, of which 563,000 (33%) the one before had printed.

## Can a title tell?

| the title | past 290k | the rest |
|---|---:|---:|
| names 4 or more Rust files or modules | 4 of 9 | 13 of 123 |
| names 3 or more | 4 of 13 | 13 of 119 |
| is 600 letters or longer | 14 of 65 | 3 of 67 |

No mark both finds most of them and is mostly right. So nothing is split by a program.

## What it may save (a GUESS, worked out and not measured)

A token read costs some 4 of price: 1.25 to write and a tenth at each of about 27 later calls. All function text never named again is then at most
some 4.4 M of the 99.4 M; what follows a refusal, where the list now stands, at most some 1.2 M. Half of the second is a fair hope: 0.6 M, under 1%.
Of the 29.2 M, most is the work of large tasks and stays.
