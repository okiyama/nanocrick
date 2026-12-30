"""Numbers the lines of the leaves' end sections and puts the numbers into the text that cites them."""
import os
import re
import subprocess
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
read = lambda n: open(os.path.join(HERE, n), encoding='utf-8').read()
FIRST = {'OPS': ('ENGINE-OPS', 97), 'TICK': ('ENGINE-TICK', 53), 'SETTLE': ('ENGINE-SETTLE', 98), 'RUN': ('ENGINE-RUN', 240), 'WORLD': ('WORLD', 604), 'PROOF': ('PROOF', 1427)}


def rules_ids():
    """key -> number of the PAY lines, by the order of the template."""
    keys = re.findall(r'^- \[ \] ([a-z0-9_]+) — ', read('pay-specs.tpl'), re.M)
    return {k: 'NC-GYM-CARD-RULES-PAY-%03d' % (n + 1) for n, k in enumerate(keys)}


def expand(stem, extra=None):
    """(design section, spec lines) of one leaf; `extra` fills words in capitals."""
    pay = rules_ids()
    specs, design = read(stem + '.specs'), read(stem + '.md')
    for a, b in (extra or {}).items():
        specs, design = specs.replace(a, b), design.replace(a, b)
    default = {'world17': 'WORLD', 'proof19': 'PROOF'}.get(stem)
    ids, nxt = {}, {k: v[1] for k, v in FIRST.items()}

    def number(m):
        fam, key = (m[1] or default).strip(), m[2]
        assert key not in ids, key
        ids[key] = 'NC-GYM-CARD-%s-%03d' % (FIRST[fam][0], nxt[fam])
        nxt[fam] += 1
        return '- [ ] **%s** — ' % ids[key]
    specs = re.sub(r'^- \[ \] (?:(OPS|TICK|SETTLE|RUN) )?([a-z0-9_]+) — ', number, specs, flags=re.M)
    used = set()

    def ref(m):
        if m[1] == 'p:':
            return '`%s`' % pay[m[2]]
        used.add(m[2])
        return '`%s`' % ids[m[2]]
    pat = r'\{(p:)?([a-z0-9_]+)\}'
    specs = re.sub(pat, ref, specs)
    used.clear()
    # a run of neighbouring keys in the design
    design = re.sub(pat, ref, design)
    missing = [k for k in ids if k not in used and not any(ids[a] < ids[k] < ids[b] for a, b in re.findall(r'\{([a-z0-9_]+)\} to \{([a-z0-9_]+)\}', read(stem + '.md')))]
    assert not missing, (stem, 'no text of the design cites', missing)
    return design, specs, ids


if __name__ == '__main__':
    for s in sys.argv[1:]:
        d, p, i = expand(s)
        print(s, len(i), 'lines', min(i.values()), max(i.values()))
