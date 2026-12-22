import re, json
HOMO=str.maketrans({'A':'А','B':'В','C':'С','E':'Е','H':'Н','K':'К','M':'М','O':'О','P':'Р','T':'Т','X':'Х','З':'3'})
def norm(n):
    s=n.upper().replace(' ','').translate(HOMO).replace('–','-')
    if s.startswith('А55'): s='В'+s
    return s
NAME=re.compile(r'^ВА55(?:-(\d\d)(?:\(690В\))?)?-?(\(690В\))?-?(1?[26]?0?[0-9]{2,3}?)?')
def decomp(n):
    s=norm(n)
    m=re.match(r'^ВА55(?:-?(\d\d))?(\(690В\))?-?(203|204|603|604|1603|1604)([А-ЯA-Z0-9]*?[А-Я])(\d+(?:Е)?\d*?)(/МАК)?-(СЗ|С3|С|В)?-?РRО',s)
    if not m: return None
    return dict(icu=m.group(1), v690=bool(m.group(2)), code=m.group(3), trip=m.group(4), cur=m.group(5), mak=bool(m.group(6)), mount=m.group(7))
