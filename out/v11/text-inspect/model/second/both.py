"""Two claims for two errors of one part open at the same time, both ended without a credit; then the whole part claimed again and upheld."""
from story import *
rows = [('1 Jan', 'purchase 0 of 160,000'), ('1 Jan', 'purchase 1 of 50,000'), ('5 Jan', 'claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0'), ('5 Jan', 'claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0'),
        ('5 Feb', 'verdict 0: withdrawn 60,000'), ('5 Feb', 'verdict 1: denied 60,000'), ('10 Feb', 'claim 2: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0'), ('19 Feb', 'verdict 2: upheld 160,000')]
if __name__ == '__main__':
    show(run(7300, 50, rows), 'text'); show(run(7300, 50, [rows[1]], R=8), 'without purchase 0')
