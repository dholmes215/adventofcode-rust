//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use std::iter;

fn distance((from, to): (char, char)) -> u32 {
    match (from, to) {
        ('r', 'o') => 1,
        ('r', 'y') => 2,
        ('r', 'g') => 3,
        ('r', 'b') => 4,
        ('r', 'v') => 5,
        ('r', 'r') => 6,
        ('o', 'y') => 1,
        ('o', 'g') => 2,
        ('o', 'b') => 3,
        ('o', 'v') => 4,
        ('o', 'r') => 5,
        ('o', 'o') => 6,
        ('y', 'g') => 1,
        ('y', 'b') => 2,
        ('y', 'v') => 3,
        ('y', 'r') => 4,
        ('y', 'o') => 5,
        ('y', 'y') => 6,
        ('g', 'b') => 1,
        ('g', 'v') => 2,
        ('g', 'r') => 3,
        ('g', 'o') => 4,
        ('g', 'y') => 5,
        ('g', 'g') => 6,
        ('b', 'v') => 1,
        ('b', 'r') => 2,
        ('b', 'o') => 3,
        ('b', 'y') => 4,
        ('b', 'g') => 5,
        ('b', 'b') => 6,
        ('v', 'r') => 1,
        ('v', 'o') => 2,
        ('v', 'y') => 3,
        ('v', 'g') => 4,
        ('v', 'b') => 5,
        ('v', 'v') => 6,
        _ => panic!("Invalid chars: {}, {}", from, to),
    }
}

fn color_key(input: &char) -> u8 {
    match (input) {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("Invalid char"),
    }
}

pub fn day02(input: &str) -> SolutionResult {
    let instructions = iter::once('r')
        .chain(input.trim_ascii().chars())
        .collect_vec();
    let mut sorted_instructions = instructions.clone();
    sorted_instructions.sort_by_key(color_key);

    let a = instructions
        .into_iter()
        .tuple_windows::<(_, _)>()
        .map(distance)
        .sum::<u32>()
        .to_string();
    let b = sorted_instructions
        .into_iter()
        .tuple_windows::<(_, _)>()
        .map(distance)
        .sum::<u32>()
        .to_string();

    SolutionResult { a, b }
}
