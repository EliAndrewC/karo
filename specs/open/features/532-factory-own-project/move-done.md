# The move, as it was made (F532.T40), 2026-12-29

The steps are `move-steps.md`'s. From the first step to the last, 1:52 to 2:23 PM ET.

| step | when (ET) | took | what was seen |
|---|---|---|---|
| 1 | 1:52 to 1:56 PM | about 4 min | staging and develop at e9f002f221; tools lock free after 100 s; the watchdog stopped at 1:42 PM |
| 2 to 6 | 1:56 PM | 114 s | 46,740 files, 19,116 in karo, 27,701 in the map project, 0 lost; 8 placed by hand, S2836 to the map project |
| 7 | 1:58 PM | 33 s | 416 refs renamed, none left; the backups in l7r-handoffs/kept stay in /diagram, as the steps say |
| 8 | 1:59 PM | 22 s | gate and guard compile |
| 9 | 1:59 to 2:05 PM | 220 s the build | first try 3 s and red (stale src, above); running = good.a058242a85 |
| 10 | 2:05 PM | 5 s | 764 tasks open; tree b1 given, builder-checks exit 0 with nothing changed in it |
| 11 | 2:06 to 2:10 PM | 229 s | develop d588271687 and main 9a7fb23c19 on GitHub, default branch develop |
| 12 | 2:10 to 2:14 PM | 6 s, the map programs 248 s | develop and staging of /diagram at ad46d6851d; its own guards answer |
| 13 | 2:15 to 2:21 PM | 6 min | the session restarted in /karo by Host; its five checks pass |
| 14 | 2:22 to 2:23 PM | about 2 min | /diagram pushed (develop ad46d6851d); the promotion runner started; the compile cache found under its old name and given back |

What was mended on the way, and why:

- pool.sh wrote the registry on one line, which tool-source.sh cannot read: mended in the script (an item a line).
- ~/.cache/l7r-tools/src held the old develop's files (its index had been removed): moved to src.before-move, then built in 220 s.
- Old watchers of /diagram (stall-watchdog, watchdog-guard, idle-check) ended by pid.
- /ext/builds/.karo-drive-present made beside the old marker: without it every folder goes back to the laptop.
- After the restart: ~/.cache/l7r-sccache (21 GB) and l7r-build-slots were still under their old names, Karo reads karo-sccache and karo-build-slots, so it began with an empty compile cache: renamed at 2:22 PM ET, a link left under each old name.
