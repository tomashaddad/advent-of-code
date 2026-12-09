use std::collections::HashMap;

use crate::problem::Day;

pub struct Code;

impl Day for Code {
    fn part1(&self, input: &str) -> String {
        let mut test = input
            .lines()
            .flat_map(|line| line.parse::<i32>())
            .fold(HashMap::new(), |mut acc, val| {
                let total = acc.entry(val).or_insert(0);
                *total += 1;
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();

        test.sort_by(|a, b| b.1.cmp(&a.1));

        test.iter().take(3).fold(1, |acc, v| acc * v.0).to_string()
    }

    fn part2(&self, input: &str) -> String {
        todo!();
    }
}
