# -*- coding: utf-8 -*-
"""Загрузка официального каталога Евроавтоматика F&F (fif.by/catalog).

Результат: sources/brands/fif/fif_catalog.json.gz
"""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'fif_catalog.json.gz')
BASE = 'https://fif.by'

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


def fetch_category(cat_path):
    url = BASE + cat_path
    try:
        page = get(url)
    except Exception:
        return []
    m_h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    group = strip_tags(m_h1.group(1))[:65] if m_h1 else cat_path.rsplit('/', 1)[-1]
    discontinued = 'discontinued' in cat_path
    out = []
    # Match each product card anchor + optional hidden-info JSON
    # Find product cards by <a href="/catalog/SLUG">...</a> with adjacent hidden-info
    chunks = re.split(r'(?=<div[^>]+class="[^"]*(?:product-item|catalog-item|item-card|prod-item))', page)
    if len(chunks) <= 1:
        chunks = [page]
    for ch in chunks:
        # Try hidden-info JSON which has exact EA article code in key "795"
        j_all = re.findall(r'<div class="hidden-info"[^>]*>(\{.*?\})</div>', ch, re.S)
        # Extract product links that aren't category nav
        links = re.findall(r'href="(/catalog/[a-z0-9_-]+)"[^>]*>\s*([^<]{2,60}?)\s*</a>', ch, re.I)
        prod_links = []
        seen_l = set()
        for href, txt in links:
            t = strip_tags(txt)
            if not t or t.lower() in ('подробнее', 'купить', 'сравнить', 'в корзину', group.lower()):
                continue
            if href in seen_l or href == cat_path:
                continue
            seen_l.add(href)
            prod_links.append((href, t))
        if len(j_all) == len(prod_links) and j_all:
            for (href, model), jtxt in zip(prod_links, j_all):
                try:
                    jd = json.loads(jtxt)
                except Exception:
                    jd = {}
                sku = str(jd.get('795') or '').strip() or href.rsplit('/', 1)[-1].upper()
                pwr = str(jd.get('228') or '').strip()
                out.append((sku, model, BASE + href, group, pwr, discontinued))
        else:
            for href, model in prod_links:
                # ignore obvious Russian category titles without model digits/dash when no hidden-info
                if not re.search(r'[A-Za-z0-9]', model):
                    continue
                if re.search(r'[а-яё]{4,}', model.lower()) and not re.search(r'[A-Z]{2,}-?\d', model):
                    continue
                sku = href.rsplit('/', 1)[-1].upper()
                out.append((sku, model, BASE + href, group, '', discontinued))
    return out


def main():
    home = get(BASE + '/catalog')
    cats = sorted(set(re.findall(r'href="(/catalog/[a-z0-9_-]+)"', home)))
    print(f'Категорий на fif.by: {len(cats)}')

    # Fetch all category pages in parallel
    all_rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for res in ex.map(fetch_category, cats):
            all_rows.extend(res)

    items = []
    seen_sku = set()
    seen_url = set()
    for sku, model, url, group, pwr, disc in all_rows:
        # prefer EAxx.xxx.xxx sku over slug fallback
        if url in seen_url and not sku.startswith('EA'):
            continue
        if sku in seen_sku:
            continue
        seen_sku.add(sku)
        seen_url.add(url)
        series = re.split(r'[\s\-_/]+', model)[0][:20]
        attrs = {'series': series, 'group': group}
        if pwr:
            attrs['pwr'] = pwr[:30]
        rec = {
            'c': 'j_auto',
            's': sku,
            'n': f'{group}: {model} (Евроавтоматика F&F)' if group and model.lower() not in group.lower() else f'{model} (Евроавтоматика F&F)',
            'a': attrs,
            'u': url,
        }
        if disc:
            rec['st'] = 'Снят с производства'
        items.append(rec)

    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': BASE + '/catalog', 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    ea_cnt = sum(1 for x in items if x['s'].startswith('EA'))
    print(f'Сохранено {OUT}: {len(items)} поз. (с кодом EAxx: {ea_cnt})')


if __name__ == '__main__':
    main()
