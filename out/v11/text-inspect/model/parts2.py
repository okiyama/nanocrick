from story import *
A = '1 Jan'
base = [(A, 'purchase 0 of 100,000 in parts, part 0 of 60,000'), ('1 Jan 13:00', 'part 1 of purchase 0, 40,000, the last'), (A, 'purchase 1 of 50,000')]
c = [('5 Jan', 'claim 0: purchase 0 part 0, 100,000, not as agreed, posted 1 Jan, statement 0'), ('8 Jan', 'verdict 0: denied 100,000'),
     ('9 Jan', 'claim 1: purchase 0 part 1, 40,000, not as agreed, posted 1 Jan, statement 0')]
show(run(7300, 32, base + c), 'part 0 claimed above its amount and denied, then part 1: S0 is 150,000, posted 100,000 on the approval')
m = run(7300, 24, base + c); b = Book(m, 0); print('   asked of S0 in full', b.B(0, 1), 'minimum', b.Q(0, 1), 'held', [b.held(d, 0) for d in b.ds])
print()
# well formed: reclaim while open statement; D0 counts, D1 counts
c = [('5 Jan', 'claim 0: purchase 0 part 0, 60,000, not as agreed, posted 1 Jan, statement 0'), ('8 Jan', 'verdict 0: denied 60,000'), ('9 Jan', 'claim 1: purchase 0 part 0, 60,000, unauthorized, posted 1 Jan, statement 0'), ('12 Jan','verdict 1: denied 60,000')]
m = run(7300, 24, base + c); b = Book(m, 0); print('   asked of S0 in full', b.B(0, 1), 'held', [b.held(d, 0) for d in b.ds])
