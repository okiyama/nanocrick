"""Which plausible departures from the text do the worked examples notice?"""
import contextlib, io, re, subprocess, sys
src = open('model.py').read()
M = {
 'below-window request not tested': ("within = self.limit_test(s, n) if self.R >= 4 else True", "within = self.limit_test(s, n) if self.R >= 4 and n >= self.g(s, 2, 2) else True"),
 'taken entry not tested': ("within = self.limit_test(s, n) if self.R >= 4 else True", "within = self.limit_test(s, n) if self.R >= 4 and not (0 <= n - self.g(s, 2, 2) < 16 and (self.g(s, 16, 8) >> 4 * (n - self.g(s, 2, 2))) & 15) else True"),
 'closed account not counted': ("within = self.limit_test(s, n) if self.R >= 4 else True", "within = self.limit_test(s, n) if self.R >= 4 and self.g(s, 0, 1) else True"),
 'no-route request not counted': ("within = self.limit_test(s, n) if self.R >= 4 else True", "within = self.limit_test(s, n) if self.R >= 4 and u(r, 78, 2) == 1 + a % self.I else True"),
 'limit_next not advanced on refusal': ("        self.p(s, 44, 2, n + 1)\n        if count < limit:\n", "        if count < limit:\n            self.p(s, 44, 2, n + 1)\n"),
 'reset only with a limit': ("        if self.R >= 4:\n            self.p(s, 42, 2, 0)", "        if self.R >= 4 and self.g(s, 40, 2):\n            self.p(s, 42, 2, 0)"),
 'reset also clears limit_next': ("            self.p(s, 42, 2, 0)", "            self.p(s, 42, 2, 0)\n            self.p(s, 44, 2, 0)"),
 'later LIMIT_SET replaces': ("if self.g(s, 40, 2) == 0:\n            self.p(s, 40", "if True:\n            self.p(s, 40"),
 'AUTH-061 ignored (limit_next not consulted)': ("        if n < self.g(s, 44, 2): return False\n", ""),
 'code 5 ranks above no-route and not-open': ("        if u(r, 78, 2) != 1 + a % self.I:\n            code = 4", "        if not within:\n            code = 5\n        elif u(r, 78, 2) != 1 + a % self.I:\n            code = 4"),
 'funds test ranks above limit': ("        elif not within:\n            code = 5\n        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):\n            code = 2", "        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):\n            code = 2\n        elif not within:\n            code = 5"),
 'declined-for-other-reason not counted (given back)': ("        self.p(s, 16, 8, log | code << 4 * i)\n", "        self.p(s, 16, 8, log | code << 4 * i)\n        if self.R >= 4 and code in (2, 3, 4) and within and self.g(s, 40, 2): self.p(s, 42, 2, self.g(s, 42, 2) - 1)\n"),
 'count may pass the limit': ("        if count < limit:\n            self.p(s, 42, 2, count + 1)\n            return True\n        return False", "        self.p(s, 42, 2, count + 1)\n        return count < limit"),
 'limit_next is max only on count': ("        self.p(s, 44, 2, n + 1)\n        if count < limit:", "        if count >= limit: return False\n        self.p(s, 44, 2, n + 1)\n        if count < limit:"),
 'closed cycle reset also when C statements full': ("        c = self.g(L, 24, 2)\n        if not (", "        c = self.g(L, 24, 2)\n        if self.R >= 4 and c >= self.C and self.g(s, 1, 1) == dom(d): self.p(s, 42, 2, 0)\n        if not ("),
 'LIMIT_SET at version 3 applied silently': ("}[self.R]\n", "}[self.R] + ((6,) if self.R == 3 else ())\n"),
 'LIMIT_SET above 65535 upper bound off by one': ("1 <= pv <= 65535 and", "1 <= pv <= 65536 and"),
 'LIMIT_SET on closed account ignored': ("        if self.g(s, 40, 2) == 0:\n            self.p(s, 40", "        if self.g(s, 40, 2) == 0 and self.g(s, 0, 1):\n            self.p(s, 40"),
}
for name, (old, new) in M.items():
    if sys.argv[1:] and name not in sys.argv[1:]: continue
    assert src.count(old) == 1, name
    code = ("import sys,types; m=types.ModuleType('model'); exec(compile(%r,'model','exec'),m.__dict__); "
            "sys.modules['model']=m; exec(open('examples.py').read())") % src.replace(old, new)
    out = subprocess.run([sys.executable, '-B', '-c', code], capture_output=True, text=True, timeout=500)
    done = '\nequal ' in '\n' + out.stdout
    out = out.stdout
    ids = sorted({l.split()[1] for l in out.splitlines() if l.startswith('DIFF')})
    print(name, '->', (', '.join(ids) or 'NOT NOTICED') + ('' if done else ' (scorer crashed)'), flush=True)
