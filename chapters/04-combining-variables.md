# 4. Combining uncertain quantities and predicting them

First decide what you want from a model: the entire sum distribution, a few moments, or a prediction given measurements. These need different tools and different assumptions.

## 4.1 Convert moments and sums into algebra

The moment-generating function M_X(s) = E[exp(sX)] encodes moments by derivatives at zero when it exists on an open interval containing zero. Independent addition becomes multiplication of MGFs. The interval matters: a heavy-tailed variable can have finite ordinary moments and no finite MGF for positive s. For nonnegative integer counts, a probability-generating function G_X(z) = E[z^X] expresses probabilities directly as coefficients. For a two-point batch taking 0 or 3 items with probabilities 3/4 and 1/4, G_X(z) = 3/4 + z³/4 and G'_X(1) = 3/4.

## 4.2 Accumulate probability along compatible summands

For independent discrete X and Y, sum p_X(x)p_Y(t − x) over x to obtain p_{X+Y}(t). Integrate the analogous product for densities. If the inputs are dependent, use their actual joint law. For two independent uniform jitters on [0, 2], the allowable x for total t runs from max(0, t − 2) to min(2, t); the density is that interval length divided by four. This triangular law favors middle totals even though the individual jitters are flat.

## 4.3 Separate randomness within a context from randomness across contexts

E[X] = E[E[X | C]]. The corresponding variance identity is Var(X) = E[Var(X | C)] + Var(E[X | C]). Use it when a hidden operating mode changes the baseline, or when grouping makes the calculation simpler. Suppose modes A and B are equally likely, conditional means are 10 and 18, and conditional variances are 4 and 12. The overall mean is 14 and variance is 8 + 16 = 24. Averaging only the conditional variances misses the changing baseline.

## 4.4 Random counts create an extra source of variability

If N is a nonnegative integer independent of an i.i.d. sequence of marks X_i, S is the sum of its first N marks, and the relevant moments are finite, E[S] = E[N]μ and Var(S) = E[N]σ² + Var(N)μ². Where transforms are finite, M_S(s) = G_N(M_X(s)). For a burst with Poisson mean 3 and independent item sizes 2 or 4 with equal probability, the total mean is 9 and variance is 3 + 27 = 30. Check independence: using a stopping rule influenced by prior sizes can break the transform and variance formulas.

## 4.5 Interpret dependence in the scale appropriate to the decision

Cov(X,Y) = E[(X − E[X])(Y − E[Y])]. Correlation divides by the product of the standard deviations, giving a unit-free quantity when both variances are positive. Var(X+Y) includes twice the covariance, and cancellation or reinforcement can dominate. For centered uniform X on [−1, 1] and Y = X², symmetry gives zero covariance but Y is entirely determined by X. Independence is stronger than an uncorrelated pair.

## 4.6 Optimize squared error under the allowed predictor family

Given observable Y, E[X | Y] minimizes expected squared error among functions of Y under finite second moments. The residual is orthogonal to functions of Y; expanding the squared error of a different predictor shows that extra error is the squared distance from the conditional mean. If restricted to a + bY, then b = Cov(X,Y)/Var(Y) for Var(Y) > 0 and a = E[X] − bE[Y]. With a constant Y, the best prediction is just the mean.

Let X be centered with variance 4, and let Y = X + W with independent mean-zero noise of variance 1. The best affine predictor is 0.8Y with error variance 0.8. That need not equal the unrestricted conditional-mean predictor unless additional distributional conditions hold.

## 4.7 A joint normal model makes the optimal predictor affine

For a jointly normal pair with positive variances and correlation ρ, the conditional mean of X given Y = y is μ_X + ρ(σ_X/σ_Y)(y − μ_Y), with variance σ_X²(1 − ρ²). When |ρ| < 1 there is a nonsingular joint density. At |ρ| = 1 the law is supported on a line and the conditional residual vanishes. Joint normality also makes zero correlation imply independence; normal marginals alone do not imply joint normality.

For example, let σ_X = 3, σ_Y = 2 and ρ = −1/3. Moving the sensor reading two units above its mean moves the prediction one unit below the target mean. The conditional variance is 8. Compare that remaining uncertainty with the unconditional target variance of 9 before buying additional precision in the sensor.

## 4.8 Choose among laws, moments, and predictors

An independent sum often calls for convolution or transform multiplication. Hidden strata suggest conditional expectation and variance. A prediction goal calls for a loss function and a family of rules, not merely a correlation coefficient. Inspect assumptions before treating a moment identity as distributional information.

**Check.** Does the variance formula for an independent random sum require N to be Poisson? No. Poisson counts simplify the formula because their mean equals their variance; the general identity uses both separately.

**Practice.** Mix two equally likely pipelines: one always emits 0 items and one always emits 6. What is total variance? The within-mode term is zero and the between-mode term is 9. If each pipeline adds independent zero-mean jitter of variance 2, the overall variance rises to 11.

**Practice.** For X uniform on [−1, 1], predict X² from X with an affine rule, then with an unrestricted one. The affine slope is zero by symmetry, giving the constant 1/3. The unrestricted predictor is X² itself. A zero slope does not tell you the signal was useless.

**Try it:** [Exact success count lab](../start.md#exact-success-count-lab).
