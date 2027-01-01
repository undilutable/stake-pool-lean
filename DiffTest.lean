import Undilutable
open Undilutable

/-! Reads `fn lamports supply num den arg result` lines produced by the real Rust
crate (`difftest/`) and checks that the Lean model gives the same answer. -/

def model (fn : String) (p : Pool) (f : Fee) (x : Nat) : Option (Option Nat) :=
  match fn with
  | "mint" => some (p.mintFor x)
  | "payout" => some (p.payoutFor x)
  | "fee" => some (f.apply64 x)
  | "referral" => some (referral f.num x)
  | "epoch" => some (p.epochFee f x)
  | _ => none

partial def loop (h : IO.FS.Stream) (n somes : Nat) : IO (Nat × Nat) := do
  let line ← h.getLine
  if line.isEmpty then return (n, somes)
  match (line.trimAscii.toString.splitOn " ") with
  | [fn, l, s, num, den, x, res] =>
    let some r := model fn ⟨l.toNat!, s.toNat!⟩ ⟨num.toNat!, den.toNat!⟩ x.toNat!
      | throw <| .userError s!"unknown function: {line}"
    let want := if res == "none" then none else some res.toNat!
    if r != want then throw <| .userError s!"MISMATCH lean={r} rust={line}"
    loop h (n + 1) (somes + if want.isSome then 1 else 0)
  | _ => throw <| .userError s!"bad line: {line}"

def main : IO Unit := do
  let (n, somes) ← loop (← IO.getStdin) 0 0
  if n == 0 then throw <| .userError "no cases read"
  IO.println s!"{n} cases agree ({somes} returned a value, {n - somes} returned None)"
