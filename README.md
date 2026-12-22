# A 189-state machine for Zermelo set theory

Glazer's published record (21 December 2026) is a 191-state machine, Z191, that searches for a contradiction in
Zermelo set theory. This folder contains a 189-state machine that halts if and only if Z191 halts, and an earlier
190-state one. It also has a 157-state machine for a theory of repeated reflection, one below the published 158.

Each result has a full release, laid out like Glazer's: paper, table, program, layout, checker, negative controls, audit notes, checksums.

| Release | Result |
| --- | --- |
| [Zermelo set theory in 189 states](research-notes/z189-20261221/README.md) | same rules as Z191, new decoder |
| [Finitely iterated reflection in 157 states](research-notes/r157-20261221/README.md) | new combination of published rules |

The rest of this page describes the search tools and the lockstep comparison for the 189.

| File | What it is |
| --- | --- |
| `result/Z189.tm` | the machine: state, symbol read, symbol written, direction, next state; start 0, halt 189 |
| `result/Z189.layout` | the decoder tree and wiring it was built from |
| `result/Z190.tm`, `result/Z190.layout` | the earlier 190-state machine and its layout |

The 15 program rows are byte for byte those of Z191.

## What is shown

**Claim.** Started on the blank tape, `Z189.tm` halts iff `Z191.tm` halts.

Both machines are a small register program plus a decoder that reads the program from a 40-bit address on the tape.
Only the decoder differs. `verify.py` checks three finite facts:

1. all register operations use identical transitions in both machines, and behave as specified on sample files;
2. both machines reach the same tape, head position and state after 432,506 steps;
3. from there, running both in lockstep over every reachable window and either answer to each register request,
   they always make the same next request, and halt together.

By induction on requests the two register files stay equal forever, so one halts iff the other does.

**Consequence, relying on Glazer's paper.** Glazer's paper proves that Z191 halts iff its 15 rules derive an alarm, and ties
that to the consistency of Zermelo set theory (Z). The rules are unchanged, so those arguments should carry over: assuming Z is
consistent, Z proves no upper bound on BB(n) for any n >= 189.

**How this compares.** 189 is not the smallest size at which Zermelo set theory is known to fail to bound BB(n). Stronger theories have
smaller machines, and whatever Z proves they prove too: assuming ZF is consistent, R. Gutin's 145-state ZF machine already gives 145
for Z. The point of a machine for Z itself is that it assumes only the consistency of Z.

## What is not shown

- Glazer's argument that the rules capture Z is used, not rechecked.
- The running-time estimate and the argument for unbounded registers are in the [paper](research-notes/z189-20261221/Z189.pdf), not in these scripts.
- There is no proof-assistant proof, and no person other than the author has checked this.
- 189 is not claimed to be minimal. A nine-minute search from it on 27 threads did not find 188.

## Reproduce

Python 3 only, from this folder. The first command downloads Glazer's published tables:

    python -I fetch.py
    python -I verify.py input/Z191.tm result/Z189.tm 342

`mutate.py` changes one transition at a time as a negative control: 40 of 40 altered machines were rejected.
`verify_program.py` checks a table directly against the register program instead of against Z191:

    python -I verify_program.py result/Z189.tm input/Z191.word 342
    python -I mutate.py input/Z191.tm result/Z189.tm 342 40

To run the search (Rust): `cargo run --release --bin tree -- input/Z191.word SECONDS THREADS SEED MODE LAYOUT`. Results go to `out/`.
Mode 0 changes the tree and rebuilds the wiring each time. Mode 1 also reorders program rows. Mode 2 keeps the tree and improves the
wiring stored in LAYOUT. Mode 3 changes the tree and adapts the stored wiring, and mode 4 also reorders rows. This finds a 189 in seconds:

    cargo run --release --bin tree -- input/Z191.word 25 4 1 2 result/Z190.layout

## How it was found

The decoder is a binary tree whose leaves spell the 326 program letters. Equal subtrees share a state, and two different subtrees
can share one if the machine can step back and reread earlier bits to tell them apart. Z191's tree was compressed once its shape
was fixed. Here simulated annealing changes the tree while an exact simulation of the sharing scores every step
(`src/bin/tree.rs`, `src/fast.rs`, `src/exact.rs`). The search started from Z191's own tree and gave 190.

For 189 the tree is the same as Z190's and only the wiring changed. Two changes to the search came just before it, and I did not test them separately: a transition that could go straight
to its target may instead take a detour, which frees other states to be shared, and the search no longer reserves a decoder state
for a comparator role that this machine does not use.

One trap: the controller finds the end of the address by scanning for a marker, so some trees create a false marker. An early
"190" had this fault and was rejected by `verify.py`. The search now enforces the rule.

The same search was tried on the other current record tables, starting from their published wirings: ZF 145 (two versions), PA 140, PRA 144,
SEFA 178 and LT 162 for 13 minutes on 3 or 4 threads each, and Z2 141 and NFCS 143 for about a minute. It reproduces each of those sizes and beats none.

`src/main.rs` is a separate search for removing one state from a finished table by rewiring at most two other transitions. It
rediscovers Glazer's 145 to 144 step for PRA, and finds nothing for Z191 or the other current record tables tried.

## Credits

The controller is R. Gutin's Fusion design. The rules, Z191 and the bit-rereading decoder are Elliot Glazer's
(https://github.com/elliotglazer/busy-beaver). The 15 rows for the 189 are his, and the rows of the 157 are
built from his. His tables are not redistributed here.
The search and checking code was written by Claude (Anthropic's AI model), working with the owner of this repository,
which also ran the checks.
