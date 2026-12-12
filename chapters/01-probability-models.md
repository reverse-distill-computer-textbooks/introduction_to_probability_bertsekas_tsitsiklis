# 1. Model uncertain outcomes

A probability model says what the possible outcomes are and how much weight they receive. Do not start with a formula. Start by writing down what one trial records, what question is being asked, and what information was available before the answer was recorded.

## 1.1 Use sets to express the question

Outcomes are atomic descriptions at the resolution you chose. An event is a set of outcomes. Use union for “at least one,” intersection for “both,” and complement for “not.” De Morgan's rule says that failure of “at least one passed” requires all to fail. In a two-stage check, a request can be rejected by either stage, so the event “at least one rejects” is not in general the sum of two probabilities: rejections can overlap.

## 1.2 Choose a sample space and a probability law

A finite probability law assigns nonnegative weights to outcomes that sum to one. Events inherit the sum of their outcome weights. Equally likely outcomes are an assumption, not a consequence of writing a list. If two independent fair binary checks are recorded as ordered pairs, the four pairs have equal probabilities. If you log only the number of passes, the counts 0, 1 and 2 have probabilities 1/4, 1/2 and 1/4. Decide whether your data record pairs or counts before assigning weights. In general, the same probability axioms apply to events, but uncountable spaces cannot be handled by adding masses at individual points.

## 1.3 Restrict and renormalize after learning an event

For positive-probability B, P(A | B) = P(A ∩ B)/P(B). It answers a question inside the outcomes consistent with B, rather than a question restricted to A. An equal-weight bag has four red tags, three printed with a triangle, and six blue tags, one printed with a triangle. After a red draw, triangle probability is 3/4; after seeing a triangle, red probability is 3/4 in this particular example only because both the red class and triangle class have size four. Change the blue triangles to two and the latter becomes 3/5. For sequential draws without replacement, update the second denominator and numerator using the first outcome.

## 1.4 Recombine scenarios and infer their causes

Partition the outcomes into disjoint regimes Bᵢ. Their contributions to the probability of evidence E are P(Bᵢ)P(E | Bᵢ). Divide a regime's contribution by the sum to get its posterior weight. For instance, a batch comes from line A with probability 0.2 and B otherwise. Failure rates are 0.06 and 0.01. A contributes 0.012 and B contributes 0.008, so failure changes the weight of A to 0.6. This tool is useful when evidence rates vary across operating modes. Do not confuse the failure probability of a line with its probability of being the source given a failure.

## 1.5 Check what information an event provides

Independence means the probability of the intersection factors. Disjoint positive-probability events cannot be independent. For two independent fair bits X and Y, each of X, Y and X xor Y is pairwise independent of the others; the three are not mutually independent because once two are known the third is determined. Use mutual independence when multiplying probabilities of three or more events. Also check the conditioning regime: even previously independent sources can become dependent when selecting only runs satisfying a common constraint.

## 1.6 Count outcomes without counting them twice

Use a product for sequential choices when the number of options at each position is fixed; use permutations for ordered choices and combinations for subsets. Four unlabeled seats chosen from seven give C(7,4)=35 possible groups; assigning four distinct roles instead gives 7×6×5×4=840. For a probability ratio based on counts, confirm that numerator and denominator count the same kind of elementary outcome with equal weight. If weights differ, count each type and sum its probability contribution.

## 1.7 Audit the modeling choice before the arithmetic

A useful workflow is to make elementary outcomes explicit, translate the event into operations on sets, write each conditioning assumption, then compute. Test edge cases: ignoring an uninformative observation should leave the prior unchanged; splitting an event into two disjoint subcases should preserve its total probability. Never divide by the mass of an impossible event in this discrete setup.

## Original review problems

**1.** A device is sampled from a lot. Lot A supplies 3/4 and sees a 1/10 fault rate, while lot B sees a 1/5 fault rate. Given a fault, what is the chance of lot B? **Answer:** Its joint contribution is 1/20, divided by a total of 1/8, giving 2/5.

**2.** Two tags are drawn without replacement from six, three marked. What is the chance both are marked? **Answer:** (3/6)(2/5)=1/5; replacing tags would incorrectly give 1/4.

**Try it:** [Bayes conditioning lab](../start.md#bayes-conditioning-lab).
