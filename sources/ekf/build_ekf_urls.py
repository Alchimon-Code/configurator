"""Формирует индекс официальных URL ekfgroup.com для всех артикулов EKF.

Источники (по приоритету):
1. sources/ekf/site/catalog_specs.jsonl — прямые спарсенные карточки товаров.
2. sources/ekf/slugs_extra.json — прямые slug-ссылки.
3. https://ekfgroup.com/sitemap-gen.xml — сопоставление с полнымsitemap (32k+ URL):
   - точное совпадение транслитерированного названия (нормализованное);
   - уникальное совпадение по множеству токенов (при >= 4 значимых токенах).

Для остальных позиций data_ekf_master.py использует официальный поиск:
https://ekfgroup.com/ru/search?q=<SKU> (HTTP 200 OK).

Выход: sources/ekf/ekf_urls.json.gz  ({sku: url_или_slug_после_SITE}).
"""
import gzip
import json
import os
import re
import urllib.request
import xml.etree.ElementTree as ET
from collections import defaultdict

DIR = os.path.dirname(os.path.abspath(__file__))
PRICE_PATH = os.path.join(DIR, 'ekf_price.json')
MASTER_PATH = os.path.join(DIR, 'ekf_master_items.json')
SPECS_PATH = os.path.join(DIR, 'site', 'catalog_specs.jsonl')
EXTRA_PATH = os.path.join(DIR, 'slugs_extra.json')
OUT_PATH = os.path.join(DIR, 'ekf_urls.json.gz')

SITEMAP_URL = 'https://ekfgroup.com/sitemap-gen.xml'
SITE_PREFIX = 'https://ekfgroup.com/ru/catalog/products/'

_TR = {
    'а': 'a', 'б': 'b', 'в': 'v', 'г': 'g', 'д': 'd', 'е': 'e', 'ё': 'e',
    'ж': 'zh', 'з': 'z', 'и': 'i', 'й': 'j', 'к': 'k', 'л': 'l', 'м': 'm',
    'н': 'n', 'о': 'o', 'п': 'p', 'р': 'r', 'с': 's', 'т': 't', 'у': 'u',
    'ф': 'f', 'х': 'h', 'ц': 'c', 'ч': 'ch', 'ш': 'sh', 'щ': 'shh', 'ъ': '',
    'ы': 'y', 'ь': '', 'э': 'e', 'ю': 'yu', 'я': 'ya',
}
# Альтернативная транслитерация (иногда на сайте y/kh/ts/shch/a)
_TR_NORM = str.maketrans({'y': 'i', 'j': 'i', 'w': 'v'})


def translit(s):
    out = []
    for ch in (s or '').lower():
        if ch in _TR:
            out.append(_TR[ch])
        elif 'a' <= ch <= 'z' or '0' <= ch <= '9':
            out.append(ch)
        else:
            out.append('-')
    return re.sub(r'-+', '-', ''.join(out)).strip('-')


def norm_key(s):
    return re.sub(r'[^a-z0-9]+', '', translit(s))


def norm_tokens(s):
    toks = [t for t in translit(s).split('-') if len(t) >= 2 and t not in ('ekf', 'dlya', 'pod', 'bez', 'ili', 'pri', 'tip')]
    return frozenset(toks)


def fetch_sitemap_slugs():
    print(f'Загрузка {SITEMAP_URL} ...')
    req = urllib.request.Request(SITEMAP_URL, headers={'User-Agent': 'Mozilla/5.0'})
    with urllib.request.urlopen(req, timeout=60) as resp:
        xml_bytes = resp.read()
    print(f'Sitemap: {len(xml_bytes):,} байт')
    slugs = []
    for _, el in ET.iterparse(io_bytes(xml_bytes), events=('end',)):
        if el.tag.endswith('}loc') and el.text:
            u = el.text.strip()
            if u.startswith(SITE_PREFIX):
                slugs.append(u[len(SITE_PREFIX):])
            el.clear()
    print(f'Product slugs in sitemap: {len(slugs):,}')
    return slugs


def io_bytes(b):
    import io
    return io.BytesIO(b)


