"""peek.py RUN_DIR OUT_DIR EPOCH KIND ACCOUNT [INDEX]: one slot of an export of the model, field by field."""
import sys
import oracle as o
run, out, e, kind, a = sys.argv[1:6]; k = int(sys.argv[6]) if len(sys.argv) > 6 else 0
m = o.Model(**o.read_manifest(run)[0]); t = open(f'{out}/export-{e}.bin', 'rb').read()[4096:]
s = {'WORLD': lambda: 0, 'AUTH': lambda: m.auth(int(a)), 'LEDGER': lambda: m.ledger(int(a)),
     'STATEMENT': lambda: m.statement(int(a), k), 'APPROVAL': lambda: m.approval(int(a), k)}[kind]()
print(kind, a, k, {f: o.rd(t, s, spec) for f, spec in getattr(o, kind).items()})
