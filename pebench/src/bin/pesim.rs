// 数ターン続けた結果の分布を、決まった方針で N 回サンプリングする
// 入力の各行：局面 \t side1の技番号列(例 0,2,1) \t side2の技番号列 \t 回数 \t 乱数の種
use poke_engine::engine::generate_instructions::generate_instructions_from_move_pair;
use poke_engine::engine::state::MoveChoice;
use poke_engine::state::State;
use std::io::{self, BufRead, Write};
struct Rng(u64);
impl Rng { fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }
fn pick(opts: &Vec<MoveChoice>, k: usize) -> MoveChoice {
    // 10〜13は「k-10 番目の技をメガシンカせずに使う」
    if k >= 10 {
        for o in opts { if let MoveChoice::Move(i) = o { if *i as usize == k - 10 { return *o; } } }
        for o in opts { if let MoveChoice::Move(_) = o { return *o; } }
        return opts[0];
    }
    // 4以上は「元の並びで k-4 番目のポケモンに交代」。できなければ交代できる先頭、それもなければ技の先頭
    if k >= 4 {
        for o in opts { if let MoveChoice::Switch(i) = o { if *i as usize == k - 4 { return *o; } } }
        // 指定先がすでに場にいる等で選べないときは、Showdown側の照合スクリプトと同じく「交代できる先頭」に替える
        for o in opts { if let MoveChoice::Switch(_) = o { return *o; } }
        for o in opts { if let MoveChoice::MoveMega(_) = o { return *o; } }
        for o in opts { if let MoveChoice::Move(_) = o { return *o; } }
        return opts[0];
    }
    for o in opts { if let MoveChoice::MoveMega(i) = o { if *i as usize == k { return *o; } } }
    for o in opts { if let MoveChoice::Move(i) = o { if *i as usize == k { return *o; } } }
    for o in opts { if let MoveChoice::MoveMega(_) = o { return *o; } }
    for o in opts { if let MoveChoice::Move(_) = o { return *o; } }
    opts[0]
}
fn main() {
    let stdin = io::stdin(); let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap(); let f: Vec<String> = line.split('\t').map(|x| x.to_string()).collect();
        let r = std::panic::catch_unwind(move || {
            if f[1] == "R" {
                // 両者ランダムの方針で決着まで打ち、勝敗だけ返す
                let n: usize = f[3].parse().unwrap(); let mut rng = Rng(f[4].parse::<u64>().unwrap() * 2654435761 + 1);
                let mut res = vec![];
                for _ in 0..n {
                    let mut st = State::deserialize(&f[0]); let mut g = 0;
                    while st.battle_is_over() == 0.0 && g < 200 {
                        g += 1;
                        let (o1, o2) = st.get_all_options();
                        let c1 = if o1.is_empty() { MoveChoice::None } else { o1[(rng.next() * o1.len() as f64) as usize % o1.len()] };
                        let c2 = if o2.is_empty() { MoveChoice::None } else { o2[(rng.next() * o2.len() as f64) as usize % o2.len()] };
                        let ins = generate_instructions_from_move_pair(&mut st, &c1, &c2, true);
                        let total: f32 = ins.iter().map(|i| i.percentage).sum();
                        let mut x = rng.next() as f32 * total; let mut chosen = ins.len() - 1;
                        for (j, i) in ins.iter().enumerate() { if x < i.percentage { chosen = j; break; } x -= i.percentage; }
                        st.apply_instructions(&ins[chosen].instruction_list);
                    }
                    res.push(format!("{}", st.battle_is_over()));
                }
                return res.join(",");
            }
            let p1: Vec<usize> = f[1].split(',').map(|x| x.parse().unwrap()).collect();
            let p2: Vec<usize> = f[2].split(',').map(|x| x.parse().unwrap()).collect();
            let n: usize = f[3].parse().unwrap(); let mut rng = Rng(f[4].parse::<u64>().unwrap() * 2654435761 + 1);
            let mut res = vec![];
            for _ in 0..n {
                let mut st = State::deserialize(&f[0]);
                let mut turn = 0; let mut guard = 0;
                while turn < p1.len() && st.battle_is_over() == 0.0 && guard < 40 {
                    guard += 1;
                    let (o1, o2) = st.get_all_options();
                    let forced = st.side_one.force_switch || st.side_two.force_switch
                        || st.side_one.get_active_immutable().hp == 0 || st.side_two.get_active_immutable().hp == 0;
                    let c1 = if forced { o1[0] } else { pick(&o1, p1[turn]) };
                    let c2 = if forced { o2[0] } else { pick(&o2, p2[turn]) };
                    let ins = generate_instructions_from_move_pair(&mut st, &c1, &c2, true);
                    let total: f32 = ins.iter().map(|i| i.percentage).sum();
                    let mut x = rng.next() as f32 * total; let mut chosen = ins.len() - 1;
                    for (j, i) in ins.iter().enumerate() { if x < i.percentage { chosen = j; break; } x -= i.percentage; }
                    if std::env::var("PE_TRACE").is_ok() { eprintln!("T{} {:?} {:?} => {:?}", turn, c1, c2, ins[chosen].instruction_list); }
                    st.apply_instructions(&ins[chosen].instruction_list);
                    if !forced { turn += 1; }
                }
                res.push(st.serialize());
            }
            res.join("\t")
        });
        writeln!(out, "{}", match r { Ok(s) => s, Err(_) => "ERR panic".to_string() }).unwrap(); out.flush().unwrap();
    }
}
