// 3対3の対戦を、見えない情報を推定しながら同時手番の探索（poke-engine の MCTS）で打ち合う
// 使い方: pegame 型の候補ファイル < 入力
// 入力の各行: 初期局面 \t side1の6体(種族ID,カンマ区切り) \t side2の6体 \t 試合数 \t 1手の探索回数 \t 推定局面の数K \t 乱数の種
// 出力の各行: 各試合の勝敗(1=side1, -1=side2, 0=打ち切り)とターン数を "勝敗:ターン" でカンマ区切り
use poke_engine::engine::generate_instructions::generate_instructions_from_move_pair;
use poke_engine::engine::state::MoveChoice;
use poke_engine::mcts::perform_mcts;
use poke_engine::pokemon::PokemonName;
use poke_engine::engine::items::Items;
use poke_engine::state::{Pokemon, Side, State};
use poke_engine::choices::Choices;
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::time::Duration;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn below(&mut self, n: usize) -> usize { ((self.next() * n as f64) as usize).min(n.saturating_sub(1)) }
}
struct Cand { count: f64, p: Pokemon, moves: Vec<Choices>, item: Items }
// ある側から見た、相手の各枠の情報
#[derive(Clone)]
struct Knowledge { seen: [bool; 6], base: [String; 6], moves: [Vec<Choices>; 6] }

fn side_mut(st: &mut State, s: usize) -> &mut Side { if s == 0 { &mut st.side_one } else { &mut st.side_two } }
fn side_ref(st: &State, s: usize) -> &Side { if s == 0 { &st.side_one } else { &st.side_two } }

fn sample_cand<'a>(cs: &'a Vec<&'a Cand>, rng: &mut Rng) -> Option<&'a Cand> {
    let tot: f64 = cs.iter().map(|c| c.count).sum(); if cs.is_empty() || tot <= 0.0 { return None; }
    let mut x = rng.next() * tot; for c in cs { if x < c.count { return Some(c); } x -= c.count; } cs.last().copied()
}

// 探索する側 me から見た、もっともらしい局面を1つ作る（相手側の見えない型・選出を候補から選ぶ）
fn belief(st: &State, me: usize, kn: &Knowledge, opp6: &Vec<String>, cands: &HashMap<String, Vec<Cand>>, rng: &mut Rng) -> State {
    let mut b = st.clone(); let op = 1 - me;
    let mut used: Vec<String> = (0..6).filter(|&j| kn.seen[j]).map(|j| kn.base[j].clone()).collect();
    let mode = std::env::var("BELIEF_MODE").unwrap_or_default();
    for j in 0..6 {
        let tp = side_ref(st, op).pokemon.pkmn[j].clone();
        if tp.id == PokemonName::NONE { continue; }
        if (mode == "seen_exact" && kn.seen[j]) || (mode == "unseen_exact" && !kn.seen[j]) { continue; }
        let key = if kn.seen[j] { kn.base[j].clone() } else {
            let rest: Vec<&String> = opp6.iter().filter(|s| !used.contains(s)).collect();
            if rest.is_empty() { kn.base[j].clone() } else { let k = rest[rng.below(rest.len())].clone(); used.push(k.clone()); k }
        };
        let Some(list) = cands.get(&key) else { continue };
        let ok: Vec<&Cand> = list.iter().filter(|c| kn.moves[j].iter().all(|m| c.moves.contains(m))
            && (!tp.mega_evolved || !kn.seen[j] || c.item == tp.item)).collect();
        let Some(c) = sample_cand(&ok, rng) else { continue };
        let mut p = c.p.clone();
        if kn.seen[j] {
            p.hp = if tp.hp <= 0 { 0 } else { (((tp.hp as f32 / tp.maxhp as f32) * p.maxhp as f32).round() as i16).max(1) };
            p.status = tp.status; p.rest_turns = tp.rest_turns; p.sleep_turns = tp.sleep_turns;
            if tp.item == Items::NONE { p.item = Items::NONE; }
            if tp.mega_evolved {
                if let Some(md) = p.id.mega_evolve_target(p.item) {
                    p.id = md.id; let s = p.calculate_stats_from_base_stats();
                    p.attack = s.1; p.defense = s.2; p.special_attack = s.3; p.special_defense = s.4; p.speed = s.5;
                    p.ability = md.ability; p.base_ability = md.ability; p.mega_evolved = true;
                }
            } else if p.id != tp.id { p.id = tp.id; }
            p.types = tp.types;
            // 見えている技のPPと使用不可の状態は本物に合わせる
            for mi in 0..4 { let m = &tp.moves; let tm = match mi {0=>&m.m0,1=>&m.m1,2=>&m.m2,_=>&m.m3};
                let pm = match mi {0=>&mut p.moves.m0,1=>&mut p.moves.m1,2=>&mut p.moves.m2,_=>&mut p.moves.m3};
                if pm.id == tm.id { pm.pp = tm.pp; pm.disabled = tm.disabled; } }
        }
        side_mut(&mut b, op).pokemon.pkmn[j] = p;
    }
    b
}

