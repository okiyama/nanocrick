# names.py <leg log>: {(target, test): outcome} from "Running" lines and test lines
import re,sys
def read(p):
    out={}; t='?'
    for l in open(p,errors='replace'):
        m=re.match(r'\s+Running (\S+|unittests \S+) \((.*?)\)',l) or re.match(r'\s+(Doc-tests) (\S+)',l)
        if m:
            pk='oracle' if 'oracle' in m[2] else 'card'
            t=pk+' '+m[1]; continue
        m=re.match(r'test (.*?)( - should panic)? \.\.\. (.*)',l)
        if m: k=(t,m[1]); n=m[3]; pend=k; out[k]=n.strip() if n.strip() in('ok','FAILED') or n.startswith('ignored') else 'pending'; continue
        m=re.match(r'(ok|FAILED)$',l)
        if m and out.get(pend)=='pending': out[pend]=m[1]
    # interleaved output: a FAILED list wins
    return out
if __name__=='__main__':
    a,b=read(sys.argv[1]),read(sys.argv[2])
    from collections import Counter
    c=lambda d:Counter('ignored' if v.startswith('ign') else v for v in d.values())
    print('base',c(a)); print('head',c(b))
    print('green at the base and not green now:'); [print('  ',k,b.get(k,'MISSING')) for k,v in sorted(a.items()) if v=='ok' and b.get(k)!='ok']
    print('red at the base:',sum(v=='FAILED' for v in a.values()),'now green:',sum(v=='FAILED' and b.get(k)=='ok' for k,v in a.items()))
    print('red at the head:'); [print('  ',k,'(base: %s)'%a.get(k,'new')) for k,v in sorted(b.items()) if v not in('ok',) and not v.startswith('ign')]
    print('new names',len(set(b)-set(a)),'gone',sorted(set(a)-set(b)))
