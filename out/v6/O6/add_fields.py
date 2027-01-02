#!/usr/bin/env python3
"""add_fields.py ORACLE_DIR : gives every literal of the oracle's `Params` in its own tests the four
stand-in fields, as 0 (not read at R <= 5). A literal with `..` is left as it is. Run once."""
import re, sys, pathlib
root = pathlib.Path(sys.argv[1])
total = 0
for path in sorted(list(root.glob('src/**/*.rs')) + list(root.glob('tests/**/*.rs'))):
    text = path.read_text()
    out, pos, n = [], 0, 0
    for m in re.finditer(r'\bParams \{', text):
        before = text[:m.start()].rstrip()
        if before.endswith('->') or before.endswith('struct') or before.endswith('impl') or before.endswith('for'):
            continue
        depth, i = 1, m.end()
        while depth:
            depth += {'{': 1, '}': -1}.get(text[i], 0); i += 1
        body = text[m.end():i - 1]
        if re.search(r'^\s*\.\.', body, re.M) or 'hold_days' not in body:
            if 'hold_days' not in body and not re.search(r'\.\.', body): sys.exit(f'{path}: what is {body!r}?')
            continue
        line_start = text.rfind('\n', 0, i - 1) + 1
        indent = re.match(r'\s*', text[line_start:i - 1])[0] + '    '
        assert text[line_start:i - 1].strip() == '', (path, text[line_start:i])
        add = ''.join(f'{indent}{f}: 0,\n' for f in ('standin_timer_ms', 'standin_max_amount', 'standin_day_sum', 'standin_day_count'))
        out.append(text[pos:line_start] + add); pos = line_start; n += 1
    if n:
        path.write_text(''.join(out) + text[pos:]); total += n; print(n, path)
print(total, 'literals')
