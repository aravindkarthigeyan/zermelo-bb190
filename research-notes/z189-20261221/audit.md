# Z189 decoder search and checks

## Scope

The goal is to lower the state count without touching the proof predicate. The word file equals the published `Z191.word` byte for byte. The logical argument is the one cited in the [paper](Z189.pdf). Everything new is in the decoder.

## How the layout was found

The search anneals over binary trees whose leaves spell the program, by rotations. For every tree it groups the occurrences of each subtree by the bit that led to them, pairs uses with different incoming bits, and looks for return routes when the two uses disagree. It works on the actual histories of the address bits. The score is the resulting number of states. Trees whose addresses contain a false end marker are rejected.

An earlier table claimed to have 189 states failed the controller check, because the model of a state shared with the comparator was wrong. The model was corrected. The table here was found afterwards and has a dedicated comparator. A score is never used as a certificate.

A later search from this layout, nine minutes on 27 threads, did not find 188. That is no evidence of minimality.

## Numbers

| Item | Z191, published | Z191, this script | Z189 |
| --- | ---: | ---: | ---: |
| Table rows | 382 | 382 | 378 |
| Blank steps to the cut | 432,506 | 432,506 | 432,506 |
| Register program sites | 3,984 | 3,984 | 3,984 |
| Distinct issued windows | 3,592 | 3,592 | 3,592 |
| Phases | 5,845 | 5,845 | 5,845 |
| Extra tests of L / C / O | 78 / 2 / 3 | 78 / 2 / 3 | 78 / 2 / 3 |
| Longest phase in window moves | 351 | 351 | 351 |
| Pairs of site and positivity mask | 270,272 | 292,638 | 292,638 |
| Phase inputs in the mask traversal | 5,452 | 5,529 | 5,529 |

The script was run on the published Z191 table as a control. It gives the published values in every line except the last two. The published notes do not fix how masks are counted, and we could not reproduce those two numbers. Our mask traversal is a second pass over the same transitions. The proof uses the joined sets, where all values agree.

## Independent comparison

A separate program, [verify.py in the repository root](../../verify.py), runs Z189 and Z191 in lockstep from the common cut. It explores all pairs of windows and masks under both outcomes of each request, and finds the same requests and the same halting.

## Negative controls

`test_mutations.py` applies nine named faults (moved entries, a reversed wire, exchanged rules, a deleted letter, a second halt edge) and 60 random changes of a single transition. All are rejected. The table faults skip the comparison with the layout, so the behavioural checks have to find them.

## What rests on what

- The file lemma, the command identities and the time bound are cited from the controller and joint-routing papers. Their hypotheses about this table are what the script checks.
- The implications between the alarm and consistency are cited, not rechecked.
- The simulation lemma is a short paper argument.
- No person other than the author has checked this release.

## Review

A separate instance of the same model family read the paper without the author's notes. It checked the arithmetic, the citations and the simulation lemma, but did not have the table, so the data rest on the scripts. It found no fatal error and three points, all corrected: the induction hypothesis of the simulation lemma now carries the set of possibly positive registers, the lemma now has an explicit bound for the constructed run, and the two files agree including their padding. A shared model family can share mistakes. This is weaker than a review by another family or by a person.
