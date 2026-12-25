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
}
for name, (old, new) in M.items():
    assert src.count(old) == 1, name
    code = ("import sys,types; m=types.ModuleType('model'); exec(compile(%r,'model','exec'),m.__dict__); "
            "sys.modules['model']=m; exec(open('examples.py').read())") % src.replace(old, new)
    out = subprocess.run([sys.executable, '-B', '-c', code], capture_output=True, text=True, timeout=500).stdout
    ids = sorted({l.split()[1] for l in out.splitlines() if l.startswith('DIFF')})
    print(name, '->', ', '.join(ids) or 'NOT NOTICED', flush=True)
