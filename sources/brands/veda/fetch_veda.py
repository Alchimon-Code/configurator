# -*- coding: utf-8 -*-
"""Загрузка каталога VEDA MC (drives.ru: ПЧ VEDA VFD, УПП MCD/VEDASTART, опции, VEDA PLC/HMI,
ИБП VEDA UPS, мотор-редукторы VGM). Исключает раздел /category/danfoss/.

Использует только стандартную библиотеку Python.
"""
import collections
import concurrent.futures
import gzip
import html as htmllib
import json
import os
import re
import time
import urllib.error
import urllib.request

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
SITEMAP_URL = 'https://drives.ru/sitemap-shop.xml'
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0'}

ALLOWED_ROOTS = (
    '/category/veda/',
    '/category/sredstva-avtomatizatsii/',
    '/category/vedadrive/',
    '/category/istochniki-bespereboynogo-pitaniya-vedaups/',
    '/category/motor-reduktory/',
    '/category/regulyatory-skorosti/',
)


def fetch(u, timeout=16, retries=3):
    for att in range(retries):
        try:
            time.sleep(0.45)
            return urllib.request.urlopen(urllib.request.Request(u, headers=UA), timeout=timeout).read().decode('utf-8', 'ignore')
        except urllib.error.HTTPError as e:
            if e.code == 429 and att < retries - 1:
                time.sleep(2.5 * (att + 1))
                continue
            raise


