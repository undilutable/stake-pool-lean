# Undilutable

A Lean 4 proof that no deposit, withdrawal, or non-loss balance update in
[SPL Stake Pool](https://github.com/solana-program/stake-pool) can lower what
your pool tokens are worth. No `sorry`.

## The theorem

You hold `h > 0` pool tokens and do nothing. Anyone else runs any sequence of SOL
deposits, stake deposits, withdrawals and balance updates, with the manager
changing fees in between. What the program would pay for your `h` tokens, before
the withdrawal fee, never goes down, not even by one lamport.

It is `undilutable` in [`Undilutable.lean`](Undilutable.lean). Also proved there:

- `Fee.apply_total`, `mintFor_eq`, `payoutFor_eq`: no intermediate step overflows.
  Minting aborts only if the final amount does not fit in a `u64`.
- `depositor_loss_lt_one_token`: rounding costs a depositor less than the price
  of one pool token.

## What it does not say

- **The depositor is not protected, only existing holders.** One token can be made
  expensive. `first_deposit_inflation` is a worked example in the model: in an empty,
  fee-free pool, an attacker deposits 1 lamport and donates 1 SOL to the reserve, and a
  victim depositing 1.999999999 SOL can redeem only 1.5 SOL. We have not run this
  against the on-chain program. The deposit instructions that take a minimum
  tokens-out let a depositor refuse such a price.
- **Slashing is excluded.** If the pool loses stake, tokens lose value.
- **Withdrawal fees are excluded.** The manager can raise them, within the program's limits.
- **The instruction handlers are a hand-written model** of `processor.rs`. Accounts,
  CPIs and the stake program are trusted to do what the handlers assume, including
  that recorded lamports and supply move as the handler says.
- **Source, not bytecode.** Modelled on commit `8e76c24`. Nothing here is linked to
  the deployed program, or to any fork of it.

## How the model is tied to the Rust

`difftest/` runs the real `spl-stake-pool` crate at that commit on 1,000,000 cases
(200,000 inputs across five calculations, boundary values included) and Lean checks
that its model gives the same answers. That is testing, not proof, and it covers the
calculations in `state.rs`, not the handlers.

## Verify it yourself

Check the proof. This needs only [Lean](https://lean-lang.org/install/); the right
version (4.36.0) is picked from `lean-toolchain`. No Mathlib.

```sh
git clone https://github.com/undilutable/stake-pool-lean
cd stake-pool-lean
lake build Undilutable
```

`Build completed successfully` means Lean accepted every step. The build fails if any
theorem named above uses `sorry` or an axiom beyond Lean's standard ones.

Lean can't tell you that the theorem says the right thing. For that, read `Pool`,
`Step` and `undilutable` in [`Undilutable.lean`](Undilutable.lean) against `processor.rs`.

To also compare the model with the real Rust code, install
[Rust](https://rustup.rs) and run:

```sh
./check.sh
```

It should end with `1000000 cases agree`.

## Prior work

[Lean Directory](https://github.com/kaylum54/lean-directory/tree/main/docs/case-studies/spl-stake-pool)
translated the `state.rs` calculations from Rust to Lean and proved each one matches
its spec, which is a stronger link to the code than our tests. They also paid a bounty
for a proof that depositing and then withdrawing never returns a profit. What is new
here is the effect on other holders, across whole instructions and any number of them.
