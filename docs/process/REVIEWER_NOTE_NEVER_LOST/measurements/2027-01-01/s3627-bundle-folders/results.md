# S3627: the coverage-bundle folders

`folders.sh <day>` counts the folders under `<git common dir>/karo-coverage/` made since that day (`FOLDERS`) and those with no `bundle-01.md` (`EMPTY`). The
fault, seen by S3429 on 2027-01-01: two runs both wrote `karo-coverage/20270101T150517Z`. An overwrite leaves no trace in the folder, so no script counts it.
