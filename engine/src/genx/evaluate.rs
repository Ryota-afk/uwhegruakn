use super::abilities::Abilities;
use super::items::Items;
use super::state::PokemonVolatileStatus;
use crate::choices::MoveCategory;
use crate::state::{Pokemon, PokemonStatus, Side, State};

const POKEMON_ALIVE: f32 = 30.0;
const POKEMON_HP: f32 = 100.0;
const USED_TERA: f32 = -75.0;

const POKEMON_ATTACK_BOOST: f32 = 30.0;
const POKEMON_DEFENSE_BOOST: f32 = 15.0;
const POKEMON_SPECIAL_ATTACK_BOOST: f32 = 30.0;
const POKEMON_SPECIAL_DEFENSE_BOOST: f32 = 15.0;
const POKEMON_SPEED_BOOST: f32 = 30.0;

const POKEMON_BOOST_MULTIPLIER_6: f32 = 3.3;
const POKEMON_BOOST_MULTIPLIER_5: f32 = 3.15;
const POKEMON_BOOST_MULTIPLIER_4: f32 = 3.0;
const POKEMON_BOOST_MULTIPLIER_3: f32 = 2.5;
const POKEMON_BOOST_MULTIPLIER_2: f32 = 2.0;
const POKEMON_BOOST_MULTIPLIER_1: f32 = 1.0;
const POKEMON_BOOST_MULTIPLIER_0: f32 = 0.0;
const POKEMON_BOOST_MULTIPLIER_NEG_1: f32 = -1.0;
const POKEMON_BOOST_MULTIPLIER_NEG_2: f32 = -2.0;
const POKEMON_BOOST_MULTIPLIER_NEG_3: f32 = -2.5;
const POKEMON_BOOST_MULTIPLIER_NEG_4: f32 = -3.0;
const POKEMON_BOOST_MULTIPLIER_NEG_5: f32 = -3.15;
const POKEMON_BOOST_MULTIPLIER_NEG_6: f32 = -3.3;

const POKEMON_FROZEN: f32 = -40.0;
const POKEMON_ASLEEP: f32 = -25.0;
const POKEMON_PARALYZED: f32 = -25.0;
const POKEMON_TOXIC: f32 = -30.0;
const POKEMON_POISONED: f32 = -10.0;
const POKEMON_BURNED: f32 = -25.0;

const LEECH_SEED: f32 = -30.0;
const SUBSTITUTE: f32 = 40.0;
const CONFUSION: f32 = -20.0;

const REFLECT: f32 = 20.0;
const LIGHT_SCREEN: f32 = 20.0;
const AURORA_VEIL: f32 = 40.0;
const SAFE_GUARD: f32 = 5.0;
const TAILWIND: f32 = 7.0;
const HEALING_WISH: f32 = 30.0;

const STEALTH_ROCK: f32 = -10.0;
const SPIKES: f32 = -7.0;
const TOXIC_SPIKES: f32 = -7.0;
const STICKY_WEB: f32 = -25.0;

fn evaluate_poison(pokemon: &Pokemon, base_score: f32) -> f32 {
    match pokemon.ability {
        Abilities::POISONHEAL => 15.0,
        Abilities::GUTS
        | Abilities::MARVELSCALE
        | Abilities::QUICKFEET
        | Abilities::TOXICBOOST
        | Abilities::MAGICGUARD => 10.0,
        _ => base_score,
    }
}

fn evaluate_burned(pokemon: &Pokemon) -> f32 {
    // burn is not as punishing in certain situations

    // guts, marvel scale, quick feet will result in a positive evaluation
    match pokemon.ability {
        Abilities::GUTS | Abilities::MARVELSCALE | Abilities::QUICKFEET => {
            return -2.0 * POKEMON_BURNED
        }
        _ => {}
    }

    let mut multiplier = 0.0;
    for mv in pokemon.moves.into_iter() {
        if mv.choice.category == MoveCategory::Physical {
            multiplier += 1.0;
        }
    }

    // don't make burn as punishing for special attackers
    if pokemon.special_attack > pokemon.attack {
        multiplier /= 2.0;
    }

    multiplier * POKEMON_BURNED
}

