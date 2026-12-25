# -*- coding: utf-8 -*-
"""Загрузка официального каталога счётчиков электроэнергии Энергомера (energomera.ru).

Результат: sources/brands/energomera/energomera_catalog.json.gz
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
OUT = os.path.join(HERE, 'energomera_catalog.json.gz')
SITEMAP = 'https://www.energomera.ru/sitemap.xml'

CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (compatible; configurator-bot/1.0)'}


def get(url, timeout=15):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'ignore')


def strip_tags(s):
    return re.sub(r'\s+', ' ', hmod.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def parse_meter(url):
    try:
        page = get(url)
    except Exception:
        return None
    m_h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    if not m_h1:
        return None
    title = strip_tags(m_h1.group(1))
    if not title or len(title) < 4:
        return None
    m_mod = re.search(r'\b((?:CE|ЦЭ)\s?\d{3,4}[A-Za-zА-Яа-я0-9.\- ]{0,16})', title, re.I)
    if m_mod:
        sku = re.sub(r'\s+', ' ', m_mod.group(1)).strip(' .,-')
    else:
        sku = urllib.parse.urlparse(url).path.rstrip('/').rsplit('/', 1)[-1].upper()
    tl = title.lower()
    phs = '3Ф' if ('трехфаз' in tl or 'трёхфаз' in tl or '3-фаз' in tl or re.search(r'ce\s?3\d{2}', tl)) else ('1Ф' if ('однофаз' in tl or re.search(r'ce\s?[12]\d{2}', tl)) else '')
    series_m = re.match(r'(?:CE|ЦЭ)\s?\d{3}', sku, re.I)
    series = series_m.group(0).replace(' ', '').upper() if series_m else 'CE'
    group = 'Трёхфазные' if phs == '3Ф' else ('Однофазные' if phs == '1Ф' else 'Счётчики ЭЭ')
    if 'многотариф' in tl:
        group += ', многотарифные'
    attrs = {'series': series, 'group': group}
    if phs:
        attrs['phs'] = phs
    return {
        'c': 'q_meter',
        's': sku,
        'n': title if 'энергомера' in tl else f'{title} Энергомера',
        'a': attrs,
        'u': url,
    }


def main():
    sm = get(SITEMAP)
    raw_locs = re.findall(r'<loc>(.*?)</loc>', sm)
    urls = sorted(set(
        u.replace('http:/www.', 'https://www.').replace('https:/www.', 'https://www.').replace('http://', 'https://').strip()
        for u in raw_locs
        if '/ru/products/meters/' in u and not u.rstrip('/').endswith('/meters')
    ))
    print(f'Страниц счётчиков Энергомера: {len(urls)}')
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(parse_meter, urls):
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
