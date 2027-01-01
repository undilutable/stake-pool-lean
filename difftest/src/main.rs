//! Runs the real `spl-stake-pool` math on edge cases and pseudo-random inputs,
//! printing `fn lamports supply num den arg result` for the Lean model to check.
use spl_stake_pool::state::{Fee, StakePool};
use std::io::Write;

/// xorshift64, varied in magnitude and mixed with boundary values
struct Rng(u64);
impl Rng {
    fn raw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn next(&mut self) -> u64 {
        const EDGE: [u64; 6] = [0, 1, 2, 100, u64::MAX - 1, u64::MAX];
        match self.raw() % 8 {
            0 => EDGE[(self.raw() % 6) as usize],
            _ => {
                let shift = self.raw() % 64;
                self.raw() >> shift
            }
        }
    }
}

fn main() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..200_000 {
        let (l, s, num, den, x) = (r.next(), r.next(), r.next(), r.next(), r.next());
        let fee = Fee { numerator: num, denominator: den };
        let pool = StakePool {
            total_lamports: l,
            pool_token_supply: s,
            epoch_fee: fee,
            sol_deposit_fee: fee,
            sol_referral_fee: num as u8,
            ..StakePool::default()
        };
        for (name, n, res) in [
            ("mint", num, pool.calc_pool_tokens_for_deposit(x)),
            ("payout", num, pool.calc_lamports_withdraw_amount(x)),
            ("fee", num, pool.calc_pool_tokens_sol_deposit_fee(x)),
            ("referral", num as u8 as u64, pool.calc_pool_tokens_sol_referral_fee(x)),
            ("epoch", num, pool.calc_epoch_fee_amount(x)),
        ] {
            let res = res.map_or("none".into(), |v| v.to_string());
            writeln!(out, "{name} {l} {s} {n} {den} {x} {res}").unwrap();
        }
    }
}
