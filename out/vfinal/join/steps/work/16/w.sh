S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/line16/gym/card-year/third-model/joined; O=$S/reports/16-docs
python3 -B -c "
import joined_check as c, joined_examples as ex
for model,make in c.MODELS.items():
  for R in (14,15,16,17,20):
    m=(lambda par,model=model: c.FREE[model](**par)) if R>=15 else make
    g=ex.play('approval-kinds-examples.md', lambda par: m({**par,'R':R if par['R']==13 else par['R']})); print(model,R,len(g),[x[0] for x in g if x[2]])
" > $O/kinds-later.txt 2>&1
nice -n 15 python3 joined_vectors.py write > $O/vec-write.txt 2>&1; echo "write exit $?" >> $O/vec-write.txt
nice -n 15 python3 joined_vectors.py against HEAD > $O/vec-against.txt 2>&1; echo "against exit $?" >> $O/vec-against.txt