fn get_boost_multiplier(boost: i8) -> f32 {
    match boost {
        6 => POKEMON_BOOST_MULTIPLIER_6,
        5 => POKEMON_BOOST_MULTIPLIER_5,
        4 => POKEMON_BOOST_MULTIPLIER_4,
        3 => POKEMON_BOOST_MULTIPLIER_3,
        2 => POKEMON_BOOST_MULTIPLIER_2,
        1 => POKEMON_BOOST_MULTIPLIER_1,
        0 => POKEMON_BOOST_MULTIPLIER_0,
        -1 => POKEMON_BOOST_MULTIPLIER_NEG_1,
        -2 => POKEMON_BOOST_MULTIPLIER_NEG_2,
        -3 => POKEMON_BOOST_MULTIPLIER_NEG_3,
        -4 => POKEMON_BOOST_MULTIPLIER_NEG_4,
        -5 => POKEMON_BOOST_MULTIPLIER_NEG_5,
        -6 => POKEMON_BOOST_MULTIPLIER_NEG_6,
        _ => panic!("Invalid boost value: {}", boost),
    }
}

fn evaluate_hazards(pokemon: &Pokemon, side: &Side) -> f32 {
    let mut score = 0.0;
    let pkmn_is_grounded = pokemon.is_grounded();
    if pokemon.item != Items::HEAVYDUTYBOOTS {
        if pokemon.ability != Abilities::MAGICGUARD {
            score += side.side_conditions.stealth_rock as f32 * STEALTH_ROCK;
            if pkmn_is_grounded {
                score += side.side_conditions.spikes as f32 * SPIKES;
                score += side.side_conditions.toxic_spikes as f32 * TOXIC_SPIKES;
            }
        }
        if pkmn_is_grounded {
            score += side.side_conditions.sticky_web as f32 * STICKY_WEB;
        }
    }

    score
}

fn evaluate_pokemon(pokemon: &Pokemon) -> f32 {
    let mut score = 0.0;
    score += POKEMON_HP * pokemon.hp as f32 / pokemon.maxhp as f32;

    match pokemon.status {
        PokemonStatus::BURN => score += evaluate_burned(pokemon),
        PokemonStatus::FREEZE => score += POKEMON_FROZEN,
        PokemonStatus::SLEEP => score += POKEMON_ASLEEP,
        PokemonStatus::PARALYZE => score += POKEMON_PARALYZED,
        PokemonStatus::TOXIC => score += evaluate_poison(pokemon, POKEMON_TOXIC),
        PokemonStatus::POISON => score += evaluate_poison(pokemon, POKEMON_POISONED),
        PokemonStatus::NONE => {}
    }

    if pokemon.item != Items::NONE {
        score += 10.0;
    }

    // without this a low hp pokemon could get a negative score and incentivize the other side
    // to keep it alive
    if score < 0.0 {
        score = 0.0;
    }

    score += POKEMON_ALIVE;

    score
}

// 比較用：PE_BP=1 のとき、ボディプレスを持つ場のポケモンの防御ランクを攻撃ランクと同じ重みで評価する
static BP_EVAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn bp_on() -> bool { *BP_EVAL.get_or_init(|| std::env::var("PE_BP").map(|v| v == "1").unwrap_or(false)) }
fn has_bodypress(p: &Pokemon) -> bool {
    use crate::choices::Choices;
    p.moves.m0.id == Choices::BODYPRESS || p.moves.m1.id == Choices::BODYPRESS || p.moves.m2.id == Choices::BODYPRESS || p.moves.m3.id == Choices::BODYPRESS
}
fn def_w(p: &Pokemon) -> f32 { if bp_on() && has_bodypress(p) { POKEMON_ATTACK_BOOST } else { POKEMON_DEFENSE_BOOST } }