fn key_of(c: &MoveChoice) -> String { format!("{:?}", c) }

// 選択肢ごとに（訪問回数の割合の合計, 評価の合計×訪問, 訪問）を集める。局面の調査（PE_POS）でも使う
fn search_votes(st: &State, me: usize, kn: &Knowledge, opp6: &Vec<String>, cands: &HashMap<String, Vec<Cand>>, iters: u32, k: usize, rng: &mut Rng) -> HashMap<String, (f64, f64, f64)> {
    let mut votes: HashMap<String, (f64, f64, f64)> = HashMap::new();
    let kk = if k == 0 { 1 } else { k };
    for _ in 0..kk {
        let mut b = if k == 0 { st.clone() } else { belief(st, me, kn, opp6, cands, rng) };
        let (o1, o2) = b.root_get_all_options();
        let r = perform_mcts(&mut b, o1, o2, Duration::from_millis(0), (iters / kk as u32).max(50));
        let side = if me == 0 { &r.s1 } else { &r.s2 };
        let tot: f64 = side.iter().map(|x| x.visits as f64).sum::<f64>().max(1.0);
        for x in side { let e = votes.entry(key_of(&x.move_choice)).or_insert((0.0, 0.0, 0.0)); e.0 += x.visits as f64 / tot; e.1 += x.total_score as f64; e.2 += x.visits as f64; }
    }
    votes
}
fn decide(st: &State, me: usize, kn: &Knowledge, opp6: &Vec<String>, cands: &HashMap<String, Vec<Cand>>, iters: u32, k: usize, rng: &mut Rng, mix: u8) -> MoveChoice {
    let (t1, t2) = st.root_get_all_options(); let mine = if me == 0 { t1 } else { t2 };
    if mine.len() == 1 { return mine[0]; }
    // k=0 は比較用：相手の型を全部知っている（推定しない）
    let votes: HashMap<String, f64> = search_votes(st, me, kn, opp6, cands, iters, k, rng).into_iter().map(|(a, v)| (a, v.0)).collect();
    // mix=1：訪問回数の割合に比例して選ぶ（同時手番の読み合いで、毎回同じ手を出して読まれるのを避ける）
    if mix == 1 { let tot: f64 = mine.iter().map(|c| *votes.get(&key_of(c)).unwrap_or(&0.0)).sum();
        if tot > 0.0 { let mut x = rng.next() * tot; for c in &mine { let v = *votes.get(&key_of(c)).unwrap_or(&0.0); if x < v { return *c; } x -= v; } } }
    let mut best = mine[0]; let mut bv = -1.0;
    for c in &mine { let v = *votes.get(&key_of(c)).unwrap_or(&0.0); if v > bv { bv = v; best = *c; } }
    best
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 型の候補。2つ目のファイル（あれば）は、行の8番目の欄で指定した側だけが使う（型バレの再現）
    let load = |path: &str| { let mut cands: HashMap<String, Vec<Cand>> = HashMap::new();
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let f: Vec<&str> = line.split('\t').collect(); if f.len() < 3 { continue; }
            let p = Pokemon::deserialize(f[2]);
            let moves = vec![p.moves.m0.id, p.moves.m1.id, p.moves.m2.id, p.moves.m3.id];
            let item = p.item;
            cands.entry(f[0].to_string()).or_default().push(Cand { count: f[1].parse().unwrap(), p, moves, item });
        }
        cands };
    let cands = load(&args[1]);
    let cands2 = if args.len() > 2 { load(&args[2]) } else { HashMap::new() };
    let stdin = io::stdin(); let mut out = io::BufWriter::new(io::stdout());
    // PE_POS=1：入力の各行は「局面の保存行（PE_DUMP の形）\t探索回数\t世界の数\t種」。選択肢ごとに キー:割合:平均評価 を出す
    if std::env::var("PE_POS").is_ok() {
        let pr: u8 = std::env::var("PE_PRUNE").unwrap_or("0".into()).split('/').next().unwrap().parse().unwrap();
        let cc: f32 = std::env::var("PE_C").unwrap_or("0.7".into()).split('/').next().unwrap().parse().unwrap();
        poke_engine::engine::state::PRUNE.store(pr, std::sync::atomic::Ordering::Relaxed);
        poke_engine::mcts::UCB_C.store(cc.to_bits(), std::sync::atomic::Ordering::Relaxed);
        for line in stdin.lock().lines() {
            let line = line.unwrap(); let f: Vec<&str> = line.split('\t').collect();
            let me: usize = f[0].parse().unwrap(); let st = State::deserialize(f[1]);
            let opp6: Vec<String> = f[2].split(',').map(|x| x.to_string()).collect();
            let seen: [bool; 6] = std::array::from_fn(|j| f[3].as_bytes().get(j) == Some(&b'1'));
            let base: [String; 6] = { let v: Vec<&str> = f[4].split(',').collect(); std::array::from_fn(|j| v.get(j).unwrap_or(&"NONE").to_string()) };
            let mvs: [Vec<Choices>; 6] = { let v: Vec<&str> = f[5].split('|').collect(); std::array::from_fn(|j| v.get(j).map(|x| x.split(';').filter(|y| !y.is_empty()).map(|y| y.parse::<Choices>().unwrap()).collect()).unwrap_or_default()) };
            let kn = Knowledge { seen, base, moves: mvs };
            let it: u32 = f[6].parse().unwrap(); let k: usize = f[7].parse().unwrap(); let mut rng = Rng(f[8].parse::<u64>().unwrap().wrapping_mul(2654435761).wrapping_add(7));
            let (t1, t2) = st.root_get_all_options(); let mine = if me == 0 { t1 } else { t2 };
            let v = search_votes(&st, me, &kn, &opp6, &cands, it, k, &mut rng);
            let parts: Vec<String> = mine.iter().map(|c| { let x = v.get(&key_of(c)).cloned().unwrap_or((0.0, 0.0, 0.0)); format!("{}:{:.4}:{:.4}", key_of(c), x.0 / k.max(1) as f64, if x.2 > 0.0 { x.1 / x.2 } else { -1.0 }) }).collect();
            writeln!(out, "{}", parts.join(" ")).unwrap(); out.flush().unwrap();
        }
        return;
    }
    // PE_DUMP=ファイル：自分で選ぶ番（強制交代でない）の局面を、PE_POS で読み直せる形で書き出す
    let mut dump = std::env::var("PE_DUMP").ok().map(|p| io::BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(format!("{}.{}", p, std::process::id())).unwrap()));
    // PE_EVAL="a/b"：1側・2側の評価式（0=元、1=学習・差、2=学習・勝率）。PE_REC=ファイル：局面と勝敗を書き出す
    let ev: Vec<u8> = std::env::var("PE_EVAL").unwrap_or("0/0".into()).split('/').map(|x| x.parse().unwrap()).collect();
    let emode = [ev[0], *ev.get(1).unwrap_or(&ev[0])];
    let mut rec = std::env::var("PE_REC").ok().map(|p| io::BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(format!("{}.{}", p, std::process::id())).unwrap()));
    let mut gid: u64 = (std::process::id() as u64) << 32;
    let plog = std::env::var("PE_LOG").is_ok();
    // PE_PRUNE="a/b"：1側・2側が、失敗が確定している変化技を選択肢から外すか（探索の中の両者に効く）
    let pv: Vec<u8> = std::env::var("PE_PRUNE").unwrap_or("0/0".into()).split('/').map(|x| x.parse().unwrap()).collect();
    let prune = [pv[0], *pv.get(1).unwrap_or(&pv[0])];
    // PE_C="a/b"：UCB1 の定数（既定 0.7。2026-11-22 に 1.4142 から変更：世界8・c0.7 が世界4・c1.41 に2000試合で0.536±0.011）。PE_MIX="a/b"：最後の手の選び方（0=いちばん多く調べた手、1=調べた割合で抽選）
    let cv: Vec<f32> = std::env::var("PE_C").unwrap_or("0.7/0.7".into()).split('/').map(|x| x.parse().unwrap()).collect();
    let ucbc = [cv[0], *cv.get(1).unwrap_or(&cv[0])];
    let mv: Vec<u8> = std::env::var("PE_MIX").unwrap_or("0/0".into()).split('/').map(|x| x.parse().unwrap()).collect();
    let mixs = [mv[0], *mv.get(1).unwrap_or(&mv[0])];
    // 失敗が確定している技を実際に選んだ回数（側ごと）と、技を選んだ回数
    let mut useless = [0u64; 2]; let mut nmove = [0u64; 2]; let mut uid: HashMap<String, u64> = HashMap::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap(); let f: Vec<String> = line.split('\t').map(|x| x.to_string()).collect();
        let s6: [Vec<String>; 2] = [f[1].split(',').map(|x| x.to_string()).collect(), f[2].split(',').map(|x| x.to_string()).collect()];
        let n: usize = f[3].parse().unwrap(); let it: Vec<u32> = f[4].split('/').map(|x| x.parse().unwrap()).collect(); let iters = [it[0], *it.get(1).unwrap_or(&it[0])]; let kv: Vec<usize> = f[5].split('/').map(|x| x.parse().unwrap()).collect(); let ks = [kv[0], *kv.get(1).unwrap_or(&kv[0])];
        let mut rng = Rng(f[6].parse::<u64>().unwrap().wrapping_mul(2654435761).wrapping_add(12345));
        let alt: Option<usize> = f.get(7).and_then(|x| x.parse().ok()); let cs: [&HashMap<String, Vec<Cand>>; 2] = [if alt == Some(0) { &cands2 } else { &cands }, if alt == Some(1) { &cands2 } else { &cands }];
        let mut res = vec![];
        for _ in 0..n {
            let mut st = State::deserialize(&f[0]);
            // 各側が相手について知っていること
            let mut kn: Vec<Knowledge> = (0..2).map(|me| { let op = 1 - me; let sd = side_ref(&st, op);
                let base: [String; 6] = std::array::from_fn(|j| format!("{:?}", sd.pokemon.pkmn[j].id));
                let mut seen = [false; 6]; seen[sd.active_index as usize] = true;
                Knowledge { seen, base, moves: Default::default() } }).collect();
            let mut turns = 0; let mut steps = 0; let mut traj: Vec<Vec<f32>> = vec![];
            while st.battle_is_over() == 0.0 && steps < 300 {
                steps += 1;
                // 探索回数0はランダムに選ぶ（比較用）
                let rnd = |st: &State, me: usize, rng: &mut Rng| { let (a, b) = st.root_get_all_options(); let o = if me == 0 { a } else { b }; o[rng.below(o.len())] };
                if rec.is_some() && !(st.side_one.force_switch || st.side_two.force_switch) { { let mut f = poke_engine::engine::evaluate::features(&st).to_vec(); f.push(poke_engine::engine::evaluate::evaluate_orig(&st)); traj.push(f); } }
                poke_engine::engine::evaluate::EVAL_MODE.store(emode[0], std::sync::atomic::Ordering::Relaxed);
                if let Some(w) = dump.as_mut() { if !(st.side_one.force_switch || st.side_two.force_switch) && rng.next() < 0.25 { for me in 0..2usize {
                    let k = &kn[me]; let seen: String = k.seen.iter().map(|&b| if b { '1' } else { '0' }).collect();
                    let mv: Vec<String> = k.moves.iter().map(|v| v.iter().map(|c| format!("{:?}", c)).collect::<Vec<_>>().join(";")).collect();
                    writeln!(w, "{}\t{}\t{}\t{}\t{}\t{}", me, st.serialize(), s6[1 - me].join(","), seen, k.base.join(","), mv.join("|")).unwrap(); } w.flush().unwrap(); } }
                poke_engine::engine::state::PRUNE.store(prune[0], std::sync::atomic::Ordering::Relaxed);
                poke_engine::mcts::UCB_C.store(ucbc[0].to_bits(), std::sync::atomic::Ordering::Relaxed);
                let c1 = if iters[0] == 0 { rnd(&st, 0, &mut rng) } else { decide(&st, 0, &kn[0], &s6[1], cs[0], iters[0], ks[0], &mut rng, mixs[0]) };
                poke_engine::engine::evaluate::EVAL_MODE.store(emode[1], std::sync::atomic::Ordering::Relaxed);
                poke_engine::engine::state::PRUNE.store(prune[1], std::sync::atomic::Ordering::Relaxed);
                poke_engine::mcts::UCB_C.store(ucbc[1].to_bits(), std::sync::atomic::Ordering::Relaxed);
                let c2 = if iters[1] == 0 { rnd(&st, 1, &mut rng) } else { decide(&st, 1, &kn[1], &s6[0], cs[1], iters[1], ks[1], &mut rng, mixs[1]) };
                for (s, c) in [(0usize, c1), (1usize, c2)] { if let MoveChoice::Move(i) = c { nmove[s] += 1;
                    if poke_engine::engine::state::move_is_useless(side_ref(&st, s), side_ref(&st, 1 - s), i) { useless[s] += 1;
                        let sd = side_ref(&st, s); let p = &sd.pokemon.pkmn[sd.active_index as usize]; *uid.entry(format!("{}:{:?}", s, p.moves[&i].id)).or_insert(0) += 1; } } }
                // 使った技を相手に知らせる
                for (s, c) in [(0usize, c1), (1usize, c2)] {
                    let sd = side_ref(&st, s); let a = sd.active_index as usize; let p = &sd.pokemon.pkmn[a];
                    let mi = match c { MoveChoice::Move(i) | MoveChoice::MoveMega(i) => Some(i as usize), _ => None };
                    if let Some(i) = mi { let id = match i {0=>p.moves.m0.id,1=>p.moves.m1.id,2=>p.moves.m2.id,_=>p.moves.m3.id};
                        let m = &mut kn[1 - s].moves[a]; if !m.contains(&id) { m.push(id); } }
                }
                if plog { let d = |s: usize, c: &MoveChoice| -> String { let sd = side_ref(&st, s); let p = &sd.pokemon.pkmn[sd.active_index as usize];
                        let mv = |i: usize| format!("{:?}", match i {0=>p.moves.m0.id,1=>p.moves.m1.id,2=>p.moves.m2.id,_=>p.moves.m3.id});
                        match c { MoveChoice::Move(i) => mv(*i as usize), MoveChoice::MoveMega(i) => format!("MEGA+{}", mv(*i as usize)), MoveChoice::MoveTera(i) => format!("TERA+{}", mv(*i as usize)),
                            MoveChoice::Switch(i) => format!("SWITCH>{:?}", sd.pokemon.pkmn[*i as usize].id), _ => "-".into() } };
                    let hp = |s: usize| { let sd = side_ref(&st, s); let p = &sd.pokemon.pkmn[sd.active_index as usize]; format!("{:?} {}%", p.id, (100 * p.hp.max(0)) / p.maxhp.max(1)) };
                    eprintln!("T{} | {} : {} | {} : {}", turns + 1, hp(0), d(0, &c1), hp(1), d(1, &c2)); }
                let forced = st.side_one.force_switch || st.side_two.force_switch || st.side_one.get_active_immutable().hp == 0 || st.side_two.get_active_immutable().hp == 0;
                let ins = generate_instructions_from_move_pair(&mut st, &c1, &c2, true);
                let total: f32 = ins.iter().map(|i| i.percentage).sum();
                let mut x = rng.next() as f32 * total; let mut ch = ins.len() - 1;
                for (j, i) in ins.iter().enumerate() { if x < i.percentage { ch = j; break; } x -= i.percentage; }
                st.apply_instructions(&ins[ch].instruction_list);
                if !forced { turns += 1; }
                for me in 0..2 { let a = side_ref(&st, 1 - me).active_index as usize; kn[me].seen[a] = true; }
            }
            if let Some(w) = rec.as_mut() { let o = st.battle_is_over(); if o != 0.0 { gid += 1;
                for f in &traj { let v: Vec<String> = f.iter().map(|x| format!("{}", x)).collect(); writeln!(w, "{}\t{}\t{}", gid, if o > 0.0 { 1 } else { 0 }, v.join(",")).unwrap(); } w.flush().unwrap(); } }
            if plog { eprintln!("== 結果 {}（{}ターン）", st.battle_is_over(), turns); }
            res.push(format!("{}:{}", st.battle_is_over(), turns));
        }
        writeln!(out, "{}", res.join(",")).unwrap(); out.flush().unwrap();
    }
    if std::env::var("PE_DIAG").is_ok() { eprintln!("USELESS {} {} MOVES {} {}", useless[0], useless[1], nmove[0], nmove[1]); for (k, v) in &uid { eprintln!("UID {} {}", k, v); } }
}
