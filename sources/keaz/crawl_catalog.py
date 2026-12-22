#!/usr/bin/env python3
"""Выгрузка карточек товаров КЭАЗ (keaz.ru) по sitemap.

Вход:  sitemap_0.xml / sitemap_1.xml (скачаны из https://keaz.ru/sitemap/N.xml.gz)
Выход (в KEAZ_WORK, по умолчанию /home/user/sources/keaz): catalog_all.jsonl — одна строка на товар:
       {id, url, name, article, category, specs: [[k, v], ...], desc}
Сырые HTML не сохраняются. Запуск возобновляем: уже выгруженные id пропускаются.
"""
import concurrent.futures as cf
import html
import json
import os
import re
import sys
import threading
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get('KEAZ_WORK', '/home/user/sources/keaz')
RAW = os.path.join(WORK, 'raw')
OUT = os.path.join(WORK, 'catalog_all.jsonl')
ERR = os.path.join(WORK, 'catalog_errors.txt')
WORKERS = int(os.environ.get('KEAZ_WORKERS', '4'))
UA = 'Mozilla/5.0 (compatible; configurator-catalog-sync/1.0)'


def clean(x):
    x = re.sub(r'<div class="tooltip.*?</p></div></div></div>', '', x, flags=re.S)
    x = re.sub(r'<[^>]+>', ' ', x)
    return re.sub(r'\s+', ' ', html.unescape(x)).strip()


def parse(s):
    m = re.search(r'<h1 class="product-card-information__product-name">(.*?)</h1>', s, re.S)
    name = clean(m.group(1)) if m else None
    art = re.search(r'product-card-information__article-text[^>]*>(.*?)</', s, re.S)
    article = clean(art.group(1)) if art else None
    specs = []
    for m in re.finditer(
            r'<div class="characteristic-with-dashed__name">(.*?)</div>\s*'
            r'<div class="characteristic-with-dashed__dashed"></div>\s*'
            r'<div class="characteristic-with-dashed__value">(.*?)</div>', s, re.S):
        k = clean(m.group(1)).rstrip(':').strip()
        v = clean(m.group(2))
        if k and v and k not in [a for a, _ in specs]:
            specs.append([k, v])
    crumbs = re.findall(r'common-breadcrumbs__item"><a href="[^"]*">(.*?)</a>', s, re.S)
    category = ' / '.join(clean(c) for c in crumbs[1:]) if crumbs else ''
    d = re.search(r'<p class="product-card-additionally__text">(.*?)</p>', s, re.S)
    desc = clean(d.group(1))[:300] if d else ''
    return dict(name=name, article=article, category=category, specs=specs, desc=desc)


def fetch(pid):
    url = f'https://keaz.ru/catalog/product/{pid}'
    last = None
    for attempt in range(4):
        try:
            req = urllib.request.Request(url, headers={'User-Agent': UA})
            with urllib.request.urlopen(req, timeout=60) as r:
                if r.status != 200:
                    raise RuntimeError(f'HTTP {r.status}')
                return r.read().decode('utf-8', 'replace')
        except Exception as e:  # сетевой сбой: повтор с паузой
            last = e
            time.sleep(3 * (attempt + 1))
    raise last


def main():
    ids = []
    for f in ('sitemap_0.xml', 'sitemap_1.xml'):
        for u in re.findall(r'<loc>(https://keaz\.ru/catalog/product/\d+)</loc>',
                            open(os.path.join(RAW, f), encoding='utf-8').read()):
            ids.append(u.rsplit('/', 1)[1])
    ids = sorted(set(ids), key=int)
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['id'])
            except Exception:
                pass
    todo = [i for i in ids if i not in done]
    print(f'всего {len(ids)}, уже есть {len(done)}, осталось {len(todo)}', flush=True)
    lock = threading.Lock()
    n = 0
    with open(OUT, 'a', encoding='utf-8') as out, open(ERR, 'a', encoding='utf-8') as err:
        def work(pid):
            s = fetch(pid)
            rec = dict(id=pid, url=f'https://keaz.ru/catalog/product/{pid}', **parse(s))
            return rec
        with cf.ThreadPoolExecutor(WORKERS) as ex:
            futs = {ex.submit(work, pid): pid for pid in todo}
            for fu in cf.as_completed(futs):
                pid = futs[fu]
                try:
                    rec = fu.result()
                    with lock:
                        out.write(json.dumps(rec, ensure_ascii=False) + '\n')
                        out.flush()
                except Exception as e:
                    with lock:
                        err.write(f'{pid}\t{e}\n')
                        err.flush()
                with lock:
                    n += 1
                    if n % 500 == 0:
                        print(f'готово {n}/{len(todo)}', flush=True)
    print('готово', flush=True)


if __name__ == '__main__':
    sys.exit(main())
