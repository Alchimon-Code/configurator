"""Выгрузка карточек Systeme Electric (systeme.ru/product/<sku>).
Из HTML берутся: JSON-LD (sku, name, description, price, image) и список characteristics из __NUXT__.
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
STR = r'"((?:[^"\\]|\\.)*)"'
CHAR_RE = re.compile(r'name:' + STR + r',value:' + STR)


def unesc(s):
    try:
        return json.loads('"' + s + '"')
    except Exception:
        return s


def parse(html):
    m = re.search(r'<script[^>]*application/ld\+json[^>]*>(.*?)</script>', html, re.S)
    if not m:
        return None
    ld = json.loads(m.group(1))
    off = ld.get('offers') or {}
    rec = {
        'sku': ld.get('sku'),
        'name': ld.get('name'),
        'description': ld.get('description'),
        'brand': (ld.get('brand') or {}).get('name'),
        'price': off.get('price'),
        'image': ld.get('image'),
        'url': ld.get('url'),
    }
    i = html.find('window.__NUXT__')
    if i >= 0:
        j = html.find('</script>', i)
        blob = html[i:j]
        k = blob.find('characteristics:[')
        if k >= 0:
            seg = blob[k:k + 40000]
            end = seg.find('],')
            seg = seg[:end] if end > 0 else seg
            rec['characteristics'] = [[unesc(a), unesc(b)] for a, b in CHAR_RE.findall(seg)]
        e = re.search(r'etim_class_code:"([A-Z0-9]+)"', blob)
        if e:
            rec['etim'] = e.group(1)
    return rec


def work(url, done):
    if url in done:
        return
    for attempt in range(3):
        try:
            html = urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=60, context=CTX).read().decode('utf-8', 'ignore')
            rec = parse(html)
            if rec is None:
                raise ValueError('no json-ld')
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
            time.sleep(2 + attempt * 3)


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == 'test':
        for u in ['https://systeme.ru/product/S9F32350']:
            print(json.dumps(parse(urllib.request.urlopen(urllib.request.Request(u, headers=H), timeout=60, context=CTX).read().decode('utf-8', 'ignore')), ensure_ascii=False)[:1500])
        sys.exit(0)
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['src'])
            except Exception:
                pass
    urls = [l.strip() for l in open(URLS, encoding='utf-8') if l.strip()]
    print('todo', len(urls) - len(done & set(urls)), flush=True)
    with ThreadPoolExecutor(max_workers=10) as ex:
        for n, _ in enumerate(ex.map(lambda u: work(u, done), urls), 1):
            if n % 500 == 0:
                print('progress', n, flush=True)
    print('DONE', flush=True)
