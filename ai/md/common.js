// M-D の計算で共通に使う部品：相手の206構築（M-C）、記事の選出の決まり、型の変換、対戦の行の作り方
const S=require('../sim'); const {newBattle}=S; const {stateOf,U}=require('../pe_conv'); const fs=require('fs');
const PS=require(S.PSROOT); const Dex=PS.Dex.mod('champions');
const T=JSON.parse(fs.readFileSync(__dirname+'/../data/teams_m7.json'));
const SEL=Object.fromEntries(JSON.parse(fs.readFileSync(__dirname+'/../data/selections_m7.json')).map(s=>[s.rank,s]));
const jpOf={}; for(const t of T) for(const m of t.mons) jpOf[Dex.species.get(m.species).id]=m.jp;
const isMega=s=>!!Dex.items.get(s.item).megaStone;
const spid=s=>U(Dex.species.get(s.species).id);
const base=s=>Dex.species.get(s.species).baseSpecies;
const toSet=m=>({species:m.species,item:m.item,ability:m.ability||Dex.species.get(m.species).abilities[0],nature:m.nature,evs:m.evs,moves:m.moves,level:50});
const jpName=s=>s.jp||jpOf[Dex.species.get(s.species).id]||jpOf[Dex.species.get(base(s)).id]||null;
function makeRng(seed){ let x=seed>>>0||1; const r=()=>{ x=(x*1103515245+12345)%2147483648; return x/2147483648; };
  return {r,pick:a=>a[Math.floor(r()*a.length)],shuffle:a=>{ a=a.slice(); for(let i=a.length-1;i>0;i--){ const j=Math.floor(r()*(i+1)); [a[i],a[j]]=[a[j],a[i]]; } return a; }}; }
// 相手（記事がある206構築）の選出：記事の条件に当てはまれば その選出70%・基本選出20%・その他10%、当てはまらなければ 基本選出80%・その他20%
function oppSelect(t,ourJp,R){
  const mons=t.mons; const n=mons.length; const megaIdx=mons.map((m,i)=>isMega(m)?i:-1).filter(i=>i>=0);
  const info=SEL[t.rank];
  const other=()=>{ for(let k=0;k<200;k++){ const tr=R.shuffle([...Array(n).keys()]).slice(0,3); if(!megaIdx.length||tr.some(i=>megaIdx.includes(i))) return {tr,lead:null}; } return {tr:[0,1,2],lead:null}; };
  const build=e=>{ const ch=[];
    for(const slot of e.slots){ const av=slot.filter(i=>i<n&&!ch.includes(i)); if(av.length) ch.push(R.pick(av)); }
    while(ch.length<3){ const rest=[...Array(n).keys()].filter(i=>!ch.includes(i));
      const needMega=megaIdx.length&&!ch.some(i=>megaIdx.includes(i))&&ch.length===2;
      const pool=needMega?rest.filter(i=>megaIdx.includes(i)):rest; ch.push(R.pick(pool.length?pool:rest)); }
    return {tr:ch.slice(0,3),lead:(e.lead!=null&&ch.slice(0,3).includes(e.lead))?e.lead:null}; };
  let kind,sel;
  if(!info||!info.has_info||(!(info.base||[]).length&&!(info.conditional||[]).length)){ kind='情報なし'; sel=other(); }
  else {
    const matched=(info.conditional||[]).filter(c=>(c.opp_species||[]).some(s=>ourJp.includes(s)));
    const r=R.r(); const hasBase=(info.base||[]).length>0;
    if(matched.length&&r<0.7){ kind='条件'; sel=build(R.pick(matched)); }
    else if(hasBase&&((matched.length&&r<0.9)||(!matched.length&&r<0.8))){ kind='基本'; sel=build(R.pick(info.base)); }
    else { kind='その他'; sel=other(); }
    if(kind!=='条件') for(const pm of info.per_mon||[]){ const i=pm.mon; if(i==null||i>=n) continue;
      if((pm.bring_when_opp_has||[]).some(s=>ourJp.includes(s))&&!sel.tr.includes(i)){ const k=sel.tr.findIndex(x=>x!==sel.lead&&!megaIdx.includes(x)); if(k>=0) sel.tr[k]=i; }
      if((pm.avoid_when_opp_has||[]).some(s=>ourJp.includes(s))&&sel.tr.includes(i)){ const rest=[...Array(n).keys()].filter(x=>!sel.tr.includes(x)); if(rest.length){ sel.tr[sel.tr.indexOf(i)]=R.pick(rest); if(sel.lead===i) sel.lead=null; } } }
  }
  const lead=sel.lead!=null?sel.lead:R.pick(sel.tr);
  return {order:[lead,...sel.tr.filter(i=>i!==lead)],kind};
}
// こちらの6体（ours）から、must の番号を必ず入れて残りをランダムに2体。先発もランダム。相手は206構築からランダムに1つ
function gameLine(ours,must,g,R,iters,view){
  // view：相手に見せる6体（選出の判断と、相手のAIが知る種族の一覧に使う）。省略時は ours
  const V6=view||ours;
  const t=R.pick(T); const rest=R.shuffle([...Array(ours.length).keys()].filter(i=>i!==must)).slice(0,2);
  const tr=R.shuffle([must,...rest]); const ourJp=V6.map(jpName).filter(Boolean);
  const os=oppSelect(t,ourJp,R); const A=tr.map(i=>ours[i]), B=os.order.map(i=>toSet(t.mons[i]));
  const swap=g%2===1; const s6o=V6.map(spid).join(','), s6t=t.mons.map(spid).join(',');
  const bt=swap?newBattle(B,A,[g,1+(g%9973),1,1]):newBattle(A,B,[g,1+(g%9973),1,1]);
  return {line:`${stateOf(bt)}\t${swap?s6t:s6o}\t${swap?s6o:s6t}\t1\t${iters||2000}\t8\t${Math.floor(R.r()*1e9)}`,rank:t.rank,kind:os.kind[0],swap};
}
// 相手を指定して1試合：opp={mons,order,kind}（order は相手の出す3体、先頭が先発）
function gameLineVs(ours,must,g,R,opp,iters){
  const rest=R.shuffle([...Array(ours.length).keys()].filter(i=>i!==must)).slice(0,2);
  const tr=R.shuffle([must,...rest]); const A=tr.map(i=>ours[i]), B=opp.order.map(i=>toSet(opp.mons[i]));
  const swap=g%2===1; const s6o=ours.map(spid).join(','), s6t=opp.mons.map(spid).join(',');
  const bt=swap?newBattle(B,A,[g,1+(g%9973),1,1]):newBattle(A,B,[g,1+(g%9973),1,1]);
  return {line:`${stateOf(bt)}\t${swap?s6t:s6o}\t${swap?s6o:s6t}\t1\t${iters||2000}\t8\t${Math.floor(R.r()*1e9)}`,swap};
}
module.exports={gameLineVs,S,Dex,T,SEL,jpOf,isMega,spid,base,toSet,jpName,makeRng,oppSelect,gameLine};
