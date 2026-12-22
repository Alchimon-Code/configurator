import json,re
from collections import defaultdict
P=json.load(open('new_pairs.json'))
NOISE=re.compile(r'Наи?менование|Наиненование|Количество|Расцепитель\s+Наименование|Электрическая схема|Под заказ|Артикул|Коды заказа|полюс',re.I)
FAM=re.compile(r'^(ВА57|BA57|ВА55|BA55|ВА47|BA47|HBSOL|ВН|КАС|КСС|КСУ|МП[23З]|НР|ДК|AX|AL|AXL|ЭМ|РМП|ВА)',re.I)
def clean(n):
    n=NOISE.split(n)[0].strip()
    n=re.sub(r'\s+',' ',n)
    return n
by=defaultdict(list)
for p in P:
    n=clean(p['name'])
    if FAM.match(n) and 12<=len(n)<=160:
        by[p['sku']].append(dict(p,name=n))
hi=[];mid=[]
for s,v in by.items():
    names=set(x['name'] for x in v)
    if len(names)==1: hi.append(v[0])
    else: mid.append(v)
print('clean skus',len(by),'single-name',len(hi),'conflict',len(mid))
json.dump({'hi':hi,'conflict':mid},open('clean_pairs.json','w',encoding='utf-8'),ensure_ascii=False,indent=0)
from collections import Counter
print(Counter(x['src'][:14] for x in hi).most_common())
