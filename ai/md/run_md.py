# gen_md.js で行を作り、pegame で打ち、key ごとの勝ち数を書き出す。CPUの数だけ並べて動かす
# 使い方: python3 run_md.py <出力> <gen_md.js に渡す引数...>   環境変数 CANDS で型の候補ファイルを指定（既定 cands_md.txt）
import json,os,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
here=os.path.dirname(os.path.abspath(__file__)); ai=os.path.dirname(here)
out=sys.argv[1]; gargs=sys.argv[2:]
PEGAME=os.environ.get('PEGAME',os.path.join(ai,'..','pebench','target','release','pegame'))
CANDS=os.environ.get('CANDS',os.path.join(here,'cands_md.txt'))
NP=int(os.environ.get('NPROC',os.cpu_count() or 2)); T0=time.time()
g=subprocess.run(['node',os.path.join(here,'gen_md.js')]+gargs,capture_output=True,text=True,check=True).stdout.split('\n')
meta=json.loads(g[0]); lines=[x for x in g[1:] if x.strip()]
env=dict(os.environ,PE_NB='4')
def run(ch):
    r=subprocess.run([PEGAME,CANDS],input='\n'.join(ch)+'\n',capture_output=True,text=True,env=env)
    o=r.stdout.strip().split('\n') if ch else []
    if len(o)!=len(ch): raise RuntimeError(f'pegame の出力が足りない {len(o)}/{len(ch)} {r.stderr[-500:]}')
    return o
parts=[lines[i::NP] for i in range(NP)]
with ThreadPoolExecutor(NP) as ex: res=list(ex.map(run,parts))
outv=[None]*len(lines)
for i in range(NP): outv[i::NP]=res[i]
agg={}
for m,o in zip(meta,outv):
    v=float(o.split(':')[0]); r=0.5 if v==0 else ((1.0 if v>0 else 0.0) if not m['swap'] else (0.0 if v>0 else 1.0))
    x=agg.setdefault(m['key'],[0.0,0,[]]); x[0]+=r; x[1]+=1; x[2].append([m['rank'],m['kind'],r])
with open(out,'w') as f:
    for key,(w,gm,d) in agg.items(): f.write(json.dumps({'phase':gargs[0],'key':key,'wins':w,'games':gm,'d':d},ensure_ascii=False)+'\n')
print(f'{gargs[0]} 範囲{gargs[1]}/{gargs[2]} 組{len(agg)} 試合{len(lines)} {time.time()-T0:.0f}秒 並列{NP}')
