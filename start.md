# Start here

Before choosing a probability formula, identify what was randomized, what was observed, and what is being predicted. Changing the sampling mechanism can change the answer even if all outcomes have the same names.

## A roadmap from outcomes to processes

- [Chapter 1](chapters/01-probability-models.md): start with a model and update it when given evidence.
- [Chapters 2](chapters/02-discrete-variables.md) and [3](chapters/03-continuous-variables.md): choose a mass function, a density, or a cumulative distribution to suit the question.
- [Chapter 4](chapters/04-combining-variables.md): combine variables only after establishing the dependence assumptions.
- [Chapters 5](chapters/05-arrival-processes.md) and [6](chapters/06-markov-models.md): distinguish independent increments from conditional independence given the current state.
- [Chapter 7](chapters/07-limit-theorems.md): a limit or approximation does not replace a finite-sample guarantee.

## Exact success count lab

![Four bars for zero to three successes, with relative integer weights 2, 9, 10, and 3 out of 24](images/count-weights.svg)

Open [Python](examples/python/exact_probability.py), [Rust](examples/rust/exact_probability.rs), and [the Python oracle tests](tests/test_exact_probability.py). Multiplying the independent two-term count polynomials gives weights `[2,9,10,3]` with total 24. Add the last two weights for the exact probability `13/24` of at least two successes. The individual checks need not be identically distributed, but the product assumes independence.

**Try it:** Make one check certainly succeed. Which shift of the two-check distribution should the code produce? Then explain why feeding the same observation into all three checks violates the product model.

## Bayes conditioning lab

The second demo computes `P(fault | alarm)=4/9` by dividing the joint event weight by the alarm weight. A conditional query is not answered by simply counting how often faulty examples raise the alarm. If all alarm weights are zero, the conditional probability is undefined; the implementations reject the query rather than returning zero.
