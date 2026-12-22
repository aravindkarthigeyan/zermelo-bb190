# Finitely iterated reflection in 157 states

21 December 2026

[Paper proof](R157.pdf) · [LaTeX source](R157.tex) · [Replay](verify.py) · [Negative controls](test_mutations.py) · [Search and audit notes](audit.md)

| Theory | Previous | Working states | Program | Decoder |
| --- | ---: | ---: | --- | --- |
| Finite iterations of uniform Σ₁ reflection over IΣ₁ | [158](https://github.com/elliotglazer/busy-beaver/blob/9313cddcc1fdcfbd1b555affd08feba8db9b62e1/research-notes/relative-recursion-20261220/Jump158/paper.tex) | [157](R157.tm) | [10 rows](R157.word) | [63 labels and one comparator](R157.layout) |

Write $R_\omega$ for the union of the finite iterations. The paper argues that

$$
\mathrm{EFA}\vdash\mathrm{Div}(M_{157})\leftrightarrow\mathrm{Con}(R_\omega),\qquad
\mathrm{EFA}+\mathrm{Con}(R_\omega)\ \vdash\
\forall n\ge 157\ \forall b\
\neg\mathrm{Pr}_{R_\omega}(\ulcorner\mathrm{BB}(\dot n)\le\dot b\urcorner).
$$

**This is a new combination of rules.** Nine rows are the rules of [PRA145](https://github.com/elliotglazer/busy-beaver/blob/9313cddcc1fdcfbd1b555affd08feba8db9b62e1/research-notes/pra145-20261221/PRA145.pdf) and [PRA144](https://github.com/elliotglazer/busy-beaver/blob/9313cddcc1fdcfbd1b555affd08feba8db9b62e1/research-notes/pra144-20261221/PRA144.pdf). The tenth is the table rule of the 158-state machine with two variables renamed. The paper checks that the two published arguments fit together. It relies on those papers for the arithmetic and has had no review by a person other than its author.

The controller is [R. Gutin's Fusion design](https://github.com/wlad-svennik/notes/tree/149f332fb84dfb1ba59ae2cac7aed308d2e6c690/fusion). The rules are from Elliot Glazer's repository. The search, the scripts and the paper were written with Claude (Anthropic).

## Reproduction

Run from this directory with Python 3.10 or later and assertions enabled.

```sh
python -B -I -S verify.py
python -B -I -S test_mutations.py
```

The scripts use the standard library. The first prints the program from its ten equations, rebuilds the table from its signed layout and checks the table directly, including blank startup and every transition between register requests. The second checks 69 deliberate faults below the file digests. These computations verify finite hypotheses. The two translations and the arguments about provability are in the paper. There is no claim of minimality and no proof-assistant verification.

[SHA256SUMS](SHA256SUMS) covers every other file in this directory. Compile the paper with two runs of pdfLaTeX.
