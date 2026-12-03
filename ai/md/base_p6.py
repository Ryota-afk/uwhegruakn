# 番号6の結果から、構築ごとに一番勝った3体の組を基本選出にする
# 使い方: python3 base_p6.py <番号6の結果フォルダ> <出力>
import json,os,sys,glob,collections
src,outp=sys.argv[1:3]; R=collections.defaultdict(dict)
for f in glob.glob(os.path.join(src,'*.jsonl')):
    for l in open(f):
        d=json.loads(l)
        if d['phase']!='P6': continue
        tid,j=d['key'].rsplit('|',1); R[tid][int(j)]=(d['wins'],d['games'])
TRIOS=[[a,b,c] for a in range(6) for b in range(a+1,6) for c in range(b+1,6)]
out={tid:{'trio':TRIOS[max(v,key=lambda j:(v[j][0]/v[j][1],-j))],'wr':{j:v[j][0]/v[j][1] for j in v}} for tid,v in R.items()}
json.dump(out,open(outp,'w'),indent=1); print('基本選出を決めた構築',len(out))