def main():
    price = json.load(open(PRICE_PATH, encoding='utf-8'))
    master = json.load(open(MASTER_PATH, encoding='utf-8'))
    extra = json.load(open(EXTRA_PATH, encoding='utf-8')) if os.path.exists(EXTRA_PATH) else {}

    all_items = {}
    for x in master:
        sku = (x.get('sku') or '').strip()
        if sku:
            all_items[sku] = (x.get('name') or '').strip()
    for sku, pr in price.items():
        if sku not in all_items:
            all_items[sku] = (pr.get('name') or '').strip()
    print(f'Всего уникальных SKU EKF: {len(all_items):,}')

    out = {}
    n_specs = n_extra = n_exact = n_exact_ekf = n_tok = 0

    # 1. Прямые карточки catalog_specs.jsonl
    if os.path.exists(SPECS_PATH):
        with open(SPECS_PATH, encoding='utf-8') as f:
            for line in f:
                try:
                    r = json.loads(line)
                except Exception:
                    continue
                sku = str(r.get('sku') or '').strip()
                u = (r.get('url') or '').strip()
                if sku in all_items and u and sku not in out:
                    if u.startswith(SITE_PREFIX):
                        out[sku] = u[len(SITE_PREFIX):]
                    else:
                        out[sku] = u
                    n_specs += 1

    # 2. slugs_extra.json
    for sku, rec in extra.items():
        if sku in all_items and sku not in out:
            slug = (rec.get('slug') or '').strip() if isinstance(rec, dict) else ''
            if slug:
                out[sku] = slug
                n_extra += 1

    # 3. sitemap-gen.xml
    slugs = fetch_sitemap_slugs()
    by_exact = {}
    by_exact_fuzzy = defaultdict(list)
    by_tokset = defaultdict(list)
    for sl in slugs:
        k = re.sub(r'[^a-z0-9]+', '', sl.lower())
        by_exact.setdefault(k, sl)
        kf = k.translate(_TR_NORM)
        by_exact_fuzzy[kf].append(sl)
        # Также ключ без суффикса "-ekf"
        ts = norm_tokens(sl)
        if len(ts) >= 4:
            by_tokset[ts].append(sl)

    for sku, name in all_items.items():
        if sku in out or not name:
            continue
        k1 = norm_key(name)
        k2 = norm_key(name + ' EKF')
        if k1 in by_exact:
            out[sku] = by_exact[k1]
            n_exact += 1
        elif k2 in by_exact:
            out[sku] = by_exact[k2]
            n_exact_ekf += 1
        else:
            kf1 = k1.translate(_TR_NORM)
            kf2 = k2.translate(_TR_NORM)
            cand = by_exact_fuzzy.get(kf1) if len(by_exact_fuzzy.get(kf1, [])) == 1 else (
                by_exact_fuzzy.get(kf2) if len(by_exact_fuzzy.get(kf2, [])) == 1 else None
            )
            if cand:
                out[sku] = cand[0]
                n_exact_ekf += 1
            else:
                ts = norm_tokens(name)
                if len(ts) >= 4:
                    c2 = by_tokset.get(ts)
                    if c2 and len(c2) == 1:
                        out[sku] = c2[0]
                        n_tok += 1

    with gzip.open(OUT_PATH, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'prefix': SITE_PREFIX, 'urls': out}, f, ensure_ascii=False, separators=(',', ':'))

    sz = os.path.getsize(OUT_PATH)
    pct = 100.0 * len(out) / max(1, len(all_items))
    print(f'Сохранено {OUT_PATH}: {sz:,} байт')
    print(f'Прямых URL: {len(out):,} / {len(all_items):,} ({pct:.1f}%) '
          f'[specs={n_specs:,}, extra={n_extra:,}, exact={n_exact:,}, exact+ekf/norm={n_exact_ekf:,}, tokset={n_tok:,}]')
    print(f'Остальные {len(all_items) - len(out):,} получат fallback https://ekfgroup.com/ru/search?q=<SKU>')


if __name__ == '__main__':
    main()
