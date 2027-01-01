import sys,os,io,contextlib
sys.path.insert(0,os.environ['JOINED']); import joined_payouts as jp
for s in map(int,sys.argv[1:]):
    f=io.StringIO()
    with contextlib.redirect_stdout(f): 
        try: jp.without(1,s,15,0)
        except SystemExit: pass
    print(s,f.getvalue().strip().replace('\n',' / ')[:400])
