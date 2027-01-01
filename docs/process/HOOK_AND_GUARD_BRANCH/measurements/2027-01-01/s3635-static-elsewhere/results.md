# The steps of `make static` in a project that holds none of our tools (S3635, 2027-01-01)

Method: `make look-script SCRIPT=docs/process/HOOK_AND_GUARD_BRANCH/measurements/2027-01-01/s3635-static-elsewhere/look.sh`, which asks the
running build of karo-sample's coordinator's tree; then the same steps by the builder's tree, in a scratch copy of karo-sample.

| what | before, by the running build | after, in the scratch copy |
|---|---|---|
| red of `guard deps --check`, `tree-scans`, dead links | 3 of 3 | `deps` by its unit test alone; `tree-scans` red for the copy's place alone (`one-root-claude-md`); no dead link, `ruff` green |
| links to files the tools no longer have | 3 | 0, dropped by one `project-links` on `develop` and `staging` |
