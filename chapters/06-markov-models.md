# 6. Predicting a system from its current state

A useful Markov state retains enough history to make predictions without explicitly revisiting the past. It may be the queue length, an operating mode, or a combination. Choosing what to remember is part of modeling, not a consequence of drawing a graph.

## 6.1 Step-by-step transitions

For a time-homogeneous discrete chain, `P[i,j]` is the conditional probability that the next state is j given current state i, regardless of earlier states. Each row sums to one. A row distribution μ advances to μP, and entry (i,j) of P^n sums the probabilities of all n-step paths from i to j. This follows by conditioning on the intermediate state, not by multiplying just the most likely path.

**Why and when.** Use a step model when observations are indexed by events or clock ticks. A running repair process with highly duration-dependent completion probability may need elapsed repair age in its state. The label “repairing” alone is not guaranteed to be Markov.

**Worked example.** From a normal state N, a unit stays normal with probability 3/4; from a degraded state D, it goes normal with probability 1/2. Starting in N, the probability of N at step 2 is `(3/4)^2+(1/4)(1/2)=11/16`. The second term is the path through D, which direct self-loop counting would miss.

## 6.2 Identify return classes and clock structure

State j is reachable from i if some finite path of positive transition probabilities connects them. Mutual reachability partitions states into communicating classes. A class is closed when no edge leaves it. In a finite chain, every state in a closed communicating class is recurrent; all states outside such classes are transient. In infinite models, closedness and irreducibility alone do not distinguish positive recurrence, null recurrence and transience.

The period is the greatest common divisor of the positive lengths of paths from a state back to itself. All states in one communicating class share the period. A self-loop in an irreducible class makes that class aperiodic. Use this test before claiming that a probability distribution converges rather than oscillates.

**Worked example.** If three states form a deterministic directed triangle, every state is recurrent with period 3. Adding a self-loop of positive probability at one state while preserving the triangle edges makes all three states aperiodic. Simply adding states to the diagram would not have this effect.

## 6.3 Compute long-run occupancy without assuming convergence

Solve `πP=π` and `Σπ_i=1` for a stationary distribution. A finite irreducible chain has one such vector; aperiodicity additionally gives convergence to it from every starting distribution. A periodic chain can still have stationary probabilities and long-run time fractions. With multiple closed classes, stationary distributions can depend on which class or mixture you select, and the initial state affects the eventual class.

For the normal/degraded chain, steady-state flow balance gives `π_N/4=π_D/2`, hence `π_N=2/3`. It is not correct to infer this from the 3/4 self-loop alone. Start in D and the first-step distribution differs from π, even though the chain eventually converges.

**When to use it.** Apply stationary occupancy for a sustained operating regime. An incident measured only over its first few steps needs the transient distribution. Detailed balance can simplify the calculation for reversible chains, but global balance does not require paired fluxes to be equal.

## 6.4 Solve for the destination and the time separately

Choose target sets and define their boundary values before using first-step conditioning. For probability of hitting A before B, set h=1 on A, h=0 on B and solve `h_i=Σ_j P[i,j]h_j` elsewhere. For mean steps to A∪B, set m=0 on the union and solve `m_i=1+Σ_j P[i,j]m_j` off it. The usual finite linear solves are unique when all interior states are transient relative to the boundary. A closed interior class may give a nonunique unqualified probability equation or an infinite mean, so inspect the graph first.

**Worked example.** Each attempt at state S succeeds with probability 1/4, terminates in failure with probability 1/8, and otherwise returns to S. Success probability h solves `h=1/4+(5/8)h` and is 2/3. The mean attempts to either termination is `1/(3/8)=8/3`. These are distinct outputs even though they use the same transition mechanism.

## 6.5 Separate jump decisions from continuous holding times

In a finite continuous-time Markov chain, off-diagonal generator entries q_ij are nonnegative jump rates. Put `q_ii=−Σ_(j≠i) q_ij`. In i, the holding time is exponential with rate `r_i=−q_ii`; when it ends, the next state is j with probability `q_ij/r_i` if r_i>0. If r_i=0, i has no departure and the division is undefined. Rates have inverse-time units; generator entries are not probabilities.

Use `πQ=0` for steady-state time occupancy, with normalization. For two states with A→B rate 2 and B→A rate 1, the embedded jump chain alternates, so half of the jumps arrive at each state. But holding times have means 1/2 in A and 1 in B. Balancing `2π_A=π_B` gives time occupancies 1/3 and 2/3. A count of visits would answer the wrong question.

## 6.6 Pick the calculation that matches the measurement

Check first that the state is sufficient. Next draw positive-probability edges and detect closed classes and periodicity. Then choose transient, stationary, hitting-probability, or mean-time equations. For continuous models specify whether observation is at event times or arbitrary clock times.

## Original practice

**Q.** A two-state chain flips states every step and starts at state 0. Does P(X_n=0) converge to 1/2? **A.** No. The chain has stationary distribution (1/2,1/2), but visits to state 0 occur at all even steps and no odd steps.

**Q.** Suppose the probability of terminating on each attempt in the earlier example drops from 3/8 to 3/16, while the success-to-failure odds per termination remain 2:1. What changes? **A.** The eventual success probability stays 2/3; mean attempts doubles to 16/3.
