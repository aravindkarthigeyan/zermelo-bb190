# R157 rules, search and checks

## Scope

The machine is meant to have the strength of the published 158-state machine, but it does not run the same rules. The [paper](R157.pdf) therefore has to connect two published arguments. This file records what was checked and what was not.

## Where the rules come from

| Row here | Source | Change |
| --- | --- | --- |
| 1 | PRA145, logical rule 2 | witness T_c[0] and reversed discriminator, against J_c[0] and the older order in the 158-state machine |
| 3 | PRA145, logical rule 4 | base with c > 0, against any a in the 158-state machine |
| 2, 4, 5, 6, 7, 8, 10 | both | same words |
| 9 | 158-state machine, row 5 | a and b exchanged, both unguarded |

With the rules of the 158-state machine kept exactly, the same search reached 158 states and stopped. With these rules it reached 157. Seven other spellings of row 9 were tried for four minutes each, and one of them also reached 157. Six further searches from the best tables, nine minutes each, did not reach 156. This is no evidence of minimality.

## Numbers

| Item | R157 |
| --- | ---: |
| Table rows | 314 |
| Letters | 181 |
| Blank steps to the cut | 432,506 |
| Register program sites | 2,519 |
| Distinct issued windows | 2,276 |
| Phases | 3,701 |
| Extra tests of L / C / O | 34 / 2 / 3 |
| Longest phase in window moves | 351 |
| Pairs of site and positivity mask | 166,554 |
| Phase inputs in the mask traversal | 3,490 |

The same script run on the published Z191 table gives the published joined counts, cut and launch values. See the [Z189 audit](../z189-20261221/audit.md) for the two mask counts that we could not reproduce there.

## Rules tested in the intended model

[model_check.py](../../model_check.py) decodes instances from their numbers and evaluates them. With a, b, c below 22, about 98,000 instances were true and none was false. About 3,300 were too large to evaluate. Reading row 1 in the older way makes it fail, as it should. This tests one direction on small numbers and proves nothing about consistency.

## Negative controls

`test_mutations.py` applies nine named faults and 60 random changes of a single transition. All are rejected.

## Review

A separate instance of the same model family tried to break the paper without the author's notes. It

- transcribed the rules and matched them with the words;
- went through both translations, looking for an instance of an older rule that these rules lack, and found none;
- wrote its own simulator and register program, which gave the same cut and the same counts, and matched 4,938 register requests in a run of 45 million moves past the cut;
- checked the command costs, the bounds and the citations.

It found no fatal error and six points, all corrected: the reading of the raw point I(0,0) = 0 was not stated, the remark on IΣ₂ lacked its reason, two citations were imprecise, the abstract overstated how many rules change, and one sentence about the launch was wrong. A shared model family can share mistakes. This is weaker than a review by another family or by a person.

## What rests on what

- The core of the nine base rules is cited from PRA145 and the papers behind it. It was not rechecked.
- The construction of zero axes, the evaluator and the passage to iterated reflection are cited from the paper on the 158-state machine's rule. They were not rechecked.
- The file lemma, the command identities and the time bound are cited from the controller and joint-routing papers. Their hypotheses about this table are what the script checks.
- New here are the readings with the witness at T_c[0] next to the table labels, the enlarged core over the newer base rules, and the machine.
