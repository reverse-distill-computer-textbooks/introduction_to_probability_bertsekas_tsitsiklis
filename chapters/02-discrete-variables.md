# 2. Turn outcomes into discrete quantities

An outcome can record a rich trace. A random variable extracts a quantity you want to analyze without changing the experiment that produced it. The same trace might determine a retry count, a monetary cost, and a success indicator.

## 2.1 Map elementary outcomes to values

The variable X is a function of the outcome, not the outcome itself. The event X=2 names all elementary outcomes mapped to 2. The distribution of X may discard information relevant to another variable: the number of cache misses does not tell you where in the trace they occurred. Use a variable when the question can be phrased using its values, and keep richer outcomes when dependence or ordering matters.

## 2.2 Assign mass to each possible value

The probability mass function pₓ(x) is nonnegative and sums to one across its support. Three independent retry opportunities with failure probability 1/4 give P(exactly one failure)=3(1/4)(3/4)²=27/64. Independence and common failure probability justify the binomial model; an idle interval and a busy interval need not share a common parameter. For first success on repeated independent trials, state whether the geometric variable counts trials or failures: their supports differ by one.

## 2.3 Evaluate a function by grouping preimages

To find the PMF of Y=g(X), sum pₓ(x) over all x mapping to each y. For X uniform on {-2,-1,0,1,2}, Y=X² has masses 1/5 at 0 and 2/5 at each of 1 and 4. The squared magnitude loses sign information, so changing variables does not permit recovering the original distribution from Y alone. Grouping is useful when a derived output such as a quantized score merges several input states.

## 2.4 Calculate an average and a spread

The mean is the weighted sum of values, provided it exists. Variance measures mean squared deviation and can be computed as E[X²]−E[X]² when these moments are finite. A wait that is 0 with probability 3/4 and 8 otherwise has mean 2 and variance 12; the mean itself never occurs. Use indicators to sum expected event counts without assuming independence. Compared with the mean, variance is sensitive to unusually large values and requires a stronger moment condition.

## 2.5 Keep paired information in a joint table

A joint PMF assigns mass to tuples. Summing over one coordinate yields the marginal of the other. If two indicators have joint masses p₀₀=0.4, p₀₁=0.1, p₁₀=0.1 and p₁₁=0.4, both marginals are fair but simultaneous positives occur with probability 0.4 rather than 0.25. A joint table is necessary when the quantity depends on the pairing, such as the difference in task durations on shared infrastructure.

## 2.6 Read a conditional PMF and average over regimes

Given Y=y with positive marginal mass, divide the corresponding joint-table column by its sum before computing any mean. In the previous table, P(X=1 | Y=1)=0.8 and P(X=1 | Y=0)=0.2. Averaging the two conditional means using the marginal weights gives the original 0.5. Use this decomposition when each regime is easier to analyze than the mixture. An unweighted average is appropriate only when the conditioning regimes are equally likely.

## 2.7 Test independence where it is needed

Discrete variables are independent if their joint PMF factors for all pairs of values. If X and Y are independent, separate deterministic functions g(X) and h(Y) are independent as well, but X and g(X) usually are not. Mean factorization for one choice of functions alone does not establish independence. For symmetric X uniform on {-1,0,1}, E[X·X²]=0=E[X]E[X²], yet X² is determined by X.

## 2.8 Choose a sufficient representation for the question

Use a marginal for a single-variable query, a joint table for a coupled query, and conditioning for a selected subset of runs. Sanity checks include normalization, the expected support after transformations, and agreement between the law of total expectation and the direct weighted average. A measured marginal alone is not enough to recover what happens under selection on another variable.

## Original review problems

**1.** X takes values 1 and 4 with probabilities 2/3 and 1/3. Find E[X] and Var(X). **Answer:** E[X]=2, E[X²]=6, and Var(X)=2.

**2.** Two binary quantities both have P(1)=1/2. What can you infer about P(both 1)? **Answer:** It may range from zero to 1/2. Independence would narrow it to 1/4, but the marginals do not establish independence.
