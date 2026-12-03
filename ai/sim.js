// 共通：Showdown（champions）での3対3対戦の土台。メガ特性の書き換えはプロトタイプに入れる（状態の複製で消えないように）
// SD_OLD=1 のときだけ旧版（npm 0.11.11、Reg M-C 形式が無いので M-B 形式＋メガ特性の書き足し）。ふだんは GitHub 最新版（2026-11-20 の f1040ec）で Reg M-C 形式
// SD_MC=1 で M-C（2026-11-20 の f1040ec）。ふだんは M-D（2026-12-02 の 0f3a631）
const OLD=!!process.env.SD_OLD; const MC=!!process.env.SD_MC;
const FORMAT=process.env.SD_FORMAT||(OLD?'gen9championsbssregmb':MC?'gen9championsbssregmc':'gen9championsbssregmd');
const PSROOT=process.env.PSROOT||(OLD?'/home/claude/work/psnpm/node_modules/pokemon-showdown':MC?'/home/claude/work/psnew':'/home/claude/work/psmd');
const PS=require(PSROOT); const {Battle,Teams}=PS;
const BA=require(PSROOT+'/dist/sim/battle-actions').BattleActions;
// メガルカリオZの特性「はどうのぼうご」（接触技で受けるダメージを半減。GameWithで確認）はShowdownに無いので足す
if(OLD){ const dx=PS.Dex.forFormat(FORMAT); const A=dx.data.Abilities;
  if(!A.auraguard) A.auraguard={name:'Aura Guard',num:9001,rating:3,flags:{breakable:1},
    onSourceModifyDamage(damage,source,target,move){ if(move.flags&&move.flags.contact) return this.chainModify(0.5); }}; }
const FIX=OLD?{golisopodmega:'toughclaws',garchompmegaz:'levitate',lucariomegaz:'auraguard'}:{};
const orig=BA.prototype.runMegaEvo;
BA.prototype.runMegaEvo=function(p){ const r=orig.call(this,p); const f=FIX[p.species.id]; if(r&&f){ p.setAbility(f,null,null,true); p.baseAbility=f; } return r; };
function mk(s){return {name:s.species,species:s.species,item:s.item||'',ability:s.ability,moves:s.moves,nature:s.nature,evs:s.evs,ivs:{hp:31,atk:31,def:31,spa:31,spd:31,spe:31},level:50,gender:s.gender||'M'};}
function legal(b,sid){
  const side=b[sid]; const r=side.activeRequest; if(!r||r.wait||side.isChoiceDone&&side.isChoiceDone()) return [];
  if(r.teamPreview) return ['team 123'];
  const sw=[]; side.pokemon.forEach((p,i)=>{ if(i>0 && !p.fainted) sw.push(`switch ${i+1}`); });
  if(r.forceSwitch) return r.forceSwitch[0]? sw : [];
  const a=r.active[0]; const out=[];
  a.moves.forEach((m,i)=>{ if(!m.disabled){ out.push(`move ${i+1}`); if(a.canMegaEvo) out.push(`move ${i+1} mega`);} });
  if(!a.trapped) out.push(...sw);
  return out.length?out:['default'];
}
function newBattle(t1,t2,seed){ const b=new Battle({formatid:FORMAT,seed}); b.setPlayer('p1',{team:Teams.pack(t1.map(mk))}); b.setPlayer('p2',{team:Teams.pack(t2.map(mk))}); b.choose('p1','team 123'); b.choose('p2','team 123'); return b; }
function act(b,sid,c){ if(!b.choose(sid,c)) b.choose(sid,"default"); if(b.log.length>200){ b.log.length=0; b.sentLogPos=0; } }
// Showdownの乱数の種：[n,1,2,3] のように連番にすると、続く200回ほどの結果が互いに似てしまう（確認済み：同じ局面で200回ずつの塊ごとに倒れる確率が0.56〜0.84とばらついた）。
// 連番の n をかき混ぜて4つの16ビットの数にする
function mixSeed(n){ let x=(BigInt(n)+0x9E3779B97F4A7C15n)&0xFFFFFFFFFFFFFFFFn; x=((x^(x>>30n))*0xBF58476D1CE4E5B9n)&0xFFFFFFFFFFFFFFFFn; x=((x^(x>>27n))*0x94D049BB133111EBn)&0xFFFFFFFFFFFFFFFFn; x=x^(x>>31n);
  return [Number(x&0xFFFFn),Number((x>>16n)&0xFFFFn),Number((x>>32n)&0xFFFFn),Number((x>>48n)&0xFFFFn)]; }
module.exports={PSROOT,FORMAT,OLD,Battle,Teams,legal,newBattle,act,mk,mixSeed};
