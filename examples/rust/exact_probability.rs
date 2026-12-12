//! Exact finite probability via integer weights. Operations fail on u128 overflow.

fn validate(weights: &[u128]) -> Result<(), &'static str> {
    if weights.iter().any(|&w| w > 0) {
        Ok(())
    } else {
        Err("at least one weight must be positive")
    }
}

fn convolve(a: &[u128], b: &[u128]) -> Result<Vec<u128>, &'static str> {
    validate(a)?;
    validate(b)?;
    let len = a.len().checked_add(b.len() - 1).ok_or("length overflow")?;
    let mut out = vec![0_u128; len];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let term = x.checked_mul(y).ok_or("weight overflow")?;
            out[i + j] = out[i + j].checked_add(term).ok_or("weight overflow")?;
        }
    }
    Ok(out)
}

fn success_count(trials: &[(u128, u128)]) -> Result<Vec<u128>, &'static str> {
    let mut weights = vec![1];
    for &(failure, success) in trials {
        weights = convolve(&weights, &[failure, success])?;
    }
    Ok(weights)
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn conditional(weights: &[u128], event: &[bool], evidence: &[bool])
    -> Result<(u128, u128), &'static str>
{
    validate(weights)?;
    if weights.len() != event.len() || event.len() != evidence.len() {
        return Err("all three slices must have the same length");
    }
    let (mut n, mut d) = (0_u128, 0_u128);
    for ((&w, &yes), &seen) in weights.iter().zip(event).zip(evidence) {
        if seen {
            d = d.checked_add(w).ok_or("weight overflow")?;
            if yes {
                n = n.checked_add(w).ok_or("weight overflow")?;
            }
        }
    }
    if d == 0 {
        return Err("cannot condition on zero-weight evidence");
    }
    let g = gcd(n, d);
    Ok((n / g, d / g))
}

fn main() -> Result<(), &'static str> {
    let weights = success_count(&[(1, 1), (2, 1), (1, 3)])?;
    let shown = weights.iter().map(u128::to_string).collect::<Vec<_>>().join(", ");
    println!("Three independent checks: count weights {shown}");
    let (n, d) = conditional(&weights, &[false, false, true, true], &[true; 4])?;
    println!("P(at least two successes) = {n}/{d}");
    // Joint outcomes: pass/silent, pass/alarm, fault/silent, fault/alarm.
    let (n, d) = conditional(&[90, 10, 12, 8], &[false, false, true, true],
                             &[false, true, false, true])?;
    println!("P(fault | alarm) = {n}/{d}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_matches_weighted_paths() {
        let choices = [(0, 1), (1, 0), (1, 1), (1, 2), (2, 1), (2, 2)];
        for n in 0..=4_u32 {
            for encoded in 0..6_usize.pow(n) {
                let trials: Vec<_> = (0..n).map(|i| choices[encoded / 6_usize.pow(i) % 6]).collect();
                let mut oracle = vec![0; n as usize + 1];
                for mask in 0..(1_u32 << n) {
                    let path = trials.iter().enumerate().map(|(i, &(f, s))|
                        if (mask >> i) & 1 == 0 { f } else { s }).product::<u128>();
                    oracle[mask.count_ones() as usize] += path;
                }
                assert_eq!(success_count(&trials).unwrap(), oracle);
            }
        }
        assert_eq!(convolve(&[1, 0, 3], &[2, 5, 0, 1]).unwrap(), [2, 5, 6, 16, 0, 3]);
    }

    #[test]
    fn conditional_matches_replicated_outcomes() {
        for encoded in 1..81_usize {
            let table: Vec<_> = (0..4).map(|i| (encoded / 3_usize.pow(i) % 3) as u128).collect();
            let population: Vec<_> = (0..4).flat_map(|i| (0..table[i]).map(move |_| i)).collect();
            for e in 0..16 {
                for giv in 0..16 {
                    let event: Vec<_> = (0..4).map(|i| e & (1 << i) != 0).collect();
                    let evidence: Vec<_> = (0..4).map(|i| giv & (1 << i) != 0).collect();
                    let kept: Vec<_> = population.iter().filter(|&&i| evidence[i]).collect();
                    let result = conditional(&table, &event, &evidence);
                    if kept.is_empty() {
                        assert!(result.is_err());
                    } else {
                        let hits = kept.iter().filter(|&&&i| event[i]).count() as u128;
                        let (n, d) = result.unwrap();
                        assert_eq!(n * kept.len() as u128, d * hits);
                        assert_eq!(gcd(n, d), 1);
                    }
                }
            }
        }
    }

    #[test]
    fn unsupported_inputs_fail() {
        assert!(success_count(&[(0, 0)]).is_err());
        assert!(success_count(&[(u128::MAX, 1), (2, 1)]).is_err());
        assert!(convolve(&[1, u128::MAX], &[1, 1]).is_err());
        assert!(conditional(&[u128::MAX, 1], &[false; 2], &[true; 2]).is_err());
        assert!(conditional(&[1], &[true, false], &[true]).is_err());
    }
}
