import sys, re; sys.dont_write_bytecode = True
ROOT = '/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.N1A5/auth'; sys.path.insert(0, ROOT + '/gym/card-year/third-model/credit-balance')
import credit_check as check, credit_examples as ex, credit_prose as cp
P = [('CB22', '30,000, reason 2', '30,000, reason 3'), ('CB22', '9 Jan 10:20', '9 Jan 10:40'), ('CB22', '9 Jan 10:20', '10 Jan 10:20'), ('CB22', 'is refused for that mark', 'is accepted for that mark'),
     ('CB40', '60,000 for slot 9', '60,000 for no purchase'), ('CB40', 'No minimum is asked for', 'A minimum is asked for'), ('CB23', '9 Jan 00:00 and goes on from it', '8 Jan 00:00 and goes on from it'), ('CB23', '| dropped |', '| approved, emitted |'), ('CB40', '25 Jan 10:20', '24 Jan 11:20')]
for name, a, b in P:
    s = next(s for s in ex.sections() if s.startswith(name + ':')); assert a in s, (name, a)
    t = s.replace(a, b, 1); hit = []
    try:
        if ex.example(t, check.new_a)[1]: hit.append('examples')
    except Exception as e: hit.append(type(e).__name__)
    if cp.loose('## ' + t) or cp.equations(t): hit.append('prose')
    print(hit or 'NOT NOTICED', '|', name, '|', a, '->', b, flush=True)
