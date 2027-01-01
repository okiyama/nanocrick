import re
def sub(f,*prs):
    s=open(f,encoding='utf-8').read()
    for a,b in prs:
        assert s.count(a)==1,(f,s.count(a),a[:70]); s=s.replace(a,b)
    open(f,'w',encoding='utf-8').write(s)
sub('gym/card-year/third-model/stand-in/standin_docs.py',
 ("""    out.append((S, r"WORLD-127\\*\\* — Where the manifest's rules version is neither (\\d+) nor (\\d+), ", (higher, top)))
""","""    from_six = [str(v) for v in range(int(higher), int(top) + 1)]
    out.append((S, r"WORLD-127\\*\\* — Where the manifest's rules version is none of ([\\d, and]+), if", (', '.join(from_six[:-1]) + ' and ' + top,)))
"""),
 ("(higher if n != '538' else '%s or %s' % (higher, top), '0', str(cut))","(higher if n != '538' else ', '.join(from_six[:-1]) + ' or ' + top, '0', str(cut))"),
 ("a version 6 manifest (\\w+) more, and a version 7 manifest'","a version 6 manifest (\\w+) more, a version 7 manifest'"),
 ("7 * 2 * 2 + 2 * 4 + 2 * 2, 7 * 2 * 2)","7 * 2 * 2 + 4 * 4, 7 * 2 * 2)"))
sub('docs/intent/gym/card-year/proof/proof-design.md',
 ("`hostile-payments`, `limits`, `standin`, `parts` | required | required |","`hostile-payments`, `limits`, `standin`, `parts`, `interest` | required | required |"),
 ("in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1583`).","in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1583`). A step that visits every approval and one that visits noted approvals are both required of it, an ignored TICK is not."))
