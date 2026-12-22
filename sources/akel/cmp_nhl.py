import json
real=json.load(open('nhl_mcb.json'))
ser={5:'N',6:'N',8:'H',9:'H',11:'L',12:'L',19:'N-DC',21:'H-DC'}
R={}
for o in real: R[(ser[o['page']],o['poles'],o['curve'],int(o['cur']))]=o['sku']
c13=[1,2,3,4,6,10,16,20,25,32,40,50,63]
gen={}
def push(s,poles,curve,start):
    for i,c in enumerate(c13): gen[(s,poles,curve,c)]=str(start+i)
# copy of the user's pushSeq calls
for s,base in (('N',{'B':[('1P',400001),('2P',400027),('3P',400040),('3P+N',400053),('4P',400066)],'C':[('1P',400079),('2P',400105),('3P',400118),('3P+N',400131),('4P',400144)],'D':[('1P',400157),('2P',400183),('3P',400196),('3P+N',400209),('4P',400222)]}),
  ('H',{'B':[('1P',400235),('2P',400261),('3P',400274),('3P+N',400287),('4P',400300)],'C':[('1P',400313),('2P',400339),('3P',400352),('3P+N',400365),('4P',400378)],'D':[('1P',400391),('2P',400417),('3P',400430),('3P+N',400443),('4P',400456)]})):
    for cv,l in base.items():
        for p,st in l: push(s,p,cv,st)
for p,cv,st in [('1P','B',404000),('2P','B',404013),('3P','B',404026),('4P','B',404039),('1P','C',404052),('2P','C',404065),('3P','C',404078),('4P','C',404091),('1P','D',404104),('2P','D',404117),('3P','D',404130),('4P','D',404143),('1P+N','B',404156),('1P+N','C',404169),('3P+N','B',404195),('3P+N','C',404208)]: push('L',p,cv,st)
for p,cv,st in [('1P','B',401500),('1P','C',401513),('2P','B',401526),('2P','C',401539)]: push('N-DC',p,cv,st)
for p,cv,st in [('1P','B',402500),('1P','C',402513),('2P','B',402526),('2P','C',402539)]: push('H-DC',p,cv,st)
print('gen',len(gen),'real',len(R))
og=sorted(set(gen)-set(R)); orr=sorted(set(R)-set(gen))
print('in user not in catalog',len(og),og[:10])
print('in catalog not in user',len(orr),orr[:10])
mm=[(k,gen[k],R[k]) for k in gen if k in R and gen[k]!=R[k]]
print('mismatch',len(mm))
from collections import Counter
print(Counter((k[0],k[1],k[2]) for k,_,_ in mm))
for m in mm[:40]: print(m)
dup=[k for k,v in Counter(R.values()).items() if v>1]
print('catalog dups',dup)
