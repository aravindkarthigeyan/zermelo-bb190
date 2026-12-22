# Zermelo set theory in 189 states

21 December 2026

[Paper proof](Z189.pdf) · [LaTeX source](Z189.tex) · [Replay](verify.py) · [Negative controls](test_mutations.py) · [Search and audit notes](audit.md)

| Theory | Previous | Working states | Program | Decoder |
| --- | ---: | ---: | --- | --- |
| Zermelo set theory | [191](https://github.com/elliotglazer/busy-beaver/blob/9313cddcc1fdcfbd1b555affd08feba8db9b62e1/research-notes/joint-routing-20261221/JointRouting.pdf) | [189](Z189.tm) | [15 rows](Z189.word) | [95 labels and one comparator](Z189.layout) |

With $T$ Zermelo set theory, including Foundation and full Separation, the paper proves

$$
\mathrm{EFA}+\mathrm{Con}(T)\ \vdash\
\forall n\ge 189\ \forall b\
\neg\mathrm{Pr}_T(\ulcorner\mathrm{BB}(\dot n)\le\dot b\urcorner).
$$

The program file is byte for byte [Z191.word](https://github.com/elliotglazer/busy-beaver/blob/9313cddcc1fdcfbd1b555affd08feba8db9b62e1/research-notes/joint-routing-20261221/Z191.word). Only the decoder changed. The new table makes the same register requests as Z191, so the published proof about the rules and its time bound carry over. The exact equivalence of divergence with consistency is proved inside Zermelo set theory, as in the source paper.

The controller is [R. Gutin's Fusion design](https://github.com/wlad-svennik/notes/tree/149f332fb84dfb1ba59ae2cac7aed308d2e6c690/fusion). The rules and their proof are from Elliot Glazer's repository. The search, the scripts and the paper were written with Claude (Anthropic).

## Reproduction

Run from this directory with Python 3.10 or later and assertions enabled.

```sh
python -B -I -S verify.py
python -B -I -S test_mutations.py
```

The scripts use the standard library. The first checks the program against the published digest, rebuilds the table from its signed layout and checks the table directly, including blank startup and every transition between register requests. The second checks 69 deliberate faults below the file digests. These computations verify finite hypotheses. The arguments about arbitrary histories and provability are in the paper. There is no claim of minimality and no proof-assistant verification.

[SHA256SUMS](SHA256SUMS) covers every other file in this directory. Compile the paper with two runs of pdfLaTeX.