pub fn evaluate_orig(state: &State) -> f32 {
    let mut score = 0.0;

    let mut iter = state.side_one.pokemon.into_iter();
    let mut s1_used_tera = false;
    while let Some(pkmn) = iter.next() {
        if pkmn.hp > 0 {
            score += evaluate_pokemon(pkmn);
            score += evaluate_hazards(pkmn, &state.side_one);
            if iter.pokemon_index == state.side_one.active_index {
                if state
                    .side_one
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::LEECHSEED)
                {
                    score += LEECH_SEED;
                }
                if state
                    .side_one
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::SUBSTITUTE)
                {
                    score += SUBSTITUTE;
                }
                if state
                    .side_one
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::CONFUSION)
                {
                    score += CONFUSION;
                }

                score += get_boost_multiplier(state.side_one.attack_boost) * POKEMON_ATTACK_BOOST;
                score += get_boost_multiplier(state.side_one.defense_boost) * def_w(pkmn);
                score += get_boost_multiplier(state.side_one.special_attack_boost)
                    * POKEMON_SPECIAL_ATTACK_BOOST;
                score += get_boost_multiplier(state.side_one.special_defense_boost)
                    * POKEMON_SPECIAL_DEFENSE_BOOST;
                score += get_boost_multiplier(state.side_one.speed_boost) * POKEMON_SPEED_BOOST;
            }
        }
        if pkmn.terastallized {
            s1_used_tera = true;
        }
    }
    if s1_used_tera {
        score += USED_TERA;
    }
    let mut iter = state.side_two.pokemon.into_iter();
    let mut s2_used_tera = false;
    while let Some(pkmn) = iter.next() {
        if pkmn.hp > 0 {
            score -= evaluate_pokemon(pkmn);
            score -= evaluate_hazards(pkmn, &state.side_two);

            if iter.pokemon_index == state.side_two.active_index {
                if state
                    .side_two
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::LEECHSEED)
                {
                    score -= LEECH_SEED;
                }
                if state
                    .side_two
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::SUBSTITUTE)
                {
                    score -= SUBSTITUTE;
                }
                if state
                    .side_two
                    .volatile_statuses
                    .contains(&PokemonVolatileStatus::CONFUSION)
                {
                    score -= CONFUSION;
                }

                score -= get_boost_multiplier(state.side_two.attack_boost) * POKEMON_ATTACK_BOOST;
                score -= get_boost_multiplier(state.side_two.defense_boost) * def_w(pkmn);
                score -= get_boost_multiplier(state.side_two.special_attack_boost)
                    * POKEMON_SPECIAL_ATTACK_BOOST;
                score -= get_boost_multiplier(state.side_two.special_defense_boost)
                    * POKEMON_SPECIAL_DEFENSE_BOOST;
                score -= get_boost_multiplier(state.side_two.speed_boost) * POKEMON_SPEED_BOOST;
            }
        }
        if pkmn.terastallized {
            s2_used_tera = true;
        }
    }
    if s2_used_tera {
        score -= USED_TERA;
    }

    score += state.side_one.side_conditions.reflect as f32 * REFLECT;
    score += state.side_one.side_conditions.light_screen as f32 * LIGHT_SCREEN;
    score += state.side_one.side_conditions.aurora_veil as f32 * AURORA_VEIL;
    score += state.side_one.side_conditions.safeguard as f32 * SAFE_GUARD;
    score += state.side_one.side_conditions.tailwind as f32 * TAILWIND;
    score += state.side_one.side_conditions.healing_wish as f32 * HEALING_WISH;

    score -= state.side_two.side_conditions.reflect as f32 * REFLECT;
    score -= state.side_two.side_conditions.light_screen as f32 * LIGHT_SCREEN;
    score -= state.side_two.side_conditions.aurora_veil as f32 * AURORA_VEIL;
    score -= state.side_two.side_conditions.safeguard as f32 * SAFE_GUARD;
    score -= state.side_two.side_conditions.tailwind as f32 * TAILWIND;
    score -= state.side_two.side_conditions.healing_wish as f32 * HEALING_WISH;

    score
}


// ===== 学習した評価式（局面から勝率を当てる式） =====
// 0=元の評価式、1=学習した式（根との差で比べる）、2=学習した式（勝率そのもの）
pub static EVAL_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static LW: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
pub const NF: usize = 30;
pub fn learned_weights() -> &'static Vec<f32> {
    LW.get_or_init(|| match std::env::var("PE_W") {
        Ok(p) => std::fs::read_to_string(&p).expect("PE_W").split_whitespace().map(|x| x.parse::<f32>().unwrap()).collect(),
        Err(_) => vec![0.0; NF],
    })
}
pub fn eval_mode() -> u8 { EVAL_MODE.load(std::sync::atomic::Ordering::Relaxed) }

fn eff_speed(p: &Pokemon, side: &Side) -> f32 {
    let b = side.speed_boost as f32;
    let m = if b >= 0.0 { (2.0 + b) / 2.0 } else { 2.0 / (2.0 - b) };
    let mut s = p.speed as f32 * m;
    if p.status == PokemonStatus::PARALYZE { s *= 0.5; }
    if side.side_conditions.tailwind > 0 { s *= 2.0; }
    if p.item == Items::CHOICESCARF { s *= 1.5; }
    s
}

