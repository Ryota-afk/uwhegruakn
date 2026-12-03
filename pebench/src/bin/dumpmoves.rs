// 技データをJSON風に出す（Showdownのチャンピオンズ版と照合するため）: 標準入力に技名（大文字）を1行ずつ
use poke_engine::choices::{Choices, MOVES};
use std::io::{self, BufRead};
use std::str::FromStr;
fn main() {
    for line in io::stdin().lock().lines() {
        let n = line.unwrap(); let n = n.trim(); if n.is_empty() { continue; }
        match Choices::from_str(n) {
            Ok(c) => match MOVES.get(&c) {
                Some(m) => {
                    let f = &m.flags;
                    let sec: Vec<String> = m.secondaries.as_ref().map(|v| v.iter().map(|s| format!("{}:{:?}:{:?}", s.chance, s.target, s.effect)).collect()).unwrap_or_default();
                    println!("{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{}",
                        n, m.base_power, m.accuracy, m.priority, m.move_type, m.category,
                        f.contact as u8, f.punch as u8, f.bite as u8, f.slicing as u8, f.sound as u8, f.pulse as u8, f.bullet as u8,
                        m.drain, m.recoil, m.heal.as_ref().map(|h| h.amount), m.boost.as_ref().map(|b| (format!("{:?}",b.target), b.boosts.attack, b.boosts.defense, b.boosts.special_attack, b.boosts.special_defense, b.boosts.speed)), m.status.as_ref().map(|s| s.status), sec.join("|"));
                }
                None => println!("{}\tNOMOVE", n),
            },
            Err(_) => println!("{}\tPARSEFAIL", n),
        }
    }
}
