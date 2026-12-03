// 番号2・3で打つ試合の行を作る
//   node gen_md.js P2 <範囲k> <範囲の数K> <試合数n> <種>        … 要素ごとに、共通の5体の組2つ（段階1と同じ）に入れて、M-Cの206構築と打つ。要素は必ず選出
//   node gen_md.js P3 <範囲k> <範囲の数K> <試合数n> <種> <計画>  … 計画 [{rank,fid,slots}] の各候補で入れ替えた構築を、M-Cの206構築と打つ。入れた枠は必ず選出
//   node gen_md.js P4 <中心の番号> <組の分け数> <試合数n> <種> <組の範囲>  … 番号4（中心＋単位2つ）
//   node gen_md.js P6 <範囲k> <範囲の数K> <試合数n> <種> <構築ファイル>  … 番号6（3体の組20通り）
// 出力：1行目にJSON（各試合の key・swap）、2行目以降に pegame の入力行
const C=require('./common'); const {Dex,T,toSet,base,makeRng,gameLine}=C; const fs=require('fs');
const [mode,kS,KS,nS,seedS,planF]=process.argv.slice(2); const k=+kS,K=+KS,n=+nS; const R=makeRng(+seedS);
// 番号2・3の材料は、その計算のときだけ読む
const EL=(mode==='P2')?JSON.parse(fs.readFileSync(__dirname+'/elements.json')):[]; const FQ=(mode==='P3')?JSON.parse(fs.readFileSync(__dirname+'/freq_elems.json')):[];
const SH=JSON.parse(fs.readFileSync(__dirname+'/../megascr/shells.json'));
const meta=[], lines=[]; let g=0;
const conflict=(a,b)=>base(a)===base(b)||Dex.items.get(a.item).id===Dex.items.get(b.item).id;
if(mode==='P2'){
  for(const e of EL){ if(e.id%K!==k) continue;
    for(const sh of ['shell1','shell2']){
      const mem=SH[sh].map(toSet); const alt=toSet(SH[sh+'_alt']);
      const team=[e.set]; for(const m of mem){ if(conflict(m,e.set)){ if(!conflict(alt,e.set)&&!team.some(x=>conflict(x,alt))) team.push(alt); } else team.push(m); }
      for(let i=0;i<n;i++){ const x=gameLine(team,0,g++,R); lines.push(x.line); meta.push({key:`${e.id}|${sh}`,swap:x.swap,rank:x.rank,kind:x.kind}); } } }
} else if(mode==='P4'){
  // 番号4：中心（新ポケモン24体＋新メガ4体、各1型目）＋M-Cの構築の単位2つの3体で、M-Cの206構築と打つ。中心の番号 c は引数の範囲kで、組は kk/KK で分ける
  const UN=JSON.parse(fs.readFileSync(__dirname+'/../megascr/units.json')); const CE=JSON.parse(fs.readFileSync(__dirname+'/centers.json'));
  // 使い方: P4 <中心の番号> <組の分け数> <試合数> <種> <組の範囲>
  const c=k, KK=K, kk=+(planF||0); const ctr=CE[c].set; const U=UN.map(u=>toSet(u.set));
  const ok=U.map((u,i)=>i).filter(i=>!conflict(U[i],ctr));
  const pairs=[]; for(let a=0;a<ok.length;a++) for(let b=a+1;b<ok.length;b++){ if(UN[ok[a]].jp===UN[ok[b]].jp||conflict(U[ok[a]],U[ok[b]])) continue; pairs.push([ok[a],ok[b]]); }
  pairs.forEach(([a,b],pi)=>{ if(pi%KK!==kk) return; const trio=[ctr,U[a],U[b]];
    for(let i=0;i<n;i++){ const x=gameLine(trio,0,g++,R); lines.push(x.line); meta.push({key:`${c}|${a}|${b}`,swap:x.swap,rank:x.rank,kind:x.kind}); } });
} else if(mode==='P6'){
  // 番号6：記事がない構築ごとに、3体の組20通りを n 試合ずつ、M-Cの206構築と打つ（基本選出を決めるため）。先発はランダム
  const TM=JSON.parse(fs.readFileSync(planF)); const TRIOS=[]; for(let a=0;a<6;a++) for(let b=a+1;b<6;b++) for(let c=b+1;c<6;c++) TRIOS.push([a,b,c]);
  TM.forEach((tm,ti)=>{ if(ti%K!==k) return; const mons=tm.mons.map(toSet);
    TRIOS.forEach((tr,j)=>{ if(tr.some(i=>i>=mons.length)) return; const sub=tr.map(i=>mons[i]);
      for(let i=0;i<n;i++){ const x=gameLine(sub,0,g++,R,undefined,mons); lines.push(x.line); meta.push({key:`${tm.tid}|${j}`,swap:x.swap,rank:x.rank,kind:x.kind}); } }); });
} else if(mode==='P7'){
  // 番号7：メガの型ごとに、共通の5体の組2つに入れて、環境イと環境エの相手と n 試合ずつ。メガは必ず選出
  // 環境イ：M-Cの206構築50%（記事の選出）・アで作る構築25%・イで作る構築25%（どちらも番号6の基本選出）。環境エ：1,000構築（基本選出）
  const MS=JSON.parse(fs.readFileSync(__dirname+'/mega7_sets.json')); const B=JSON.parse(fs.readFileSync(__dirname+'/base_selection.json'));
  const A=JSON.parse(fs.readFileSync(__dirname+'/A_teams.json')), I=JSON.parse(fs.readFileSync(__dirname+'/I_teams.json')), EN=JSON.parse(fs.readFileSync(__dirname+'/envE_teams.json'));
  const withBase=(mons,tid)=>{ const tr=B[tid].trio; const lead=R.pick(tr); return {mons,order:[lead,...tr.filter(i=>i!==lead)],kind:'基本'}; };
  const oppI=(ourJp)=>{ const r=R.r();
    if(r<0.5){ const t=R.pick(T); const os=C.oppSelect(t,ourJp,R); return {mons:t.mons,order:os.order,kind:'M'+os.kind[0],tag:'M:'+t.rank}; }
    if(r<0.75){ const t=R.pick(A); return {...withBase(t.mons,'A:'+t.rank),kind:'ア',tag:'A:'+t.rank}; }
    const t=R.pick(I); return {...withBase(t.mons,t.tid),kind:'イ',tag:t.tid}; };
  const oppE=()=>{ const t=R.pick(EN); return {...withBase(t.mons,'E:'+t.id),kind:'エ',tag:'E:'+t.id}; };
  MS.forEach((ms,si)=>{ if(si%K!==k) return;
    for(const sh of ['shell1','shell2']){
      const mem=SH[sh].map(toSet); const alt=toSet(SH[sh+'_alt']);
      const team=[ms.set]; for(const m of mem){ if(conflict(m,ms.set)){ if(!conflict(alt,ms.set)&&!team.some(x=>conflict(x,alt))) team.push(alt); } else team.push(m); }
      const ourJp=team.map(C.jpName).filter(Boolean);
      for(const env of ['I','E']) for(let i=0;i<n;i++){ const opp=env==='I'?oppI(ourJp):oppE(); const x=C.gameLineVs(team,0,g++,R,opp);
        lines.push(x.line); meta.push({key:`${si}|${sh}|${env}`,swap:x.swap,rank:opp.tag,kind:opp.kind}); } } });
} else if(mode==='P5'){
  // 構築ごとの変更の評価：一覧 [{key,rank,slot,set,n}] の各行で、M-Cの構築の slot 番を set に替え（set が無ければもとのまま）、
  // その枠を必ず選出して、M-Cの206構築と n 試合。使い方: P5 <範囲k> <範囲の数K> <使わない> <種> <一覧>
  const EN=JSON.parse(fs.readFileSync(planF));
  EN.forEach((e,ei)=>{ if(ei%K!==k) return; const t=T.find(x=>x.rank===e.rank); const mons=t.mons.map(toSet); if(e.set) mons[e.slot]={...e.set};
    for(let i=0;i<e.n;i++){ const x=gameLine(mons,e.slot,g++,R); lines.push(x.line); meta.push({key:e.key,swap:x.swap,rank:x.rank,kind:x.kind}); } });
} else if(mode==='P3'){
  const plan=JSON.parse(fs.readFileSync(planF));
  plan.forEach((p,pi)=>{ if(pi%K!==k) return; const t=T.find(x=>x.rank===p.rank); const f=FQ[p.fid];
    for(const slot of p.slots){ const mons=t.mons.map(toSet);
      mons[slot]=f.kind==='poke'?{...f.set}:{...mons[slot],item:f.name};
      for(let i=0;i<n;i++){ const x=gameLine(mons,slot,g++,R); lines.push(x.line); meta.push({key:`${p.rank}|${p.fid}|${slot}`,swap:x.swap,rank:x.rank,kind:x.kind}); } } });
}
console.log(JSON.stringify(meta)); console.log(lines.join('\n'));
