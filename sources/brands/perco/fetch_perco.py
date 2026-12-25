# -*- coding: utf-8 -*-
"""Сбор официального каталога PERCo (perco.ru): турникеты, электронные проходные, контроллеры СКУД, считыватели, замки."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://www.perco.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'perco_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}


def fetch(url, timeout=10):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def detect_group(title):
    t = title.lower()
    if any(k in t for k in ['турникет', 'трипод', 'роторн', 'полноростов', 'скоростн']):
        return 'Турникеты'
    if 'проходн' in t:
        return 'Электронные проходные'
    if 'калитк' in t or 'огражд' in t or 'шлагбаум' in t:
        return 'Калитки и ограждения'
    if 'контроллер' in t:
        return 'Контроллеры СКУД'
    if 'считывател' in t or 'терминал' in t:
        return 'Считыватели и биометрия'
    if 'замок' in t or 'защёлк' in t or 'защелк' in t:
        return 'Замки электромеханические'
    if 'картоприемн' in t or 'картоприёмн' in t:
        return 'Картоприёмники'
    if 'по ' in t or 'программн' in t or 'модуль' in t:
        return 'ПО и модули СКУД'
    return 'Аксессуары СКУД'


def extract_model(title, slug):
    m = re.search(r'\b([A-Z]{1,4}[A-Z0-9/\-]{0,6}\d+[A-Za-z0-9.\-/]*)\b', title)
    if m and len(m.group(1)) <= 22:
        return m.group(1)
    return slug.replace('.php', '').upper()[:22]


def parse_product(url):
    h = fetch(url)
    hm = re.search(r'<h1[^>]*>(.*?)</h1>', h, re.S)
    if not hm:
        return None
    title = clean_txt(hm.group(1))
    if not title or len(title) < 4:
        return None
    slug = url.rstrip('/').split('/')[-1]
    price = None
    pm = re.search(r'itemprop="price"[^>]*content="([\d.,]+)"', h)
    if pm:
        try:
            v = float(pm.group(1).replace(',', '.'))
            if v > 50:
                price = round(v, 2)
        except ValueError:
            pass
    if price is None:
        m2 = re.search(r'(\d[\d\s]{2,8})\s*(?:₽|руб)', clean_txt(h[:120000]))
        if m2:
            try:
                v = float(m2.group(1).replace(' ', ''))
                if 500 <= v <= 5e6:
                    price = round(v, 2)
            except ValueError:
                pass
    sku = extract_model(title, slug)
    name = title if 'perco' in title.lower() else f'{title} PERCo'
    grp = detect_group(title)
    ser = 'PERCo-Web' if 'web' in title.lower() else ('Biometrics' if 'биометр' in title.lower() else 'PERCo')
    return {'s': sku, 'c': 'pc_skud', 'n': name, 'p': price, 'u': url, 'a': {'group': grp, 'series': ser}}


def main():
    sm = fetch(BASE + '/sitemap-iblock-products.xml', timeout=15)
    urls = sorted(set(u for u in re.findall(r'<loc>(https://www\.perco\.ru/products/[^<]+)</loc>', sm) if u.endswith('.php')))
    print(f'PERCo leaf URLs: {len(urls)}')
    by_sku = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=10) as ex:
        for rec in ex.map(lambda u: _safe(parse_product, u), urls):
            if not rec:
                continue
            s = rec['s']
            if s in by_sku:
                suf = rec['u'].split('/')[-1].replace('.php', '')[-6:].upper()
                alt = f'{s}-{suf}'
                if alt not in by_sku:
                    rec['s'] = alt
                    by_sku[alt] = rec
            else:
                by_sku[s] = rec
    items = sorted(by_sku.values(), key=lambda x: x['s'])
    priced = sum(1 for x in items if x.get('p') is not None)
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'PERCo', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}')


def _safe(fn, arg):
    try:
        return fn(arg)
    except Exception:
        return None


if __name__ == '__main__':
    main()
