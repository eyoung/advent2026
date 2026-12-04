use std::collections::HashSet;


static TEST_INPUT: &[i32] = &[
57,
55,
57,
76,
78,
57,
45,
43,
78,
43,
76,
43,
78,
57,
45,
57,
76,
43,
43,
];

fn most_common(input: &[i32]) -> HashSet<i32> {
    let counts = input.iter().fold(std::collections::HashMap::new(), |mut acc, &x| {
        *acc.entry(x).or_insert(0) += 1;
        acc
    });
    let mut counts_vec: Vec<_> = counts.into_iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    counts_vec.into_iter().map(|(k, _)| k).take(3).collect()
}

fn least_common(input: &[i32]) -> HashSet<i32> {
    let counts = input.iter().fold(std::collections::HashMap::new(), |mut acc, &x| {
        *acc.entry(x).or_insert(0) += 1;
        acc
    });
    let mut counts_vec: Vec<_> = counts.into_iter().collect();
    counts_vec.sort_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
    counts_vec.into_iter().map(|(k, _)| k).take(3).collect()
}

pub(crate) fn solve(input: &[i32]) -> i32 {
    most_common(input).iter().product()
}

pub fn solve_least_common(input: &[i32]) -> i32 {
    least_common(input).iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_most_3_common() {
    

        let expected = HashSet::from([76, 57, 43]);
        assert_eq!(expected, most_common(TEST_INPUT));
    }

    #[test]
    fn test_total_multi() {
        let total = solve(TEST_INPUT);
        assert_eq!(186276, total);
    }

    #[test]
    fn test_least_common() {
        let expected = HashSet::from([45, 55, 78]);
        assert_eq!(expected, least_common(TEST_INPUT));
    }

}
