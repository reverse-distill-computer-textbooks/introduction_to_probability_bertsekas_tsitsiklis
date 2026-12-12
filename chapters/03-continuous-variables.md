# 3. Probability on a continuum

A timestamp may be modeled by a real number even though the measuring device reports ticks. Decide whether the question concerns the underlying continuous time or the rounded output. Their distributions need not have the same form.

## 3.1 Use density to price intervals, not points

A density f is nonnegative and integrates to one. The probability of a range is the integral of f over that range, and the probability of an exact point is zero. Density has inverse units: a timer uniform on [0, 0.2] seconds has density 5 per second, but it lies in a 0.02-second subinterval with probability 0.1. A density above one is perfectly valid; a probability above one is not.

Take expectations by weighting each value by its density. For the timer, E[X] = 0.1 seconds and Var(X) = 0.2²/12 seconds². If a large tail matters, confirm that the integral for the moment actually converges before using it.

## 3.2 Describe every real-valued law with a cumulative function

F(t) = P(X ≤ t) works for continuous, discrete, and mixed models. It is right-continuous and nondecreasing, with endpoint limits zero and one. P(a < X ≤ b) = F(b) − F(a); swapping a strict boundary for an inclusive one matters at jumps. For an absolutely continuous distribution, the derivative gives the density wherever it exists, and integrating the density restores the CDF.

Suppose a part is replaced immediately with probability 1/4; otherwise its replacement time is uniform on [0, 8]. F jumps by 1/4 at zero and then rises linearly to one. P(X ≤ 2) = 1/4 + (3/4)(2/8) = 7/16. Differentiating the rising segment alone would lose the immediate replacements.

## 3.3 Standardize normal quantities before reading a tail

For X normal with mean μ and standard deviation σ > 0, (X − μ)/σ is standard normal. Use its CDF Φ for tail and interval probabilities. Be careful that σ has the same units as X, whereas σ² has squared units. For an offset with mean 10 mV and standard deviation 2 mV, exceeding 13 mV means Z > 1.5, around 0.0668 probability under the model. Check normality especially in the tail: bounded, clipped, asymmetric, or heavy-tailed disturbances can invalidate a threshold calculation.

## 3.4 Conditioning restricts support and restores unit mass

For an event A with positive probability, normalize mass on A by P(A). If A is specified solely by X, multiply its density by the indicator of the allowed region, then divide by the event probability. A uniform settling time on [0, 10] observed to exceed 6 is now uniform on (6, 10], with mean 8 rather than 5. Conditioning directly on X = 6 is not this division: an exact continuous value has probability zero. For a jointly distributed sensor reading, use a conditional density where its marginal density is positive.

## 3.5 Integrate joint density over the geometry of the question

A joint density allocates mass over a plane or higher-dimensional space. To get a marginal, integrate out the unneeded coordinate over its allowed range. To get a conditional density of Y given X = x, divide f(x, y) by the marginal f_X(x) where that denominator is positive. Independence requires factorization into marginals, not just a rectangular domain or vanishing correlation.

For (X, Y) uniform over 0 < y < x < 1, the joint density is 2. Then f_X(x) = 2x and Y given X = x is uniform on (0, x). In particular, P(Y > X/2) = 1/2, but P(Y > 1/2) = 1/4. Slicing along a moving bound is different from applying a fixed threshold.

## 3.6 Map the output event back to all compatible inputs

To derive the law of Y = g(X), start with P(g(X) ≤ y), then differentiate if the result admits a density. For an invertible differentiable change of coordinates, adjust the joint density using the absolute determinant of the derivative of the inverse map. With several inverse branches, sum their contributions; if the output has an atom, keep it separately.

For X uniform on [−2, 2], take Y = X². For 0 ≤ y ≤ 4, the allowed inputs lie between −√y and √y, giving F_Y(y) = √y/2 and f_Y(y) = 1/(4√y) on (0, 4). The unbounded density near zero is integrable and does not create a point mass there.

## 3.7 Pick the representation before computing

Use CDF differences for mixed laws or threshold queries, a density integral for mass over a region, and the preimage of an output event for push-forward calculations. Check support, normalization, units, and whether a strict endpoint changes the answer.

**Check.** If a sensor displays zero exactly whenever X < 0, can the reported signal have a mass at zero even when X has a density? Yes. A positive-probability interval can map to one output.

**Practice.** Two independent clocks each ring uniformly over [0, 4] seconds. What is the probability that their ring times differ by at most one second? The excluded regions in the 4-by-4 square are two triangles of leg length 3, giving (16 − 9)/16 = 7/16.

**Practice.** For a timing measurement uniform on [−1, 3], a device outputs its positive part max(X, 0). What does the CDF do at zero? It jumps to 1/4; on (0, 3) the density is 1/4 and accounts for the remaining 3/4.
