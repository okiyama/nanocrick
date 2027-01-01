import re
def w13(t):
    t=re.sub(r'\bto 12, 17\b','to 13, 17',t)
    t=re.sub(r'(?<!to )\b12, 17\b','12, 13, 17',t)
    return t.replace('12|17','12|13|17')
