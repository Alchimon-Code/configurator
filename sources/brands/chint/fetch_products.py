"""Chint (ensmas.ru, CHINT Россия): карточки товаров из JSON-LD Product + additionalProperty.

Вход: product_urls.txt (из collect_urls.py). Выход: products.jsonl (одна строка на карточку с sku).
Страницы без разметки Product (разделы каталога) пропускаются. Повторный запуск продолжает с места остановки.
Потоков 3, при 429/503 — пауза и повтор (сайт отдаёт 503 при высокой нагрузке).
"""
import concurrent.futures as cf
import html as H_
import json
import os
import re
import ssl
import threading
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
URLS = os.path.join(HERE, 'product_urls.txt')
OUT = os.path.join(HERE, 'products.jsonl')
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0', 'Accept-Language': 'ru'}
LOCK = threading.Lock()


def fetch(url):
    for attempt in range(6):
        try:
            return urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=60, context=CTX).read().decode('utf-8', 'ignore')
        except urllib.error.HTTPError as e:
            if e.code in (404, 410):
                return None
            time.sleep(3 + attempt * 5)
        except Exception:
            time.sleep(3 + attempt * 5)
    return 'ERR'


def product_of(page, url):
    """Карточка из JSON-LD Product; None — если страница не карточка товара."""
    for m in re.finditer(r'<script type="application/ld\+json">(.*?)</script>', page, re.S):
        try:
            d = json.loads(m.group(1))
        except Exception:
            continue
        items = d.get('@graph', [d]) if isinstance(d, dict) else d
        for it in items:
            if isinstance(it, dict) and it.get('@type') == 'Product':
                props = {}
                for p in it.get('additionalProperty') or []:
                    if isinstance(p, dict) and p.get('name'):
                        props[p['name']] = p.get('value')
                offers = it.get('offers') or {}
                price = offers.get('price') if isinstance(offers, dict) else None
                brand = it.get('brand')
                segs = [s for s in url.split('/catalog/')[-1].split('/') if s]
                return {
                    'sku': str(it.get('sku') or it.get('mpn') or '').strip(),
                    'name': H_.unescape((it.get('name') or '').strip()),
                    'brand': brand.get('name') if isinstance(brand, dict) else brand,
                    'url': url,
                    'image': it.get('image'),
                    'props': props,
                    'price': price,
                    'path': segs[:-1],
                }
    return None


def work(url, out):
    page = fetch(url)
    if not page or page == 'ERR':
        return 'err' if page == 'ERR' else 'nf'
    rec = product_of(page, url)
    if not rec or not rec['sku']:
        return 'skip'
    with LOCK:
        out.write(json.dumps(rec, ensure_ascii=False) + '\n')
        out.flush()
    return 'ok'


if __name__ == '__main__':
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['url'])
            except Exception:
                pass
    urls = [u.strip() for u in open(URLS, encoding='utf-8') if u.strip()]
    todo = [u for u in urls if u not in done]
    print('todo', len(todo), 'done', len(done), flush=True)
    stats = {'ok': 0, 'skip': 0, 'nf': 0, 'err': 0}
    with open(OUT, 'a', encoding='utf-8') as out, cf.ThreadPoolExecutor(6) as ex:
        for i, r in enumerate(ex.map(lambda u: work(u, out), todo), 1):
            stats[r] = stats.get(r, 0) + 1
            if i % 500 == 0:
                print(i, stats, flush=True)
    print('CRAWLDONE', stats, flush=True)
