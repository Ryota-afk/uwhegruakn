# 番号6で打つ構築の一覧（記事がない構築）：アで作る構築・イで作る構築・環境エの構築。番号 tid は A:順位、I:中心、E:番号
# 使い方: python3 teams_p6.py <アで作る構築> <イで作る構築> <出力>
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__)); fa,fi,outp=sys.argv[1:4]
A=json.load(open(fa)) if os.path.exists(fa) else []; I=json.load(open(fi)) if os.path.exists(fi) else []
E=json.load(open(os.path.join(here,'envE_teams.json')))
out=[{'tid':f"A:{t['rank']}",'mons':t['mons']} for t in A]+[{'tid':t['tid'],'mons':t['mons']} for t in I]+[{'tid':f"E:{t['id']}",'mons':t['mons']} for t in E]
json.dump(out,open(outp,'w')); print('構築',len(out),'（ア',len(A),'イ',len(I),'エ',len(E),'）')