fn side_feats(state: &State, s1: bool) -> [f32; NF] {
    let side = if s1 { &state.side_one } else { &state.side_two };
    let mut f = [0.0f32; NF];
    let mut any_mega = false; let mut can_mega = false;
    let mut iter = side.pokemon.into_iter();
    while let Some(p) = iter.next() {
        if p.mega_evolved { any_mega = true; }
        if p.hp <= 0 { continue; }
        let hpf = p.hp as f32 / p.maxhp as f32;
        f[0] += hpf; f[1] += 1.0; if hpf > 0.5 { f[28] += 1.0; }
        match p.status {
            PokemonStatus::BURN => { if p.attack >= p.special_attack { f[2] += 1.0 } else { f[3] += 1.0 } }
            PokemonStatus::FREEZE => f[4] += 1.0,
            PokemonStatus::SLEEP => f[5] += 1.0,
            PokemonStatus::PARALYZE => f[6] += 1.0,
            PokemonStatus::TOXIC => { if !matches!(p.ability, Abilities::POISONHEAL | Abilities::MAGICGUARD) { f[7] += 1.0 } }
            PokemonStatus::POISON => { if !matches!(p.ability, Abilities::POISONHEAL | Abilities::MAGICGUARD) { f[8] += 1.0 } }
            PokemonStatus::NONE => {}
        }
        if p.item != Items::NONE { f[9] += 1.0; }
        if p.item != Items::HEAVYDUTYBOOTS && p.ability != Abilities::MAGICGUARD {
            f[15] += side.side_conditions.stealth_rock as f32;
            if p.is_grounded() { f[16] += side.side_conditions.spikes as f32; f[17] += side.side_conditions.toxic_spikes as f32; f[18] += side.side_conditions.sticky_web as f32; }
        }
        if !p.mega_evolved && p.can_mega_evolve() { can_mega = true; }
        if iter.pokemon_index == side.active_index {
            f[10] = get_boost_multiplier(side.attack_boost);
            f[11] = get_boost_multiplier(side.defense_boost);
            f[12] = get_boost_multiplier(side.special_attack_boost);
            f[13] = get_boost_multiplier(side.special_defense_boost);
            f[14] = get_boost_multiplier(side.speed_boost);
            let v = &side.volatile_statuses;
            if v.contains(&PokemonVolatileStatus::LEECHSEED) { f[19] = 1.0; }
            if v.contains(&PokemonVolatileStatus::SUBSTITUTE) { f[20] = 1.0; }
            if v.contains(&PokemonVolatileStatus::CONFUSION) { f[21] = 1.0; }
            if v.contains(&PokemonVolatileStatus::PARTIALLYTRAPPED) { f[29] = 1.0; }
        }
    }
    f[22] = side.side_conditions.reflect as f32;
    f[23] = side.side_conditions.light_screen as f32;
    f[24] = side.side_conditions.aurora_veil as f32;
    f[25] = side.side_conditions.tailwind as f32;
    f[26] = if can_mega && !any_mega { 1.0 } else { 0.0 };
    f
}

// 1側から見た差（1側の値 − 2側の値）。f[27] は場のポケモンの素早さの上下（+1/0/−1）
pub fn features(state: &State) -> [f32; NF] {
    let a = side_feats(state, true); let b = side_feats(state, false);
    let mut f = [0.0f32; NF];
    for i in 0..NF { f[i] = a[i] - b[i]; }
    let p1 = state.side_one.get_active_immutable(); let p2 = state.side_two.get_active_immutable();
    if p1.hp > 0 && p2.hp > 0 {
        let mut d = eff_speed(p1, &state.side_one) - eff_speed(p2, &state.side_two);
        if state.trick_room.active { d = -d; }
        f[27] = if d > 0.0 { 1.0 } else if d < 0.0 { -1.0 } else { 0.0 };
    }
    f
}

pub fn learned_logit(state: &State) -> f32 {
    let w = learned_weights(); let f = features(state);
    let mut z = 0.0; for i in 0..NF { z += w[i] * f[i]; } z
}

pub fn evaluate(state: &State) -> f32 {
    match eval_mode() {
        0 => evaluate_orig(state),
        _ => learned_logit(state) / 0.0125,
    }
}
