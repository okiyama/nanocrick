"""Second look, blocking 1: every number of three digits or more in the sentences of the examples, and in the sentences of the design, the decision and the leaves that name an example, raised by one, one at a time: does rate_prose.py notice?  raise.py DIR"""
import sys, re; sys.path.insert(0, sys.argv[1])
import rate_prose as rp, rate_examples as ex
up = lambda s, m: s[:m.start()] + f'{rp.num(m[0]) + 1:,}' + s[m.end():]
n = 0; miss = []; skipped = []
for sec in ex.sections():
    name = sec.split(':')[0]; pos = 0
    for line in sec.split('\n')[1:]:
        if line.startswith(('|', 'Run:', 'After the TICK at', '```')) or not line: continue
        for m in re.finditer(rp.NUM, line):
            if rp.num(m[0]) < 100 or 2027 <= rp.num(m[0]) <= 2029: continue
            new = sec.replace(line, up(line, m), 1)
            if '\nRun: ' not in sec: skipped.append((name, line[max(0, m.start() - 40):m.end() + 20])); continue
            n += 1
            if not rp.loose(new) and len(rp.equations(new)) == len(rp.equations(sec)): miss.append((name, line[max(0, m.start() - 50):m.end() + 25]))
print('sentences of examples: raised', n, 'not noticed', len(miss)); [print('  ', x) for x in miss]
print('in examples without a stream (T30 to T34), not looked at:', len(skipped)); [print('  ', x) for x in skipped]
for k, t in (('design', rp.DESIGN), ('decision', rp.DECISION), ('proof', rp.PROOF19), ('world', rp.WORLD17), ('engine', rp.ENGINE13)):
    base = len(rp.borrowed(t)[0]); n = 0; miss = []
    for line in t.split('\n'):
        if not re.search(r'(?<![\w-])T[1-9]\d*(?!\d)', line) or line.startswith('```'): continue
        for m in re.finditer(rp.NUM, line):
            if rp.num(m[0]) < 100 or re.search(r'[\w-]$|1026\.$', line[:m.start()][-5:]) and not line[m.start() - 1] in ' (`~−': continue
            n += 1
            if len(rp.borrowed(up(line, m))[0]) == len(rp.borrowed(line)[0]) and len(rp.equations(up(line, m))) == len(rp.equations(line)): miss.append(line[max(0, m.start() - 60):m.end() + 40])
    print(k, 'raised', n, 'not noticed', len(miss)); [print('  ', x) for x in miss]
