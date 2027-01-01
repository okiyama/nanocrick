from shrink import *
# shrink the ticks of a seed too: drop a TICK or a record while the run stays wrong
s=int(sys.argv[1]); money=sys.argv[2]=='money'
par,recs=jp.drawn(s,15,0)
going=True
while going:
    going=False
    for i in range(len(recs)-1,-1,-1):
        if i<len(recs) and judge(par,recs[:i]+recs[i+1:],money): recs=recs[:i]+recs[i+1:]; going=True
for x in recs:
    d=(int.from_bytes(x[8:16],'little')-ns('1 Jan 00:00'))/DAY+1
    print('  %.2f'%d,'TICK' if x[22]==0xFC else (x[20],int.from_bytes(x[16:20],'little'),int.from_bytes(x[24:32],'little'),x[64:80].hex()))
b=judge(par,recs,money); print('wrong at',(b[0]-ns('1 Jan 00:00'))/DAY+1,b[1:])
