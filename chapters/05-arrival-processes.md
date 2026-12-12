# 5. Modeling streams of arrivals

A stream can be described by its event times, the gaps between them, or the count accumulated by a chosen time. The Bernoulli and Poisson models let us switch between these descriptions without storing the full history. Choose time slots or continuous time based on how the events are generated, not on how the logs happen to be displayed.

## 5.1 Independent opportunities on a clock

Let each slot independently contain an arrival with probability p. In n slots the count has mass `C(n,k)p^k(1−p)^(n−k)`, since every set of k occupied slots has the same probability. The first success time T, counting the success slot, has `P(T>k)=(1−p)^k` and mean 1/p for 0<p≤1. Subsequent gaps are independent with the same law. The k-th arrival time is their sum; alternatively, it arrives by n exactly when the binomial count through slot n is at least k.

**Why and when.** Use this model when there is one independent yes/no opportunity per step, such as an independently sampled test request each cycle. A constant *average* p does not justify the model if a busy producer tends to remain busy or can emit several requests in one slot. To compute the time index in a program, say whether a first-slot arrival is 0 or 1 before comparing results.

**Worked example.** A logger independently captures a sample in each slot with p=1/4. Its probability of seeing its second capture by slot 3 is `3(1/4)^2(3/4)+(1/4)^3=5/32`. A gap longer than two slots occurs with probability 9/16. After two failures the future gap, measured from that point, has the original distribution; there is no accumulating obligation for a capture to occur.

## 5.2 Independent increments in continuous time

A homogeneous Poisson process of rate λ has Poisson(λt) counts over intervals of length t and independent counts on disjoint intervals. Its interarrival gaps are independent exponential variables of rate λ. In particular, the probability of an empty interval of length t is `e^(−λt)`, also the survival probability of a gap. Summing k exponential gaps gives an Erlang waiting time (for positive integer k); computing the tail of the count is an alternative.

The rate λ has units events per time, so λt is dimensionless. In a short interval δ the chance of exactly one arrival is λδ+o(δ), and the chance of multiple arrivals is o(δ). This explains the small-slot approximation with independent Bernoulli probability λδ, but the discrete and continuous models are not identical at finite δ. Superposing independent Poisson streams adds rates; independently labeling each event with fixed probability p produces an independent pair of labeled streams with rates pλ and (1−p)λ. A label determined by the current queue length does not satisfy the independent-label assumption.

**Worked example.** Two independent monitors send reports at rates 1 and 3 per hour. Their merged stream has rate 4; the probability of no report in half an hour is `e^(−2)`. The next report is from the faster monitor with probability 3/4, since racing exponential clocks of rates 1 and 3 give this ratio. Merged counts in two disjoint hours are independent, but the count in the first hour and the count over both hours are not.

**Why and when.** Use the model for an approximately stationary stream with no evident clustering or refractory interval. Compare count variance to the mean across comparable windows and inspect correlations across windows before trusting it. Those checks can reject a simple Poisson model but cannot establish all its assumptions from finite data.

## 5.3 Choose a counting or waiting-time view

For a deadline question use the count by that deadline; for the time since a state transition use gap survival. If arrival rates depend on system state, the homogeneous Poisson process may describe an external input but generally not the resulting state-dependent output. Keep the randomness in the arrival process separate from randomness in the service mechanism.

## Original practice

**Q.** With p=1/5, what is the chance that slot 5 has the first capture, given no capture in slots 1–3? **A.** Slot 4 must fail and slot 5 succeed, so the answer is 4/25, not 1/5.

**Q.** An arrival stream averages 2 events per minute and emits events only in bursts of 2. Does that rate imply a 2e^(−2) probability of exactly one event in a minute? **A.** No. For a model with simultaneous pairs the one-event probability is zero. Mean rate does not specify the count law.
