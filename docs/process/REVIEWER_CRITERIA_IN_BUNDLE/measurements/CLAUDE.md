- How each reviewer criterion declared in an `ident.json` reaches its agent: in a bundle, by the agent's own file, or neither. `make
  look-script SCRIPT=docs/process/REVIEWER_CRITERIA_IN_BUNDLE/measurements/2027-01-02/s10-reached/reached.sh` counts it.
- The run of 2026-12-25 counted bundle writers by their call of `for_agent`, which is gone. Its commands are in its commands.txt.
- The bounds: whether an agent's own file asks the criterion's question well is not measured.
