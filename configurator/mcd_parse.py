import os
import pymupdf, re, json
d = pymupdf.open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'akel', 'mcd_07.2026.pdf'))
rows = []
for n in (12, 13):
    words = d[n-1].get_text('words')
    for c in (w for w in words if re.fullmatch(r'418\d{3}', w[4])):
        cy = (c[1] + c[3]) / 2
        left = 0 if c[0] < 595 else 595
        same = sorted((w for w in words if w[0] >= left and w[2] <= c[0] + 1 and abs((w[1]+w[3])/2 - cy) < 4.2), key=lambda w: w[0])
        rows.append(dict(page=n, code=c[4], x=round(c[0]), y=round(cy), left=left, text=' '.join(w[4] for w in same)))
json.dump(rows, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'mcd_rows.json'), 'w'), ensure_ascii=False)
if __name__ == '__main__':
    for r in sorted(rows, key=lambda r: r['code']):
        print(r['code'], r['page'], r['text'])
