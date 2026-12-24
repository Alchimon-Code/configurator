"""Совместимые розетки (цоколи) для реле Shenler: поле «Тип используемой розетки» на странице товара.
Пишет sockets.json: {адрес_карточки: [коды розеток]}. Повторный запуск дополняет файл."""
import html as H_
import json
import os
import re
import ssl
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'sockets.json')
URLS = os.path.join(HERE, 'product_urls.txt')
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0'}
CODE = re.compile(r'^[A-Z][A-Z0-9\-]{2,}$')


def sockets_of(page):
    """Коды розеток — ссылки в ячейках строки «Тип используемой розетки» (до конца строки таблицы)."""
    i = page.find('Тип используемой розетки')
    if i < 0:
        return []
    seg = page[i:i + 2000].split('</tr>')[0]
    return [c for c in re.findall(r'>([A-Z][A-Z0-9\-]{2,})<', seg) if CODE.match(c)]


def work(url, res, lock):
    for attempt in range(3):
        try:
            time.sleep(0.5)
            page = urllib.request.urlopen(urllib.request.Request(url, headers=H), timeout=90, context=CTX).read().decode('utf-8', 'ignore')
            with lock:
                res[url] = sockets_of(page)
            return
        except Exception:
            time.sleep(5 + attempt * 10)


if __name__ == '__main__':
    import threading
    res = json.load(open(OUT, encoding='utf-8')) if os.path.exists(OUT) else {}
    urls = [u.strip() for u in open(URLS, encoding='utf-8') if u.strip()]
    todo = [u for u in urls if u not in res]
    lock = threading.Lock()
    with ThreadPoolExecutor(max_workers=2) as ex:
        list(ex.map(lambda u: work(u, res, lock), todo))
    json.dump(res, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    print('done', len(res), 'with sockets', sum(1 for v in res.values() if v))
