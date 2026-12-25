# sk-mid-year-rule

See `FOR-INSPECTOR.md` for files, forks and provisional answers. Commit `9c153bb`.

## Evidence
`evidence/` holds a scratch extension to version 4 of the earlier Python model A (`model4.py`) and its checks. The scripts import from `/home/claude/nc/scratch/sk-mid-year-rule/`. Run there:
- `python3 check_md.py`: the numeric columns of L1 to L13 and all 12 hashes are parsed from the examples file and agree.
- `python3 cases.py`, `switch.py`, `final.py`: print the values behind L14 to L24 and W1 to W15. These were transcribed by hand and compared by eye.
- `python3 fuzz4.py 600`: 600 random hostile streams; 1,456 changed runs equal the throughout run at every barrier, 511 of them at an E inside a window; 538 runs that change back and forth; V26 to V30 hold; WIRE-149 and WIRE-150 hold.

## Not verified
- The model and the text have one author. This is no independent check.
- Nothing ran on nanocrick. The claim R4 itself is not shown.
- W14 and SWITCH-009 to 018 describe programs that do not exist.
- No regulation text was opened. The one citation, 12 CFR 1026.2(a)(4), rests on the registry's grade.

## Breaks
None.
