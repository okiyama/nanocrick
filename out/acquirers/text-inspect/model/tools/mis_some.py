import sys,os; sys.dont_write_bytecode=True; os.chdir(sys.argv[1]); sys.path.insert(0,sys.argv[1])
import acquirers_check, acquirers_judge as J
k=('vanishes without','bank is read as one byte','kept in one byte','read as two bytes','up to what its purchase','only while the account','behind the number','answered as any other','leaves its number free')
J.W[:]=[w for w in J.W if any(x in w[0] for x in k)]; print(len(J.W),len(k)); J.misreadings(40,int(sys.argv[2]),2)
