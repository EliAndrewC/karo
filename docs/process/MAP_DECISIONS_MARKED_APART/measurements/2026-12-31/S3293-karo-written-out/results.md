# S3293: running code that writes /karo out as the one main checkout

2026-12-31. `bash count.sh written` counts such lines of running code (tests, comments, documents and the made-up messages of `worst.rs` left out): 0 after S3293.
Before it, 532 T30's list of 27 lines (`532-T30-karo-paths.txt`), of which one is `.claude/settings.json` and one `worst.rs`, left as they are.
`bash count.sh callers` counts the calls of the resolver `layout::checkout`: 9 after S3293, 0 before.
