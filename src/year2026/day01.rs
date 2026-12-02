//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use std::collections::HashMap;

pub fn day01(input: &str) -> SolutionResult {
    let sorted_count_id_pairs = input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .sorted()
        .dedup_with_count()
        .sorted()
        .map(|(_, id)| id)
        .collect_vec();

    let a = sorted_count_id_pairs
        .iter()
        .rev()
        .take(3)
        .product::<i64>()
        .to_string();

    let b = sorted_count_id_pairs
        .iter()
        .take(3)
        .product::<i64>()
        .to_string();

    SolutionResult { a, b }
}
