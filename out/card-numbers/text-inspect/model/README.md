# My model of card numbers (rules version 21), written from the text alone

Python 3, standard library only. Run from this folder.

- `cardrules/`: versions 1 to 12, from my earlier inspections, extended.
- `resolver21.py`: the list, the resolver, the entries of the file, VN1 to VN6.
- `stated_v21.py`: the values that examples N01 to N22 state, against the model.
- `gen21.py`, `random21.py`: my streams, and the invariants and twins over them.
- `run21.py [runs] [first seed]`: the kill and power-cut model. `plant_mine.py`: 14 defects in it.
- `vn_restart.py`: which restart faults VN1 to VN6 see.
- `world21_judge.py`: W2 to W24 on a version 21 stream. `world21.py`: the same, then older mutation kinds.
- `compare21.py`, `plant_theirs_model.py`, `plant_theirs_kills.py`, `plant_docs.py`, `vn_lives.py`: run against a copy of the author's programs. The path of that copy stands at the top of each and has to be changed.

The files with other versions in their names belong to the earlier versions.
