// Showdownの対戦状態 → poke-engine の局面文字列（対戦開始直後の局面だけを対象）
const U=s=>String(s||'').replace(/[^A-Za-z0-9]/g,'').toUpperCase()||'NONE';
// 並び：active_index, side_conditions, volatiles, volatile_durations, substitute_health, 能力ランク7つ(攻,防,特攻,特防,素早,命中,回避), wish2つ, future_sight2つ, force_switch, saved_move, baton, shed_tail, force_trapped, last_used_move, slow_uturn
function sideRest(s){ const bo=s.active[0]?s.active[0].boosts:{atk:0,def:0,spa:0,spd:0,spe:0,accuracy:0,evasion:0};
  return ['0','0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0','','0;0;0;0;0;0','0',bo.atk,bo.def,bo.spa,bo.spd,bo.spe,bo.accuracy,bo.evasion,'0','0','0','0','false','NONE','false','false','false',lastMove(s),'false']; }
function lastMove(s){ const p=s.active[0]; if(!p||!p.activeMoveActions) return 'switch:0'; const i=p.moveSlots.findIndex(m=>p.lastMove&&m.id===p.lastMove.id); return i>=0?`move:${i}`:'move:none'; }
const WMAP={sunnyday:'SUN',raindance:'RAIN',sandstorm:'SAND',snowscape:'SNOW',snow:'SNOW',hail:'HAIL',desolateland:'HARSHSUN',primordialsea:'HEAVYRAIN'};
function pkmn(p){
  const t=p.species.types, st=p.storedStats, sp=p.set.evs;
  const types=[U(t[0]),U(t[1]||'Typeless')];
  const mv=[0,1,2,3].map(i=>{const m=p.moveSlots[i]; return m?`${U(m.id)};false;${m.pp}`:'NONE;true;0';});
  return [U(p.species.id),p.level,...types,...types,p.hp,p.maxhp,U(p.ability),U(p.baseAbility),U(p.item),U(p.set.nature),
    [sp.hp,sp.atk,sp.def,sp.spa,sp.spd,sp.spe].join(';'),st.atk,st.def,st.spa,st.spd,st.spe,'NONE',0,0,p.species.weightkg,...mv,p.species.isMega?'true':'false','false',types[0]].join(',');
}
function side(s){ const ps=s.pokemon.map(pkmn); // 選ばれなかった枠は NONE（倒れた数に数えられないように）
  const EMPTY='NONE,50,TYPELESS,TYPELESS,TYPELESS,TYPELESS,0,1,NONE,NONE,NONE,SERIOUS,0;0;0;0;0;0,1,1,1,1,1,NONE,0,0,1,NONE;true;0,NONE;true;0,NONE;true;0,NONE;true;0,false,false,TYPELESS';
  while(ps.length<6) ps.push(EMPTY); return [...ps,...sideRest(s)].join('='); }
function stateOf(b){ const f=b.field; const w=WMAP[f.weather]; const t=f.terrain?U(f.terrain):'NONE';
  const wd=w?(f.weatherState.duration||-1):-1, td=f.terrain?(f.terrainState.duration||5):0;
  return `${side(b.p1)}/${side(b.p2)}/${w||'NONE'};${w?wd:-1}/${t};${td}/false;0/false`; }
module.exports={stateOf,U,pkmn};
