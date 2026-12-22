#!/usr/bin/env python3
"""Fetch product data (title, price, state) for KEAZ articles linked from the user's product pages.

Sequential on purpose, with a short pause between requests. Raw pages are not kept.
Output: related.json {article: {title, base, close, deleted, replace, url}}
"""
import html, json, os, sys, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'related.json')


def grab(s, var):
    marker = 'ng-init="'
    i = 0
    while True:
        i = s.find(marker, i)
        if i < 0:
            return None
        j = i + len(marker)
        k = s.find('"', j)
        body = html.unescape(s[j:k]).strip()
        i = k
        if body.startswith(var + ' = '):
            try:
                obj, _ = json.JSONDecoder().raw_decode(body[len(var) + 3:].strip())
                return obj
            except Exception:
                return None


def main():
    emb = json.load(open(os.path.join(HERE, 'keaz_embed.json')))
    users = set(open(os.path.join(HERE, 'skus.txt')).read().split())
    arts = []
    for v in emb.values():
        for r in v['related']:
            if r['a'] not in users and r['a'] not in arts:
                arts.append(r['a'])
    res = json.load(open(OUT)) if os.path.exists(OUT) else {}
    todo = [a for a in arts if a not in res or 'error' in res[a]]
    print('related articles', len(arts), 'to fetch', len(todo), flush=True)
    for n, a in enumerate(todo, 1):
        url = f'https://keaz.ru/catalog/product/{a}'
        try:
            req = urllib.request.Request(url, headers={'User-Agent': 'Mozilla/5.0'})
            s = urllib.request.urlopen(req, timeout=40).read().decode('utf-8', 'replace')
            p = grab(s, 'product')
            if not p or str(p.get('article')) != a:
                res[a] = {'error': 'no product data', 'url': url}
            else:
                res[a] = {
                    'title': p.get('title') or p.get('name'),
                    'base': p.get('basePriceNotFormatted'),
                    'close': bool((p.get('close') or {}).get('isClose')),
                    'deleted': bool(p.get('isDeleted')),
                    'replace': (p.get('productReplace') or {}).get('article') if isinstance(p.get('productReplace'), dict) else p.get('productReplace'),
                    'url': url,
                }
        except Exception as e:
            res[a] = {'error': str(e)[:200], 'url': url}
        if n % 20 == 0 or n == len(todo):
            json.dump(res, open(OUT, 'w'), ensure_ascii=False)
            errs = sum('error' in v for v in res.values())
            print(n, '/', len(todo), 'errors so far', errs, flush=True)
        time.sleep(0.4)
    json.dump(res, open(OUT, 'w'), ensure_ascii=False, indent=1)
    print('done', len(res), 'errors', sum('error' in v for v in res.values()), flush=True)


if __name__ == '__main__':
    main()
