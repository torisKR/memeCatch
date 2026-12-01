import json, hashlib, re, collections, sys
from bs4 import BeautifulSoup
B='http://127.0.0.1:3091'
C=json.load(open('crawl-off/crawl.json'))
def soup(path):
    u=B+path if path!='/' else B
    try: h=open('crawl-off/html/'+hashlib.sha1(u.encode()).hexdigest()+'.html').read()
    except FileNotFoundError:
        h=open('crawl-off/html/'+hashlib.sha1((B+'/').encode()).hexdigest()+'.html').read()
    s=BeautifulSoup(h,'lxml'); [t.decompose() for t in s(['script','style','template','noscript'])]; return s, h
def txt(el): return re.sub(r'\s+',' ',el.get_text(' ',strip=True)) if el else ''
def ld(h):
    out=[]
    for m in re.finditer(r'<script type="application/ld\+json">(.*?)</script>',h,re.S):
        try: out.append(json.loads(m.group(1)))
        except Exception as e: out.append({'_err':str(e)})
    return out
R={}
# weekly issue
s,h=soup('/weekly/2026-w49'); m=s.find('main')
items=m.select('article')
R['weekly']={'title':s.title.text,'h1':txt(s.find('h1')),'items':len(items),
 'item_text_len':[len(re.sub(r'\s','',txt(a.find('p') if a.find('p') else a))) for a in items],
 'item_paras':[txt(a)[:60] for a in items],
 'ld_types':[x.get('@type') for x in ld(h)], 'byline':txt(m.find(string=re.compile('글·검수')).parent) if m.find(string=re.compile('글·검수')) else None,
 'links':sorted({a['href'] for a in m.find_all('a',href=True) if '/memes/' in a['href']}),
 'sources':[a['href'] for a in m.find_all('a',href=True) if a['href'].startswith('http') and '127.0.0.1' not in a['href']]}
art=[x for x in ld(h) if x.get('@type')=='Article']
R['weekly']['article']={k:art[0].get(k) for k in ('headline','datePublished','dateModified','author')} if art else None
# hubs intros
def intro_len(path):
    s,h=soup(path); m=s.find('main')
    ps=[p for p in m.find_all('p') if len(p.get_text(strip=True))>40]
    first=[]
    for p in ps[:6]: first.append(re.sub(r'\s','',p.get_text()))
    return {'title':s.title.text,'h1':txt(s.find('h1')),'intro_chars_first3p':sum(len(x) for x in first[:3]),'main_chars':len(re.sub(r'\s','',m.get_text())), 'p_samples':[x[:50] for x in first[:2]]}
for p in ['/slang','/collections/challenge','/collections/song','/collections/image','/timeline','/works','/collections']:
    R[p]=intro_len(p)
# timeline era intros
s,h=soup('/timeline'); m=s.find('main')
R['timeline_eras']=[(sec.get('id'), len(re.sub(r'\s','',' '.join(p.get_text() for p in sec.find_all('p',recursive=True)[:3])))) for sec in m.select('section[id^=y]')]
# works hubs
for e in C['sitemap']:
    if '/works/' in e['loc']:
        path=e['loc'].replace(B,'')
        s,h=soup(path); m=s.find('main')
        R[path]={'title':s.title.text,'cards':len({a['href'] for a in m.find_all('a',href=True) if '/memes/' in a['href']}),
          'has_label':'작품 정보' in m.get_text(), 'ext':[a['href'] for a in m.find_all('a',href=True) if a['href'].startswith('http') and '127.0.0.1' not in a['href']][:3],
          'imgs':[i.get('src') for i in m.find_all('img') if 'ytimg' not in (i.get('src') or '')][:3],
          'intro':sum(len(re.sub(r'\s','',p.get_text())) for p in m.find_all('p')[:2]), 'ld':[x.get('@type') for x in ld(h)]}
# urimalsaem blocks across details
cnt=0; bad=[]
for e in C['sitemap']:
    if re.match(r'^http://127.0.0.1:3091/memes/',e['loc']):
        h=open('crawl-off/html/'+hashlib.sha1(e['loc'].encode()).hexdigest()+'.html').read()
        if '우리말샘' in h and 'data-detail-order="dictionary"' in h:
            cnt+=1
            blk=re.search(r'data-detail-order="dictionary".*?</section>',h,re.S).group(0)
            if 'CC BY-SA 2.0 KR' not in blk or 'opendict.korean.go.kr' not in blk: bad.append(e['loc'][-30:])
R['urimalsaem']={'blocks':cnt,'missing_license_or_link':bad}
# trust docs
for p in ['/about','/editorial','/privacy','/contact','/terms']:
    s,h=soup(p); m=s.find('main')
    R[p]={'title':s.title.text,'h2':[txt(x) for x in m.find_all(['h2'])][:16],'chars':len(re.sub(r'\s','',m.get_text())),'ids':[x.get('id') for x in m.find_all(id=True)][:20]}
s,h=soup('/privacy'); t=txt(s.find('main'))
R['privacy_terms']={k:(k in t) for k in ['웹 비콘','IP 주소','쿠키','policies.google.com/technologies/partner-sites','adssettings.google.com','유럽','영국','스위스','동의','meme_video_play','기기 식별자']}
R['privacy_links']=[a['href'] for a in s.find('main').find_all('a',href=True) if 'google' in a['href']]
s,h=soup('/editorial'); m=s.find('main'); c=m.find(id='corrections')
R['corrections']=txt(c)[:400] if c else None
s,h=soup('/about'); R['about_editor']=bool(s.find(id='editor')); R['about_text_sample']=txt(s.find(id='editor'))[:300] if s.find(id='editor') else None
# guides JSON-LD
for g in ['/guides/checking-meme-sources','/guides/usage-signals']:
    s,h=soup(g); R[g]={'ld':[(x.get('@type'),x.get('datePublished'),x.get('dateModified'),(x.get('author') or {}).get('url')) for x in ld(h) if x.get('@type') in ('Article','BlogPosting')]}
# nav / footer / bottom tabs (home)
s,h=soup('/')
hdr=s.find(attrs={'data-site-header':True}); foot=s.find('footer'); tabs=s.find(attrs={'data-site-bottom-nav':True})
R['header_links']=[(txt(a),a['href']) for a in hdr.find_all('a',href=True)][:30]
R['footer_links']=[(txt(a),a['href']) for a in foot.find_all('a',href=True)]
R['bottom_tabs']=[(txt(a),a['href']) for a in tabs.find_all('a',href=True)]
banned_nav=['/community','/rankings','/news','/quiz','/studio']
R['nav_banned']=[(w,a) for w,lst in [('header',R['header_links']),('footer',R['footer_links']),('tabs',R['bottom_tabs'])] for a in lst if any(a[1].startswith(b) for b in banned_nav)]
m=s.find('main'); R['home_sections']=[txt(x)[:40] for x in m.find_all(['h1','h2'])]
R['home_banned']=[w for w in ['밈대결','퀴즈','0일 연속','커뮤니티','TPO'] if w in txt(m)]
R['lang_menu']=len(s.select('[data-locale-option], [data-lang-option], select option')) 
R['meta_adsense']=re.findall(r'<meta name="google-adsense-account" content="([^"]+)"',h)
json.dump(R,open('content_checks.json','w'),ensure_ascii=False,indent=1)
print(json.dumps(R,ensure_ascii=False,indent=1)[:12000])
