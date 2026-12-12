import sys
import unittest
from fractions import Fraction
from itertools import product
from math import prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from exact_probability import conditional, convolve, success_count


class ExactProbabilityTests(unittest.TestCase):
    def test_count_matches_weighted_paths(self):
        choices = [(0, 1), (1, 0), (1, 1), (1, 2), (2, 1), (2, 2)]
        for n in range(5):
            for trials in product(choices, repeat=n):
                oracle = [0] * (n + 1)
                for outcome in product(range(2), repeat=n):
                    oracle[sum(outcome)] += prod(pair[b] for pair, b in zip(trials, outcome))
                self.assertEqual(success_count(trials), oracle)
        self.assertEqual(convolve([1, 0, 3], [2, 5, 0, 1]), [2, 5, 6, 16, 0, 3])

    def test_conditional_matches_replicated_outcomes(self):
        masks = tuple(product([False, True], repeat=4))
        for table in product(range(3), repeat=4):
            if not any(table):
                continue
            population = [i for i, w in enumerate(table) for _ in range(w)]
            for event, evidence in product(masks, repeat=2):
                kept = [i for i in population if evidence[i]]
                if kept:
                    self.assertEqual(conditional(table, event, evidence),
                                     Fraction(sum(event[i] for i in kept), len(kept)))
                else:
                    with self.assertRaises(ValueError):
                        conditional(table, event, evidence)

    def test_unsupported_inputs_fail(self):
        for trial in [(0, 0), (-1, 2), (1.0, 2)]:
            with self.assertRaises(ValueError):
                success_count([trial])
        with self.assertRaises(ValueError):
            conditional([1], [True, False], [True])


if __name__ == "__main__":
    unittest.main()
