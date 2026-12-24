"""Выгрузка карточек DKC (dkc.ru/ru/catalog/<категория>/<артикул>/).
Из HTML: JSON-LD Product (sku, name, description, category, image), хлебные крошки (раздел),
характеристики «Высота, мм:», «Ширина, мм:», «Глубина, мм:», «Длина, мм:» (в мм).
Цены на карточках скрыты («Цена по запросу» / «Войти и узнать цену»), цена не сохраняется.
Пишет products.jsonl; повторный запуск пропускает уже сохранённые адреса."""
import json, os, re, ssl, sys, threading, time, urllib.request
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'products.jsonl')
ERR = os.path.join(HERE, 'errors.txt')
URLS = os.path.join(HERE, 'product_urls.txt')
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0'}
lock = threading.Lock()
DIM_RE = re.compile(r'(Высота|Ширина|Глубина|Длина), мм:</span>\s*(\d+(?:[.,]\d+)?)\s*<')


def parse(html):
    prod = None
    crumbs = []
    for m in re.finditer(r'<script[^>]*ld\+json[^>]*>(.*?)</script>', html, re.S):
        try:
            d = json.loads(m.group(1))
        except Exception:
            continue
        for node in (d.get('@graph') if isinstance(d, dict) and '@graph' in d else [d]):
            if not isinstance(node, dict):
                continue
            if node.get('@type') == 'Product':
                prod = node
            if node.get('@type') == 'BreadcrumbList':
                crumbs = [i.get('name') for i in node.get('itemListElement', []) if i.get('name')]
    if not prod:
        return None
    rec = {
        'sku': prod.get('sku'),
        'name': prod.get('name'),
        'description': prod.get('description'),
        'brand': (prod.get('brand') or {}).get('name'),
        'category': prod.get('category'),
        'crumbs': [c for c in crumbs if c not in ('Главная', 'Каталог')],
        'image': prod.get('image'),
        'url': prod.get('url'),
        'dims': {},
    }
    txt = re.sub(r'<script.*?</script>|<style.*?</style>', '', html, flags=re.S)
    for k, v in DIM_RE.findall(txt):
        rec['dims'].setdefault(k, v.replace(',', '.'))
    return rec


def work(url, done):
    if url in done:
        return
    for attempt in range(3):
        try:
            time.sleep(1.0)
            html = urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=90, context=CTX).read().decode('utf-8', 'ignore')
            rec = parse(html)
            if rec is None or not rec.get('name'):
                raise ValueError('no product json-ld')
            rec['src'] = url
            if not rec.get('sku'):
                rec['sku'] = url.rstrip('/').rsplit('/', 1)[-1].upper()
            with lock:
                with open(OUT, 'a', encoding='utf-8') as f:
                    f.write(json.dumps(rec, ensure_ascii=False) + '\n')
            return
        except Exception as e:
            if attempt == 2:
                with lock:
                    with open(ERR, 'a', encoding='utf-8') as f:
                        f.write(f'{url}\t{str(e)[:120]}\n')
            time.sleep(10 + attempt * 20)  # 503: сайт ограничивает частоту, ждём дольше


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == 'test':
        for u in sys.argv[2:]:
            print(json.dumps(parse(urllib.request.urlopen(urllib.request.Request(u, headers=H), timeout=90, context=CTX).read().decode('utf-8', 'ignore')), ensure_ascii=False)[:1200])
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
            if n % 500 == 0:
                print('progress', n, flush=True)
    print('DONE', flush=True)
