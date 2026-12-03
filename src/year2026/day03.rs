//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use std::cmp::min;

pub fn day03(input: &str) -> SolutionResult {
    let map = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    let map_size = map[0].len();
    assert_eq!(map_size, map.len()); // Map is square

    let mut count = 0;
    let mut rotated_count = 0;
    for y in 0..map_size {
        for x in 0..map_size {
            let max = min(map_size - y, map_size - x);
            for square_size in 1..max {
                if map[y][x] == '#'
                    && map[y][x + square_size] == '#'
                    && map[y + square_size][x + square_size] == '#'
                    && map[y + square_size][x] == '#'
                {
                    count += 1;
                }

                for rotation in 0..square_size {
                    if map[y][x + rotation] == '#'
                        && map[y + rotation][x + square_size] == '#'
                        && map[y + square_size][x + square_size - rotation] == '#'
                        && map[y + square_size - rotation][x] == '#'
                    {
                        rotated_count += 1;
                    }
                }
            }
        }
    }

    let a = count.to_string();
    let b = rotated_count.to_string();

    SolutionResult { a, b }
}
