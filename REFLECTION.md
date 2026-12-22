# 157 states for finite reflection over IΣ₁

Glazer's `Jump158` (20 December 2026) is a 158-state machine for the theory R_ω: start with IΣ₁ and, finitely often, add
"every computer search the previous theory proves successful really succeeds". `result/R157.tm` does the same job in 157 states.
Unlike the Zermelo machine here, it does not run the same rules as the machine it improves on, so the claim rests on a short argument.

## What changed

`Jump158` has nine rules for primitive recursive arithmetic and one extra rule. A day later Glazer's PRA machines (145, then 144 states)
used shorter forms of those nine rules. `R157` takes the nine rules of PRA144 and adds the extra rule unchanged, up to renaming a and b.
In the notation of his papers:

| | `Jump158` | `R157` |
| --- | --- | --- |
| witness point h_c | J_c[0] | T_c[0] |
| case test D(x,y,z) | 0[P(x,P(y,z))] | 0[P(y,P(x,z))] |
| start of iteration | T_a[P(b,0)] = b, any a | T_c[P(b,0)] = b, c > 0 |
| extra rule | J_c[P(Sa,Sb)] = c[P(a, J_c[P(J_c[P(a,Sb)], b)])] | the same |

It also runs on the newer controller (R. Gutin's Fusion design), like PRA144.

## Why the strength should be the same

**An alarm still refutes the theory.** The proof for `Jump158` reads each label as a function. J_c had two jobs: the table on pairs, and
the witness at 0. T_c iterates on pairs and was free at 0. Moving the witness to T_c(0) keeps every definition disjoint and in the same order,
and the other two changes are the readings already used for PRA145. The extra rule only mentions J_c on pairs.

**No alarm still gives consistency.** The proof for `Jump158` uses the nine rules only through a list of facts about points and labels (its "core"),
and says the argument puts no condition on J_c. The PRA145 paper derives the same core from the new nine rules. The extra rule adds one unconditional
equation with a positive left side, which is all the finite-diagram step asks of it. The paper on `Jump158` itself remarks that
replacing the witness by T_c[0] is harmless.

If this is right, then assuming R_ω is consistent, it proves no upper bound on BB(n) for any n >= 157.

## What was checked by computer

- `verify_program.py`: the table runs exactly this ten-rule program, over every reachable window and answer. 40 of 40 single-transition changes were rejected.
- `model_check.py`: rule instances decoded from their numbers and evaluated in the intended model. With a, b, c below 22, about 98,000 were true
  and none false; about 3,300 were too large to evaluate. Reading the new rules the old way makes rule 1 fail, as it should.

## What is not shown

- The argument above combines published proofs. It is not a full written proof, nobody else has checked it, and there is no proof-assistant proof.
- That halting is equivalent to an alarm relies on Glazer's controller paper. Its explicit time bounds were not redone for these ten rules.
- 157 is not claimed to be minimal. Six nine-minute searches from it did not find 156. Keeping the rules of `Jump158` exactly, the search reached 158 and stopped.

## Reproduce

    python -I verify_program.py result/R157.tm result/R157.word 342
    python -I mutate.py result/R157.tm result/R157.tm 342 40
    python -I model_check.py result/R157.word 22

`seedtree.py` builds the starting trees by reusing pieces of a published tree; `tree` (see README) then improves them.
