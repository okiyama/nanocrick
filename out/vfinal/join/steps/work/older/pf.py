import sys; sys.path.insert(0,'.')
import joined_a,joined_b,joined_examples as X
for M in joined_a.Model,joined_b.Model:
    for x in X.play('stand-in-complete-examples.md',lambda p:M(**p)):
        for e in x[2]: print(x[0],str(e)[:200])
