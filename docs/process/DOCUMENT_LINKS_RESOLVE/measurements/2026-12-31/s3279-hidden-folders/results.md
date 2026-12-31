# S3279: hidden folders the md-links scan met (2026-12-31)

`make look-script SCRIPT=docs/process/DOCUMENT_LINKS_RESOLVE/measurements/2026-12-31/s3279-hidden-folders/hidden.py ARGS="2026-12-30T00:00:00Z /diagram"`, on the code before the change:

- runs red in hidden folders: 1 (2026-12-31T10:29Z, three pages of `.roll-*` folders under `pool/hamlets/`), of 184 lane logs and 7 transcripts that hold a red.
- tracked pages passed over: 0, in /diagram; 0 in /karo.
- pages passed over: 4, each in a `.roll-*` folder of /diagram; 0 in /karo.

Bounds: a red is found by the scan's own words in a lane log or a tool's result in a transcript; a run kept in neither is not counted.
