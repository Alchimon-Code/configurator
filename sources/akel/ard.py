import pymupdf,re,json,collections
d=pymupdf.open('nhl_12.2026.pdf')
In=[1,2,3,4,6,10,16,20,25,32,40,50,63]; leak=[30,100,300]
rows=[(i,l) for i in In for l in leak]
def column(n,x):
    ws=[w for w in d[n-1].get_text('words') if re.fullmatch(r'\d{6,7}|-',w[4]) and abs(w[0]-x)<12]
    return [w[4] for w in sorted(ws,key=lambda w:w[1])]
spec={27:('AC',[(142,'1P+N','B',407001),(221,'1P+N','C',407040),(303,'1P+N','D',407079),(750,'3P+N','B',407118),(829,'3P+N','C',407157),(913,'3P+N','D',407196)]),
      28:('A',[(277,'1P+N','B',407235),(356,'1P+N','C',407274),(438,'1P+N','D',407313),(952,'3P+N','B',407352),(1034,'3P+N','C',407391),(1114,'3P+N','D',None)])}
out=[]; 
for n,(typ,cs) in spec.items():
    for x,p,curve,start in cs:
        col=column(n,x)
        print(n,typ,p,curve,len(col),col[0],col[-1])
        if len(col)!=39:
            print('  len!=39',col); continue
        for k,(code,(i,l)) in enumerate(zip(col,rows)):
            exp=str(start+k) if start else None
            out.append(dict(page=n,type=typ,poles=p,curve=curve,In=i,leak=l,printed=code,expected=exp))
json.dump(out,open('ard_tables.json','w'),ensure_ascii=False)
bad=[o for o in out if o['expected'] and o['printed']!=o['expected']]
print(len(out),len(bad))
for o in bad: print(o['page'],o['type'],o['poles'],o['curve'],o['In'],o['leak'],'printed',o['printed'],'expected',o['expected'])
