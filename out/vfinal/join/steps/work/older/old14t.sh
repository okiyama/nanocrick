timeout 110 nice -n 15 python3 - <<X 2>&1 | tail -40 | cut -c1-330
import sys,re; sys.argv=['x','/tmp/claude-1000/s/932045526554/scratchpad/join/line14']; sys.path.insert(0,'/home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks')
src=open('/home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks/old_lines_v14.py').read().replace("for sec in X.credit.sections():","for sec in list(X.credit.sections())[:14]:").replace("HERE, TREE = os.path.dirname(os.path.abspath(__file__))","HERE, TREE = '/home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks'")
exec(compile(src,'o','exec'),{'__name__':'__main__'})
X
