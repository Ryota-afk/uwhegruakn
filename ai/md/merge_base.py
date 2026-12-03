# 基本選出をまとめる：イで作る構築は前回（base_selection.json の I: の分）、アで作る構築と環境エは今回
# 使い方: python3 merge_base.py <今回の基本選出> <出力>
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__)); newf,outp=sys.argv[1:3]
old=json.load(open(os.path.join(here,'base_selection.json'))); new=json.load(open(newf))
out={k:v for k,v in old.items() if k.startswith('I:')}; out.update(new)
json.dump(out,open(outp,'w'),indent=1); print('基本選出',len(out),'（ア',sum(k.startswith('A:') for k in out),'イ',sum(k.startswith('I:') for k in out),'エ',sum(k.startswith('E:') for k in out),'）')
