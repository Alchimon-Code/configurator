"""Выгрузка карточек iek.ru: название, артикул, пары «характеристика → значение» из таблиц страницы.
Вход: urls.txt (адреса разделов и товаров). Выход: cards.jsonl (только страницы с артикулом).
Запуск: python3 -u crawl_iek.py. Потоки и пауза — в WORKERS и INTERVAL."""
import json
import os
import re
import ssl
import threading
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
URLS = os.path.join(HERE, 'urls.txt')
OUT = os.path.join(HERE, 'cards.jsonl')
WORKERS = 4
INTERVAL = 0.3
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0'}
TD = re.compile(r'<td[^>]*>(.*?)</td>\s*<td[^>]*>(.*?)</td>', re.S)
TAG = re.compile(r'<[^>]+>')
lock = threading.Lock()


def clean(s):
    return re.sub(r'\s+', ' ', TAG.sub(' ', s)).strip()


def parse(url, html):
    h1 = re.search(r'<h1[^>]*>(.*?)</h1>', html, re.S)
    title = clean(h1.group(1)) if h1 else ''
    text = clean(re.sub(r'<script.*?</script>|<style.*?</style>', ' ', html, flags=re.S))
    art = re.search(r'Артикул[\s:|]*([A-Za-zА-Яа-я0-9][\w\-./]*)', text)
    article = art.group(1) if art else ''
    opts = {}
    for k, v in TD.findall(html):
        k, v = clean(k), clean(v)
        if k and v and len(k) < 120 and k not in opts:
            opts[k] = v
    return {'url': url, 'name': title, 'article': article, 'options': opts}


def fetch(url):
    for attempt in range(4):
        try:
            r = urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=40, context=CTX)
            return r.read().decode('utf-8', 'ignore'), r.status
        except urllib.error.HTTPError as e:
            if e.code == 429:
                time.sleep(5 * (attempt + 1))
                continue
            return None, e.code
        except Exception:
            time.sleep(2)
    return None, 'err'


def main():
    urls = [u.strip() for u in open(URLS, encoding='utf-8') if u.strip()]
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['url'])
            except Exception:
                pass
    todo = [u for u in urls if u not in done]
    print('всего', len(urls), 'к выгрузке', len(todo), flush=True)
    stats = {'ok': 0, 'skip': 0, 'err': 0, 'n': 0}
    it = iter(todo)

    def worker():
        while True:
            with lock:
                url = next(it, None)
            if url is None:
                return
            html, st = fetch(url)
            time.sleep(INTERVAL)
            with lock:
                stats['n'] += 1
                if html and 'Артикул' in html:
                    rec = parse(url, html)
                    with open(OUT, 'a', encoding='utf-8') as f:
                        f.write(json.dumps(rec, ensure_ascii=False) + '\n')
                    stats['ok'] += 1
                elif html is None and st != 404:
                    stats['err'] += 1
                else:
                    stats['skip'] += 1
                if stats['n'] % 100 == 0:
                    print(f"{stats['n']}/{len(todo)} карточек {stats['ok']}, пропущено {stats['skip']}, ошибок {stats['err']}", flush=True)

    ts = [threading.Thread(target=worker) for _ in range(WORKERS)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    print(f"done карточек {stats['ok']}, пропущено {stats['skip']}, ошибок {stats['err']}", flush=True)


if __name__ == '__main__':
    main()
