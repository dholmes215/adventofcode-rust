//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;

fn test_min_instruction_count(barcode: &Vec<char>, candidate_len: usize) -> bool {
    let mut candidate_instructions: Vec<char> = Vec::new();
    candidate_instructions.resize(candidate_len, '?');
    for idx in 0..candidate_len {
        for chunk in barcode.chunks(candidate_len) {
            if idx >= chunk.len() {
                continue;
            }

            let mut candidate_instruction = &mut candidate_instructions[idx];
            if *candidate_instruction == '?' {
                *candidate_instruction = chunk[idx];
            } else if chunk[idx] != '?' && *candidate_instruction != chunk[idx] {
                return false;
            }
        }
    }

    true
}

fn min_instructions(barcode: &str) -> usize {
    let barcode = barcode.chars().collect_vec();
    for candidate_len in 1..=barcode.len() {
        if test_min_instruction_count(&barcode, candidate_len) {
            return candidate_len;
        }
    }

    unreachable!()
}

pub fn day04(input: &str) -> SolutionResult {
    let barcodes = input.lines().collect_vec();
    let long_barcode = barcodes.iter().flat_map(|&x| x.chars()).collect::<String>();

    let a = barcodes
        .into_iter()
        .map(min_instructions)
        .sum::<usize>()
        .to_string();
    let b = min_instructions(&long_barcode).to_string();

    SolutionResult { a, b }
}
