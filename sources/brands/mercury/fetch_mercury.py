# -*- coding: utf-8 -*-
"""Загрузка официального каталога счётчиков электроэнергии Меркурий / Инкотекс (incotexcom.ru).

Результат: sources/brands/mercury/mercury_catalog.json.gz
"""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'mercury_catalog.json.gz')
SITEMAP = 'https://www.incotexcom.ru/sitemap.xml'

CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (compatible; configurator-bot/1.0)'}

SKIP_SLUGS = {
    'odnofaznye-schyotchiki', 'odnofaznye-odnotarifnye', 'odnofaznye-mnogotarifnye',
    'tryohfaznye-odnotarifnye', 'tryohfaznye-mnogotarifnye', 'tryohfaznye-schyotchiki',
    'schetchiki-elektroenergii', 'uspd', 'dopolnitelnoe-oborudovanie', 'askue',
}


def get(url, timeout=15):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'ignore')


def strip_tags(s):
    return re.sub(r'\s+', ' ', hmod.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def parse_item(url):
    slug = urllib.parse.urlparse(url).path.rstrip('/').rsplit('/', 1)[-1].lower()
    if not slug or slug in SKIP_SLUGS:
        return None
    if not re.search(r'\d{2,3}', slug):
        return None
    try:
        page = get(url)
    except Exception:
        return None
    m_h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    if not m_h1:
        return None
    title = strip_tags(m_h1.group(1))
    if not title or len(title) < 3:
        return None
    desc_m = re.search(r'<meta[^>]+name="description"[^>]+content="([^"]+)"', page, re.I)
    desc = strip_tags(desc_m.group(1)) if desc_m else ''
    hay = (title + ' ' + desc).lower()
    phs = '3Ф' if ('трехфаз' in hay or 'трёхфаз' in hay or re.search(r'меркурий\s*23\d', hay)) else ('1Ф' if ('однофаз' in hay or re.search(r'меркурий\s*20\d', hay)) else '')
    ser_m = re.search(r'(Меркурий\s*\d{3})', title, re.I)
    series = ser_m.group(1) if ser_m else 'Меркурий'
    group = 'Трёхфазные' if phs == '3Ф' else ('Однофазные' if phs == '1Ф' else 'Приборы учёта')
    sku = title.strip()
    if len(sku) > 36:
        sku = 'М-' + slug.upper()
    attrs = {'series': series, 'group': group}
    if phs:
        attrs['phs'] = phs
    full_name = title if 'счётчик' in title.lower() or 'счетчик' in title.lower() else f'Счётчик электроэнергии {title}'
    if 'инкотекс' not in full_name.lower():
        full_name += ' (Инкотекс)'
    return {
        'c': 'mr_meter',
        's': sku,
        'n': full_name,
        'a': attrs,
        'u': url,
    }


def main():
    sm = get(SITEMAP)
    locs = re.findall(r'<loc>(.*?)</loc>', sm)
    urls = sorted(set(u.replace('http://', 'https://', 1).strip() for u in locs if '/catalogue/' in u))
    print(f'Кандидатов /catalogue/ Инкотекс: {len(urls)}')
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(parse_item, urls):
            if r:
                rows.append(r)
    items = []
    seen = set()
    for r in rows:
        if r['s'] in seen:
            continue
        seen.add(r['s'])
        items.append(r)
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': SITEMAP, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Сохранено {OUT}: {len(items)} поз.')


if __name__ == '__main__':
    main()
