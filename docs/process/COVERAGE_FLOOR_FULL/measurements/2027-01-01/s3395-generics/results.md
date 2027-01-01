# Generics listed for a second type (S3395, 2027-01-01)

`count.sh` over the coverage reports kept under `/ext/builds/*/cover-joined`: 1119 generic functions (file and first line, each report
counted by its own file and line, the reports together) ran for one type while a build of them for another type ran nowhere, each
of which the old reader listed as unrun. It counts the functions themselves (`_RINv` symbols), not their closures.
