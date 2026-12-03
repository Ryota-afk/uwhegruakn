# 構築ごとに一番合う変更を選ぶ：3段階で絞る
#   python3 round.py r1 <出力>                    … 1段目：すべての候補と、候補が使う枠のもとの構築を8試合ずつ
#   python3 round.py r2 <結果フォルダ> <出力>      … 2段目：1段目の改善幅の上位8候補と、その枠のもとの構築を40試合ずつ
#   python3 round.py r3 <結果フォルダ> <出力>      … 3段目：1・2段目を合わせた改善幅の上位2候補と、その枠のもとの構築を160試合ずつ
#   python3 round.py decide <結果フォルダ> <出力フォルダ> … 採用を決める
# 改善幅 = 候補の勝率 − 同じ枠をもとのポケモンのまま打った勝率（どちらも、その枠のポケモンは必ず選出）
# 採用の基準 θ：空の構築（候補がすべて「何も変えない」）で同じ絞り込みをしたときの、最後に残った候補の改善幅の95%点。
#   本番の構築で、最後に残った候補の改善幅が θ を超え、それが対照の候補でなければ採用する。超えなければM-Cのまま
import json,os,sys,glob,collections
here=os.path.dirname(os.path.abspath(__file__))
TC=json.load(open(os.path.join(here,'team_cands.json')))
def entries_for(t,cids,n):
    E=[]; slots=set()
    for c in t['cands']:
        if c['cid'] in cids: E.append({'key':f"{t['tid']}|c{c['cid']}",'rank':t['rank'],'slot':c['slot'],'set':c['set'],'n':n}); slots.add(c['slot'])
    for s in sorted(slots): E.append({'key':f"{t['tid']}|b{s}",'rank':t['rank'],'slot':s,'set':None,'n':n})
    return E
def load(src):
    W=collections.defaultdict(lambda:[0.0,0])
    for f in glob.glob(os.path.join(src,'*.jsonl')):
        for l in open(f):
            d=json.loads(l)
            if d['phase']!='P5': continue
            x=W[d['key']]; x[0]+=d['wins']; x[1]+=d['games']
    return W
def imp(W,t,c):
    a=W.get(f"{t['tid']}|c{c['cid']}"); b=W.get(f"{t['tid']}|b{c['slot']}")
    if not a or not b or not a[1] or not b[1]: return None
    return a[0]/a[1]-b[0]/b[1]
mode=sys.argv[1]
if mode=='r1':
    E=[e for t in TC for e in entries_for(t,{c['cid'] for c in t['cands']},8)]
    json.dump(E,open(sys.argv[2],'w')); print('1段目',len(E),'組',sum(e['n'] for e in E),'試合')
elif mode in('r2','r3'):
    W=load(sys.argv[2]); top=8 if mode=='r2' else 2; n=40 if mode=='r2' else 160; E=[]
    for t in TC:
        sc=[(imp(W,t,c),c['cid']) for c in t['cands']]; sc=[x for x in sc if x[0] is not None]; sc.sort(reverse=True)
        E+=entries_for(t,{cid for _,cid in sc[:top]},n)
    json.dump(E,open(sys.argv[3],'w')); print(mode,len(E),'組',sum(e['n'] for e in E),'試合')
elif mode=='decide':
    W=load(sys.argv[2]); out=sys.argv[3]; os.makedirs(out,exist_ok=True); T=json.load(open(os.path.join(here,'..','data','teams_m7.json')))
    best={}
    for t in TC:
        fin=[c for c in t['cands'] if W.get(f"{t['tid']}|c{c['cid']}",[0,0])[1]>=200]  # 3段目まで残った候補（8+40+160試合）
        if not fin: continue
        c=max(fin,key=lambda c:imp(W,t,c)); best[t['tid']]=(imp(W,t,c),c,W[f"{t['tid']}|c{c['cid']}"][1])
    nulls=sorted(v[0] for k,v in best.items() if k.startswith('N:'))
    theta=nulls[min(len(nulls)-1,int(0.95*len(nulls)))] if nulls else 0.0
    A=[]; rep=[]; ctrl=0; adopted=0
    for t in TC:
        if t['kind']!='real': continue
        src=next(x for x in T if x['rank']==t['rank']); mons=[dict(m) for m in src['mons']]; b=best.get(t['tid'])
        ok=b and b[0]>theta and b[1]['set'] is not None
        if b and b[0]>theta and b[1]['set'] is None: ctrl+=1
        if ok: mons[b[1]['slot']]={**b[1]['set'],'jp':None}; adopted+=1
        A.append({'rank':t['rank'],'adopted':bool(ok),'change':b[1]['label'] if ok else None,'improve':b[0] if b else None,'slot':b[1]['slot'] if ok else None,'mons':mons})
    agree=0; nrep=0
    for t in TC:
        if t['kind']!='repeat': continue
        a=best.get(f"A:{t['rank']}"); r=best.get(t['tid'])
        if not a or not r: continue
        nrep+=1; ca=a[1]['label'] if a[0]>theta and a[1]['set'] else 'M-Cのまま'; cr=r[1]['label'] if r[0]>theta and r[1]['set'] else 'M-Cのまま'
        agree+=ca==cr; rep.append({'rank':t['rank'],'1回目':ca,'2回目':cr})
    json.dump(A,open(os.path.join(out,'A3_teams.json'),'w'),ensure_ascii=False,indent=1)
    cnt=collections.Counter(a['change'].split('を',1)[1] for a in A if a['change'])
    rep_txt={'採用の基準θ（空の構築の95%点）':theta,'空の構築の最後の改善幅':nulls,'採用した構築':adopted,'対照の候補がθを超えた構築':ctrl,
             'やり直しの一致':f'{agree}/{nrep}','やり直しの中身':rep,'採用された変更の数':cnt.most_common()}
    json.dump(rep_txt,open(os.path.join(out,'team_report.json'),'w'),ensure_ascii=False,indent=1)
    print(f'θ={theta:.3f} 採用{adopted}/{sum(1 for t in TC if t["kind"]=="real")} 対照がθ超え{ctrl} やり直し一致{agree}/{nrep}')
