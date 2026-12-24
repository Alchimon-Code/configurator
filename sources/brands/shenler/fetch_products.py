"""Выгрузка карточек Shenler (shenler.pro/product/<slug>/) из каталога реле shenler.pro/catalog/.
Из HTML: JSON-LD Product (name, description, image, price), блок «Артикул:» и пары «параметр: значение»
(Серия, Количество контактов, Ток контактов, Напряжение контактов, Код катушки, Назначение, Вид монтажа,
Напряжение катушки, Дополнительно, Тип используемой розетки, Вес и т.д.).
Пишет products.jsonl; повторный запуск пропускает уже сохранённые адреса."""
import html as H_
import json
import os
import re
import ssl
import sys
import threading
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'products.jsonl')
ERR = os.path.join(HERE, 'errors.txt')
URLS = os.path.join(HERE, 'product_urls.txt')
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0'}
lock = threading.Lock()
KEYS = ['Серия', 'Количество контактов', 'Ток контактов', 'Напряжение контактов', 'Код катушки', 'Назначение',
        'Вид монтажа', 'Напряжение катушки', 'Дополнительно', 'Тип используемой розетки', 'Вес', 'Способ монтажа',
        'Виброустойчивость', 'Тип контактов', 'Количество']


def text_of(page):
    t = re.sub(r'<script.*?</script>|<style.*?</style>', ' ', page, flags=re.S)
    t = re.sub(r'<br\s*/?>|</p>|</li>|</tr>|</div>', ' | ', t)
    t = re.sub(r'<[^>]+>', ' ', t)
    t = H_.unescape(t)
    t = re.sub(r'[ \t\r\n\xa0]+', ' ', t)
    return re.sub(r'(\s*\|\s*)+', ' | ', t)


def parse(page):
    prod = None
    for m in re.finditer(r'<script[^>]*ld\+json[^>]*>(.*?)</script>', page, re.S):
        try:
            d = json.loads(m.group(1))
        except Exception:
            continue
        if isinstance(d, dict) and d.get('@type') == 'Product' and 'Shenler' in (d.get('name') or ''):
            prod = d
            break
    if prod is None:
        return None
    t = text_of(page)
    rec = {'name': H_.unescape(prod.get('name', '')), 'description': H_.unescape(prod.get('description', '')),
           'price': (prod.get('offers') or {}).get('price'), 'image': prod.get('image'), 'specs': {}}
    m = re.search(r'Артикул:\s*\|?\s*([A-Za-z0-9\-]+)', t)
    rec['sku'] = m.group(1) if m else None
    seg = t[t.find('Артикул:'):][:1500] if 'Артикул:' in t else ''
    for k in KEYS:
        mm = re.search(re.escape(k) + r':\s*\|?\s*([^|]+?)\s*(?=\||$)', seg)
        if mm:
            rec['specs'][k] = mm.group(1).strip()
    return rec


def work(url, done):
    if url in done:
        return
    for attempt in range(3):
        try:
            time.sleep(0.5)
            page = urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=90, context=CTX).read().decode('utf-8', 'ignore')
            rec = parse(page)
            if rec is None or not rec.get('sku'):
                raise ValueError('no product data')
            rec['src'] = url
            with lock:
                with open(OUT, 'a', encoding='utf-8') as f:
                    f.write(json.dumps(rec, ensure_ascii=False) + '\n')
            return
        except Exception as e:
            if attempt == 2:
                with lock:
                    with open(ERR, 'a', encoding='utf-8') as f:
                        f.write(f'{url}\t{str(e)[:120]}\n')
            time.sleep(5 + attempt * 10)


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == 'test':
        for u in sys.argv[2:]:
            r = parse(urllib.request.urlopen(urllib.request.Request(u, headers=H), timeout=90, context=CTX).read().decode('utf-8', 'ignore'))
            print(json.dumps(r, ensure_ascii=False)[:900])
            print()
        sys.exit(0)
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['src'])
            except Exception:
                pass
    urls = [l.strip() for l in open(URLS, encoding='utf-8') if l.strip()]
    print('todo', len([u for u in urls if u not in done]), flush=True)
    with ThreadPoolExecutor(max_workers=2) as ex:
        for n, _ in enumerate(ex.map(lambda u: work(u, done), urls), 1):
            if n % 50 == 0:
                print('progress', n, flush=True)
    print('DONE', flush=True)
