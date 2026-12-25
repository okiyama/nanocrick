s=open('model4.py').read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(a,s.count(a)); s=s.replace(a,b)
r('within("R", rules_version, 1, 3)','within("R", rules_version, 1, 4)')
r('(24, 4, "credit_limit"), (28, 4, "holds_window")]','(24, 4, "credit_limit"), (28, 4, "holds_window"),\n              (40, 2, "request_limit"), (42, 2, "cycle_requests"), (44, 2, "limit_next")]')
r('LAYOUT = struct.Struct("<BBHH2xqQII32x")','LAYOUT = struct.Struct("<BBHH2xqQII8xHHH18x")')
r('self.open_to_buy = self.decision_log = self.credit_limit = self.holds_window = 0','self.open_to_buy = self.decision_log = self.credit_limit = self.holds_window = 0\n        self.request_limit = self.cycle_requests = self.limit_next = 0')
r('self.decision_log, self.credit_limit, self.holds_window)','self.decision_log, self.credit_limit, self.holds_window, self.request_limit, self.cycle_requests, self.limit_next)')
r('         s.holds_window) = cls.LAYOUT.unpack(raw)','         s.holds_window, s.request_limit, s.cycle_requests, s.limit_next) = cls.LAYOUT.unpack(raw)')
r('        if category == PAYMENT and p.R >= 2:\n            account','        if category == 6 and p.R >= 4:\n            return p.is_auth(domain) and primary <= 65535 and not any(rec[64:128])\n        if category == PAYMENT and p.R >= 2:\n            account')
r('        if category == PAYMENT:                                                 # 5.6','''        if category == 6:
            a = domain - 1
            u = self.auths[a]
            self.window.setdefault(a, set())
            if u.request_limit == 0:
                u.request_limit = x
                self.dirty[domain] = u
            return False

        if category == PAYMENT:                                                 # 5.6''')
r('            u = self.auths[a]\n            i = n - u.window_base\n','''            u = self.auths[a]
            refused = False
            if p.R >= 4 and u.request_limit:
                self.dirty[domain] = u
                if n < u.limit_next:
                    refused = True
                else:
                    u.limit_next = n + 1
                    if u.cycle_requests < u.request_limit:
                        u.cycle_requests += 1
                    else:
                        refused = True
            i = n - u.window_base
''')
r('                code = DECLINED_NOT_OPEN\n','                code = DECLINED_NOT_OPEN\n            elif refused:\n                code = 5\n')
r('            l.cycles_closed = c + 1\n','            l.cycles_closed = c + 1\n            if p.R >= 4:\n                u.cycle_requests = 0\n                self.dirty[p.auth(a)] = u\n')
open('model4.py','w').write(s)
