"""Chint (ensmas.ru, каталог CHINT Россия): сбор адресов каталога из карты сайта.
Пишет catalog_urls_all.txt (все адреса /catalog/) и product_urls.txt (адреса, похожие на карточки)."""
import concurrent.futures as cf
import os
import re
import ssl
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
CTX = ssl._create_unverified_context()
H = {'User-Agent': 'Mozilla/5.0'}


def get(u):
    for _ in range(3):
        try:
            return urllib.request.urlopen(urllib.request.Request(u, headers=H), timeout=60, context=CTX).read().decode('utf-8', 'ignore')
        except Exception:
            pass
    return ''


if __name__ == '__main__':
    idx = get('https://ensmas.ru/sitemap.xml')
    subs = re.findall(r'<loc>([^<]+)</loc>', idx)
    print('sitemaps', len(subs), flush=True)
    urls = set()
    with cf.ThreadPoolExecutor(4) as ex:
        for s, t in zip(subs, ex.map(get, subs)):
            locs = re.findall(r'<loc>([^<]+)</loc>', t)
            urls.update(u for u in locs if '/catalog/' in u)
    print('catalog urls', len(urls), flush=True)
    with open(os.path.join(HERE, 'catalog_urls_all.txt'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(sorted(urls)) + '\n')
    prod = sorted(u for u in urls if u.rstrip('/').count('/') >= 6)
    print('candidate product urls', len(prod), flush=True)
    with open(os.path.join(HERE, 'product_urls.txt'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(prod) + '\n')
