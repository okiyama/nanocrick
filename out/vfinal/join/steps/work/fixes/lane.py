from ed import *
P=T+'payments/'
ed(P+'pay_a.py',
("amount=(4, 4, 0), refused_count=(8, 4, 0), refused_sum","amount=(4, 4, 0), refused_count=(8, 4, 0), sum0=(12, 4, 0), sum1=(36, 4, 0), sum2=(60, 4, 0), refused_sum"),
("            more = interest(q, rate) - self.kept(a, k, 'charged')\n","            self.sum_up(a, k, q)\n            more = interest(q, rate) - self.kept(a, k, 'charged')\n"),
("    # -- the minimum payment\n","""    def sum_up(self, a, k, q):
        \"\"\"Keeps on each returned payment the cent-days of cycle k without the payments that came back.\"\"\"
        for _, y in self.places(a):
            if y.state == RETURNED and y.credited_cycle <= k < y.returned_cycle:
                setattr(y, f'sum{k - y.credited_cycle}', min(q, 2**32 - 1))

    # -- the minimum payment
"""))
ed(P+'pay_b.py',
("                due = total * rate // YEAR if began or failed else 0\n","""                due = total * rate // YEAR if began or failed else 0
                for h in self.payments(a):                  # the cent-days stay on every payment that came back after this close
                    until = self.g(h, 54, 2)
                    since = self.g(h, 50, 2)
                    if self.g(h, 48, 1) == 2 and since <= c < until:
                        self.s(h, (12, 36, 60)[c - since], 4, min(total if began or failed else 0, 2**32 - 1))
"""))
ed(P+'pay_invariants.py',
("not b[1] and not any(b[12:16]) and not any(b[36:40]) and not any(b[60:]), 'INV-013'","not b[1], 'INV-013'"),
("and not (last and any(b[4:8] + b[24:] + b[:1]))","and not (last and any(b[4:8] + b[12:16] + b[24:] + b[:1]))"),
("        need(y.state or not any(b[32:]), 'VY2', h)\n","        need(y.state or not any(b[32:]), 'VY2', h)\n        need(all(not getattr(y, f'sum{j}') or y.state == RETURNED and y.credited_cycle + j < y.returned_cycle for j in range(3)), 'VY2', h)\n"),
("or not any(b[40:48] + b[54:]) and","or not any(b[40:48] + b[54:60]) and"),
("if y.b[:4] + y.b[8:24] != x[:4] + x[8:24]:","if y.b[:4] + y.b[8:12] + y.b[16:24] != x[:4] + x[8:12] + x[16:24]:"),
("y.b[4:8] + y.b[24:36] + y.b[50:54] == x[4:8] + x[24:36] + x[50:54])\n                     and (x[48] < 2 or y.b[32:] == x[32:])","y.b[4:8] + y.b[24:36] + y.b[50:54] == x[4:8] + x[24:36] + x[50:54])\n                     and (x[48] < 2 or y.b[32:36] + y.b[40:60] == x[32:36] + x[40:60])"),
("    v, cycle = led.cycles_closed, now['cycles'][-1]\n","""    v, cycle = led.cycles_closed, now['cycles'][-1]
    for n, y in slots.items():                              # VY8: the cent-days kept of the cycles that had closed when it came back
        for j in range(3):
            c = y.credited_cycle + j
            if y.state == RETURNED and c < y.returned_cycle:
                need(getattr(y, f'sum{j}') == min(now['cycles'][c]['sum'], 2**32 - 1), 'VY8', a, n)
"""))

ed(T+'credit-balance/credit_a.py',("                   taken_back_day=(60, 4, 0), debit=(28, 4, 0))      # debit: rules version 11, 0 without disputes\n","                   taken_back_day=(60, 4, 0), debit=(28, 4, 0), raised=(32, 4, 0), stays=(36, 4, 0))                         # debit, raised, stays: 0 without disputes\n"))
