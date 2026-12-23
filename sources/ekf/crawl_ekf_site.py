#!/usr/bin/env python3
"""Выгрузка карточек товаров EKF (ekfgroup.com/ru) по sitemap-gen.xml.

Вход:  sitemap-gen.xml (https://ekfgroup.com/sitemap-gen.xml), адреса вида /ru/catalog/products/<slug>
Выход (в EKF_WORK, по умолчанию /home/user/sources/ekf/site):
  catalog_all.jsonl — одна строка на товар:
  {id, url, sku, name, category, desc, specs: [[характеристика, значение], ...]}
Сырые HTML не сохраняются. Запуск возобновляем: уже выгруженные адреса пропускаются.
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

WORK = os.environ.get('EKF_WORK', '/home/user/sources/ekf/site')
SITEMAP = os.path.join(WORK, 'sitemap-gen.xml')
OUT = os.path.join(WORK, 'catalog_all.jsonl')
ERR = os.path.join(WORK, 'catalog_errors.txt')
WORKERS = int(os.environ.get('EKF_WORKERS', '3'))
UA = 'Mozilla/5.0 (compatible; configurator-catalog-sync/1.0)'
PRODUCT = '/ru/catalog/products/'


def clean(x):
    x = re.sub(r'<svg.*?</svg>', ' ', x, flags=re.S)
    x = re.sub(r'<[^>]+>', ' ', x)
    return re.sub(r'\s+', ' ', html.unescape(x)).strip()


def parse(s):
    ld = []
    for m in re.finditer(r'<script[^>]*type="application/ld\+json"[^>]*>(.*?)</script>', s, re.S):
        try:
            ld.append(json.loads(m.group(1)))
        except Exception:
            pass
    product = next((x for x in ld if isinstance(x, dict) and x.get('@type') == 'Product'), {})
    crumbs = next((x for x in ld if isinstance(x, dict) and x.get('@type') == 'BreadcrumbList'), {})
    names = [i.get('name', '') for i in crumbs.get('itemListElement', [])]
    # первый элемент — «Главная», второй — «Продукция»
    category = ' / '.join(n for n in names[2:] if n)
    specs = []
    for m in re.finditer(
            r'<td[^>]*class="cell-property"[^>]*>(.*?)</td>\s*<td[^>]*class="cell-value"[^>]*>(.*?)</td>',
            s, re.S):
        k = clean(m.group(1))
        v_html = m.group(2)
        cut = v_html.find('<div class="tooltip-wrapper"')
        if cut >= 0:
            v_html = v_html[:cut]
        v = clean(v_html)
        if k and v and k not in [a for a, _ in specs]:
            specs.append([k, v])
    name = clean(product.get('name', '')) if product.get('name') else None
    if not name:
        m = re.search(r'<h1[^>]*>(.*?)</h1>', s, re.S)
        name = clean(m.group(1)) if m else ''
    return dict(sku=product.get('sku') or None, name=name, category=category,
                desc=clean(product.get('description', '')) if product.get('description') else '',
                specs=specs)


MIN_INTERVAL = float(os.environ.get('EKF_INTERVAL', '0.6'))
_gate = threading.Lock()
_next_at = [0.0]
_count429 = [0]


def _throttle():
    """Общий лимит: не чаще одного запроса в MIN_INTERVAL секунд на все потоки."""
    with _gate:
        now = time.monotonic()
        wait = _next_at[0] - now
        _next_at[0] = max(now, _next_at[0]) + MIN_INTERVAL
    if wait > 0:
        time.sleep(wait)


def fetch(url):
    last = None
    for attempt in range(6):
        _throttle()
        try:
            req = urllib.request.Request(url, headers={'User-Agent': UA})
            with urllib.request.urlopen(req, timeout=60) as r:
                if r.status != 200:
                    raise RuntimeError(f'HTTP {r.status}')
                return r.read().decode('utf-8', 'replace')
        except urllib.error.HTTPError as e:
            last = e
            if e.code == 429:
                _count429[0] += 1
                if _count429[0] % 20 == 1:
                    print(f'429 x{_count429[0]}', file=sys.stderr, flush=True)
                # сайт ограничивает частоту: пауза растёт, общий темп тоже снижается
                _next_at[0] = time.monotonic() + 30 * (attempt + 1)
                time.sleep(30 * (attempt + 1))
            else:
                time.sleep(3 * (attempt + 1))
        except Exception as e:
            last = e
            time.sleep(3 * (attempt + 1))
    raise last


def slug_id(url):
    return url.split(PRODUCT, 1)[1].strip('/')


def main():
    urls = []
    for u in re.findall(r'<loc>(.*?)</loc>', open(SITEMAP, encoding='utf-8').read()):
        if PRODUCT in u:
            urls.append(u)
    urls = sorted(set(urls))
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['id'])
            except Exception:
                pass
    todo = [u for u in urls if slug_id(u) not in done]
    print(f'всего {len(urls)}, уже есть {len(done)}, осталось {len(todo)}', flush=True)
    lock = threading.Lock()
    n = 0
    with open(OUT, 'a', encoding='utf-8') as out, open(ERR, 'a', encoding='utf-8') as err:
        def work(u):
            s = fetch(u)
            return dict(id=slug_id(u), url=u, **parse(s))
        with cf.ThreadPoolExecutor(WORKERS) as ex:
            futs = {ex.submit(work, u): u for u in todo}
            for fu in cf.as_completed(futs):
                u = futs[fu]
                try:
                    rec = fu.result()
                    with lock:
                        out.write(json.dumps(rec, ensure_ascii=False) + '\n')
                        out.flush()
                except Exception as e:
                    with lock:
                        err.write(f'{u}\t{e}\n')
                        err.flush()
                with lock:
                    n += 1
                    if n % 500 == 0:
                        print(f'готово {n}/{len(todo)}', flush=True)
    print('готово', flush=True)


if __name__ == '__main__':
    sys.exit(main())
