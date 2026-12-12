# 7. When averages stabilize and how they fluctuate

A concentration inequality gives a conservative statement for a specified sample size. A law of large numbers gives a mode of convergence, and a central limit theorem describes fluctuations after rescaling. These are answers to three different questions.

## 7.1 Bound a tail with a moment

For a nonnegative random variable, Markov gives `P(X≥a) ≤ E[X]/a` for `a>0`: each outcome in the tail contributes at least `a` to the expectation. Applying it to `(Y−E[Y])²` gives Chebyshev. Independence is not needed for either inequality, although it may be needed to compute the variance of a sum. If a batch completion time has mean 40 ms and standard deviation 4 ms, Chebyshev bounds a deviation of at least 12 ms by `1/9`. A bound can be loose; do not read it as an estimated failure probability.

## 7.2 Control errors in the sample average

For independent identically distributed samples with finite variance `σ²`, `Var(X̄_n)=σ²/n`, so Chebyshev gives `P(|X̄_n−μ|≥ε)≤σ²/(nε²)`. This proves the weak law for that case. If single measurements have variance 9 and you want an upper bound of 0.05 on error at least 0.5, this argument suffices at `n≥720`. It does not prove 720 is the minimum, and repeating a measurement after a shared calibration error need not shrink the shared component.

## 7.3 Make the meaning of convergence explicit

Convergence in probability means every fixed positive error band is eventually exceeded with probability tending to zero. It does not require all sufficiently late observations on one run to lie inside the band. Let independent indicators `I_n` equal one with probability `1/n`. They converge to zero in probability; the sum of the success probabilities diverges, so independence and the second Borel–Cantelli lemma imply infinitely many ones almost surely. This is a compact counterexample to confusing the two modes.

## 7.4 Rescale the fluctuations before using a normal approximation

For independent identically distributed variables with finite positive variance, `(ΣX_i−nμ)/(σ√n)` converges in distribution to a standard normal. Applied to the mean, the fluctuation scale is `σ/√n`; applied to the sum it is `σ√n`. For 100 independent checks with success probability 0.4, the count has mean 40 and standard deviation about 4.90. A continuity-corrected approximation for at least 50 successes uses the standard normal tail beyond `(49.5−40)/4.90≈1.94`, about 0.026. For a rare tail or small expected counts, check the exact discrete distribution rather than relying on this approximation.

## 7.5 What eventually happens along almost every run

For iid variables with finite absolute mean, the strong law says the mean converges to the population mean almost surely. Almost sure does not mean every conceivable trace, and the assertion contains no promised deterministic sample size by which any specified error band holds forever. An estimator monitor or numerical experiment needs a separate finite-sample argument if it reports an error bar or promises to stop reliably. Use the strong law to reason about long-run agreement, not to choose a finite sampling budget unaided.

## 7.6 Pick the statement the decision needs

For “How many samples are enough under only a variance bound?”, start with a concentration inequality. For “Will the estimate eventually stabilize during a long run?” distinguish convergence in probability from almost sure convergence. For “What would the histogram of repeated averages look like?”, normalize and look at the CLT assumptions. For the reported risk of an extreme event, inspect tails, sample dependence, and the quality of approximation for the actual threshold.

## Original practice

1. **Question:** Two sensors record the same random offset of variance 9 plus independent noise of variance 4 at each tick. Does their shared offset vanish in the time average? **Answer:** No. For either channel the variance of the average is `9+4/n`, not `13/n`.
2. **Question:** Can the sample mean concentrate while the integer sum becomes more spread out? **Answer:** Yes; their standard deviations differ by a factor of `n`. They are separated by a scale change, not a contradiction.
3. **Question:** If observing at least 17 successes matters more than the average count, why might you use an exact distribution for 20 heterogeneous independent checks? **Answer:** Threshold sensitivity and skew matter at that horizon. Convolution yields the exact finite tail without a normal approximation.
