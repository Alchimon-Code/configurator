"""IPEX (ipex.pro): выгрузка страниц каталога -> products.jsonl (одна строка = одно исполнение).
Источник: sitemap-iblock-21.xml (266 адресов /cat/...). Цен на сайте нет (\"Скоро здесь появится прайс\")."""
import json, re, html, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor

SRC = '/home/user/repo/sources/brands/ipex/urls_all.txt'
OUT = '/home/user/repo/sources/brands/ipex/products.jsonl'
UA = {'User-Agent': 'Mozilla/5.0 (catalog-sync)'}

def get(url, tries=4):
    for i in range(tries):
        try:
            req = urllib.request.Request(url, headers=UA)
            with urllib.request.urlopen(req, timeout=40) as r:
                return r.read().decode('utf-8', 'ignore')
        except Exception as e:
            last = e
            time.sleep(3 * (i + 1))
    raise last

def clean(s):
    return re.sub(r'\s+', ' ', html.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()

def parse(url, page):
    h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    h1 = clean(h1.group(1)) if h1 else ''
    # категория: цепочка хлебных крошек
    crumbs = [clean(c) for c in re.findall(r'<a[^>]*href="/cat/[^"]*"[^>]*>(.*?)</a>', page, re.S)]
    crumbs = [c for c in crumbs if c and c not in ('Каталог',)]
    # характеристики: текст между «Характеристики» и «Условия покупки»
    txt = clean(page)
    spec = ''
    m = re.search(r'Характеристики (.*?) Условия покупки', txt)
    if m:
        spec = m.group(1)[:1500]
    desc = ''
    m = re.search(r'Описание (.*?) Характеристики', txt)
    if m:
        desc = m.group(1)[:1500]
    rows = []
    tb = re.search(r'<table id="dataTable".*?</table>', page, re.S)
    if tb:
        t = tb.group(0)
        heads = [clean(h) for h in re.findall(r'<th[^>]*>(.*?)</th>', t, re.S)]
        body = t.split('<tbody', 1)[-1]
        for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', body, re.S):
            cells = re.findall(r'<td[^>]*>(.*?)</td>', tr, re.S)
            if len(cells) < 2:
                continue
            link = re.search(r'offer=(\d+)', tr)
            vals = [clean(c) for c in cells]
            rec = {'offer': link.group(1) if link else '', 'heads': heads, 'vals': vals}
            # стандартные поля по заголовкам
            for h, v in zip(heads, vals):
                hl = h.lower()
                if hl == 'название': rec['name'] = v
                elif hl == 'артикул': rec['sku'] = v
                elif hl.startswith('ширина'): rec['w'] = v
                elif hl.startswith('высота'): rec['h'] = v
                elif hl.startswith('глубина'): rec['d'] = v
            rec.setdefault('name', vals[0] if vals else '')
            rec.setdefault('sku', vals[1] if len(vals) > 1 else '')
            for k in ('w', 'h', 'd'):
                rec.setdefault(k, '')
            rows.append(rec)
    return {'url': url, 'h1': h1, 'crumbs': crumbs, 'desc': desc, 'spec': spec, 'rows': rows}

def job(url):
    try:
        return parse(url, get(url)), None
    except Exception as e:
        return None, f'{url} {e}'

def main():
    urls = [u.strip() for u in open(SRC, encoding='utf-8') if u.strip()]
    ok = err = n = 0
    with open(OUT, 'w', encoding='utf-8') as f, open(OUT + '.err', 'w', encoding='utf-8') as ef, \
         ThreadPoolExecutor(max_workers=4) as ex:
        for res, e in ex.map(job, urls):
            if e:
                err += 1; ef.write(e + '\n'); continue
            ok += 1
            for r in res['rows'] or []:
                f.write(json.dumps({'page': res['url'], 'h1': res['h1'], 'crumbs': res['crumbs'],
                                    'desc': res['desc'], 'spec': res['spec'], **r}, ensure_ascii=False) + '\n')
                n += 1
            if not res['rows']:
                pass  # страница без таблицы (раздел-список)
            time.sleep(0.2)
    print('CRAWLDONE pages', ok, 'errors', err, 'rows', n, flush=True)

if __name__ == '__main__':
    main()
