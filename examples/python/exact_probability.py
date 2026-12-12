"""Exact, finite probability via integer weights; no simulation or dependencies."""
from collections.abc import Iterable, Sequence
from fractions import Fraction


def _validate(weights: Sequence[int]) -> None:
    if not weights or any(type(w) is not int or w < 0 for w in weights):
        raise ValueError("weights must be a nonempty sequence of nonnegative integers")
    if not any(weights):
        raise ValueError("at least one weight must be positive")


def convolve(a: Sequence[int], b: Sequence[int]) -> list[int]:
    """Integer weights for a sum of independent variables indexed from zero."""
    _validate(a)
    _validate(b)
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return out


def success_count(trials: Iterable[tuple[int, int]]) -> list[int]:
    """Coefficient k of the product of (failure + success*z) for each trial."""
    coefficients = [1]
    for failure, success in trials:
        coefficients = convolve(coefficients, (failure, success))
    return coefficients


def conditional(weights: Sequence[int], event: Sequence[bool], evidence: Sequence[bool]) -> Fraction:
    """Exact posterior weight of event among outcomes consistent with evidence."""
    _validate(weights)
    if not len(weights) == len(event) == len(evidence):
        raise ValueError("all three sequences must have the same length")
    denominator = sum(w for w, seen in zip(weights, evidence) if seen)
    if denominator == 0:
        raise ValueError("cannot condition on zero-weight evidence")
    numerator = sum(w for w, yes, seen in zip(weights, event, evidence) if yes and seen)
    return Fraction(numerator, denominator)


def main() -> None:
    weights = success_count([(1, 1), (2, 1), (1, 3)])
    print("Three independent checks: count weights " + ", ".join(map(str, weights)))
    print(f"P(at least two successes) = {Fraction(sum(weights[2:]), sum(weights))}")
    # Joint outcomes: pass/silent, pass/alarm, fault/silent, fault/alarm.
    posterior = conditional([90, 10, 12, 8], [False, False, True, True],
                            [False, True, False, True])
    print(f"P(fault | alarm) = {posterior}")


if __name__ == "__main__":
    main()
