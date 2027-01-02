# The builders started on an API key, and how many worked a research task (2027-01-02, S1112)

`python3 docs/process/BUILDER_ACCOUNT_BY_KNOB/measurements/2027-01-02/s1112-research-on-key/keyed.py 2026-12-01T00:00:00Z /diagram`, before the
change landed. It reads the launches, the runner's lines and the task files of this clone and of the map project's, and writes nothing.

```
on a key 202, 0 of a task whose file was not found
refused as research 0
research on a key 0
refused though no research 0
starts asked 5164
```

No builder worked a research task on a key. So the refusal would have caught none and stopped none of the 202.

Bounds: a fix-up or repair is not counted, nor a page session, which the map project starts; a task's marks are read as they stand now.
