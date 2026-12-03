// 標準入力の各行「局面<TAB>side1の選択<TAB>side2の選択」に対し、起こりうる結果とその確率を出す
use poke_engine::engine::generate_instructions::generate_instructions_from_move_pair;
use poke_engine::engine::state::MoveChoice;
use poke_engine::state::State;
use std::io::{self, BufRead, Write};
fn main() {
    let stdin = io::stdin(); let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap(); let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 3 { writeln!(out, "ERR bad line").unwrap(); continue; }
        let (a, b, c) = (f[0].to_string(), f[1].to_string(), f[2].to_string());
        let r = std::panic::catch_unwind(move || {
            let mut st = State::deserialize(&a);
            let m1 = MoveChoice::from_string(&b, &st.side_one); let m2 = MoveChoice::from_string(&c, &st.side_two);
            if m1.is_none() || m2.is_none() { return format!("ERR choice {} {}", b, c); }
            let ins = generate_instructions_from_move_pair(&mut st, &m1.unwrap(), &m2.unwrap(), true);
            let mut parts = vec![];
            for i in ins.iter() { st.apply_instructions(&i.instruction_list); parts.push(format!("{}|{}", i.percentage, st.serialize())); st.reverse_instructions(&i.instruction_list); }
            parts.join("\t")
        });
        let line_out = match r { Ok(s) => s, Err(_) => "ERR panic".to_string() };
        writeln!(out, "{}", line_out).unwrap(); out.flush().unwrap();
    }
}
