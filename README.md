# Introduction to Probability: study guide

An independent companion to Dimitri P. Bertsekas and John N. Tsitsiklis, *Introduction to Probability*, first edition, Athena Scientific (June 2002), ISBN 9781886529403. [Bertsekas’s contemporaneous edition page](https://web.mit.edu/dimitrib/www/Probability.html), the [2002 print contents and copyright page](https://djvu.online/file/LrJGE3AeQ9qHV), and the [first-print errata hosted by MIT](https://ocw.mit.edu/courses/6-041-probabilistic-systems-analysis-and-applied-probability-spring-2006/b20cb914fe3e342128462745d31d7a37_prob_errata.pdf) identify the source and its scope. The 2008 second edition has a different structure and is not used here. All explanations, figures and review questions are original. [License](LICENSE) applies to companion material, not the book.

Read [the study map and labs](start.md) or the [chapter index](CHAPTERS.md).

## Local reader

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. The searchable reader and chapter index share one manifest. The reader uses pinned CDN scripts. The [canonical Pages URL](https://reverse-distill-computer-textbooks.github.io/introduction_to_probability_bertsekas_tsitsiklis/) applies if deployed; this repository does not enable Pages.

## Run the labs

```sh
python3 examples/python/exact_probability.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/exact_probability.rs -o /tmp/exact-probability
/tmp/exact-probability
rustc --edition=2021 --test examples/rust/exact_probability.rs -o /tmp/exact-probability-test
/tmp/exact-probability-test
```

The programs use integer arithmetic, not random sampling. Python uses arbitrary-precision integers; Rust checks its fixed-width arithmetic. The tests compare both count distributions and conditioning against independent small-case enumerations.