def clean_txt(s):
    return re.sub(r'\s+', ' ', htmllib.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def classify(url, title, series):
    u = url.lower()
    t = title.lower()
    if '/sredstva-avtomatizatsii/' in u or 'veda plc' in t or 'veda hmi' in t or 'ведa плк' in t or 'панель оператора' in t:
        return 'v_plc'
    if '/istochniki-bespereboynogo-pitaniya' in u or '/motor-reduktory/' in u or 'ибп ' in t or 'мотор-редуктор' in t or 'редуктор' in t:
        return 'v_mech'
    if '/ustroystva-plavnogo-puska' in u or '/vysokovoltnye-ustroystva-plavnogo-puska' in u or 'плавного пуска' in t or 'упп ' in t:
        return 'v_mcd'
    if '/silovye-optsii/' in u or '/optsii-' in u or '/podavlenie-garmonicheskikh' in u or \
       any(k in t for k in ('дроссель', 'фильтр', 'резистор', 'ферритов', 'модуль тормоз', 'плата расширения', 'пульт управления', 'кабель')):
        return 'v_opt'
    return 'v_vfd'


def parse_kw(feats, title, tcode):
    for k, v in feats.items():
        if 'мощност' in k.lower():
            m = re.search(r'(\d+(?:[.,]\d+)?)', v)
            if m:
                return float(m.group(1).replace(',', '.'))
    m = re.search(r'(\d+(?:[.,]\d+)?)\s*(?:квт|kw)\b', title, re.I)
    if m:
        return float(m.group(1).replace(',', '.'))
    if tcode:
        m = re.search(r'[-_]P(\d+)K(\d)', tcode, re.I)
        if m:
            return float(f'{m.group(1)}.{m.group(2)}')
        m = re.search(r'[-_]PK(\d+)', tcode, re.I)
        if m:
            return float('0.' + m.group(1))
    return None


def parse_cur(feats, title, tcode):
    for k, v in feats.items():
        if 'ток' in k.lower() and ('выход' in k.lower() or 'номинал' in k.lower()):
            m = re.search(r'(\d+(?:[.,]\d+)?)', v)
            if m:
                return float(m.group(1).replace(',', '.'))
    m = re.search(r'(\d+(?:[.,]\d+)?)\s*[aа]\b', title, re.I)
    if m:
        val = float(m.group(1).replace(',', '.'))
        if 0.2 <= val <= 3000:
            return val
    return None


def parse_phs(feats, title, tcode):
    for k, v in feats.items():
        if 'напряжен' in k.lower():
            vl = v.lower()
            if '690' in vl or '660' in vl:
                return '3Ф 690В'
            if '1х2' in vl or '1x2' in vl or '220' in vl or '230' in vl:
                return '1Ф 220В'
            if '3х' in vl or '3x' in vl or '380' in vl or '400' in vl:
                return '3Ф 380В'
    tl = (title + ' ' + (tcode or '')).lower()
    if 't6' in tl or '690' in tl or '660' in tl:
        return '3Ф 690В'
    if 's2' in tl or '1х220' in tl or '1x230' in tl or '220в' in tl:
        return '1Ф 220В'
    if 't4' in tl or '3х380' in tl or '3x400' in tl or '380в' in tl or '400в' in tl:
        return '3Ф 380В'
    return None


def parse_cards(html, cat_url):
    out = []
    # Split by product block start
    parts = html.split('<div class="s-products__right">')
    for chunk in parts[1:]:
        m_a = re.search(r'<div class="s-products__name">\s*<a[^>]*href="([^"]+)"[^>]*>(.*?)</a>', chunk, re.S)
        if not m_a:
            continue
        href, raw_title = m_a.group(1), clean_txt(m_a.group(2))
        url = href if href.startswith('http') else 'https://drives.ru' + href

        feats = {}
        for fk, fv in re.findall(r'<div class="p-features__item-name">(.*?)</div>\s*<div class="p-features__item-val">(.*?)</div>', chunk, re.S):
            k = clean_txt(fk).rstrip(':').strip()
            v = clean_txt(fv).strip()
            if k and v:
                feats[k] = v

        tcode = feats.get('Типовой код', '')
        series = feats.get('Серия', '')
        # Extract order code from title "— ABC00124 —" or slug tail
        sku = ''
        m_code = re.search(r'—\s*([A-Za-z0-9]{5,18})\s*(?:—|$)', raw_title)
        if m_code:
            sku = m_code.group(1)
        if not sku:
            m_slug = re.search(r'-([a-z]{2,4}\d{4,6})/?$', url, re.I)
            if m_slug:
                sku = m_slug.group(1).upper()
        if not sku:
            sku = tcode
        if not sku:
            continue

        # Price
        price = None
        m_p = re.search(r'<span class="price">([\d\s\xa0.,]+)</span>', chunk)
        if m_p:
            pnum = re.sub(r'[^\d.,]', '', m_p.group(1)).replace(',', '.')
            try:
                pv = float(pnum)
                if pv > 0:
                    price = int(pv) if pv.is_integer() else round(pv, 2)
            except ValueError:
                price = None

        in_stock = 'На складе' in chunk[:2800]
        st = 'S' if in_stock else 'Z'

        cat = classify(cat_url, raw_title, series)
        a = {}
        if series:
            a['series'] = series
        if cat in ('v_vfd', 'v_mcd', 'v_mech'):
            kw = parse_kw(feats, raw_title, tcode)
            cur = parse_cur(feats, raw_title, tcode)
            phs = parse_phs(feats, raw_title, tcode)
            if kw is not None:
                a['kw'] = kw
            if cur is not None:
                a['cur'] = cur
            if phs:
                a['phs'] = phs
        m_ip = re.search(r'\b(IP\s?\d{2})\b', raw_title, re.I)
        if m_ip:
            a['ip'] = m_ip.group(1).replace(' ', '').upper()
        elif tcode and re.search(r'-E(20|21|54|55|65)(?:-|$)', tcode):
            a['ip'] = 'IP' + re.search(r'-E(20|21|54|55|65)(?:-|$)', tcode).group(1)

        out.append([sku, tcode if tcode and tcode != sku else '', raw_title, price, st, cat, url, a])
    return out


def main():
    print('[step 1] Читаем sitemap-shop.xml на drives.ru...')
    sm = fetch(SITEMAP_URL)
    all_cats = [l for l in re.findall(r'<loc>(https://drives\.ru/category/[^<]+)</loc>', sm)
                if any(r in l for r in ALLOWED_ROOTS)]
    # Keep only leaf-ish categories (avoid huge parent duplicates if children exist)
    cat_set = set(all_cats)
    leaf_cats = [c for c in all_cats if not any(o != c and o.startswith(c) for o in cat_set)]
    print(f'  Всего категорий VEDA: {len(all_cats)}, листовых: {len(leaf_cats)}')

    def crawl_cat(c_url):
        items = []
        try:
            h1 = fetch(c_url)
            items.extend(parse_cards(h1, c_url))
            pgs = [int(p) for p in re.findall(r'\?page=(\d+)', h1)]
            max_p = min(max(pgs), 12) if pgs else 1
            for p in range(2, max_p + 1):
                try:
                    hp = fetch(f'{c_url}?page={p}')
                    items.extend(parse_cards(hp, c_url))
                except Exception:
                    break
        except Exception as e:
            print(f'  [warn] {c_url}: {e}')
        return items

    print('[step 2] Собираем карточки со страниц категорий (бережный режим)...')
    # Берём существующий кэш если он уже есть, и добираем недостающие разделы
    seen = set()
    rows = []
    out_cat = os.path.join(OUT_DIR, 'veda_catalog.json.gz')
    existing_urls = set()
    if os.path.exists(out_cat):
        prev = json.load(gzip.open(out_cat, 'rt', encoding='utf-8'))
        for r in prev.get('rows', []):
            if r[0] not in seen:
                seen.add(r[0])
                rows.append(r)
                existing_urls.add(r[6])
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as ex:
        for batch in ex.map(crawl_cat, leaf_cats):
            for rec in batch:
                if rec[0] in seen:
                    continue
                seen.add(rec[0])
                rows.append(rec)

    cats = collections.Counter(r[5] for r in rows)
    priced = sum(1 for r in rows if r[3] is not None)
    os.makedirs(OUT_DIR, exist_ok=True)
    out_cat = os.path.join(OUT_DIR, 'veda_catalog.json.gz')
    with gzip.open(out_cat, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'date': '25.12.2026', 'rows': rows}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'[done] VEDA MC: {len(rows):,} поз. (с ценой: {priced:,}), категории={dict(cats)}')
    print(f'       Файл: {out_cat} ({os.path.getsize(out_cat)/1e3:.1f} КБ)')


if __name__ == '__main__':
    main()
