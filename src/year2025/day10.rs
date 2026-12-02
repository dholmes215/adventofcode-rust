//
// Copyright (c) 2025 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use nalgebra::DMatrix;
use regex::Regex;

type LightSet = u16;
const EMPTY_LIGHTSET: LightSet = 0u16;

#[derive(Debug)]
struct Machine<'a> {
    line: &'a str,
    lights: LightSet,
    buttons: Vec<LightSet>,
    buttons_matrix: DMatrix<i16>,
    joltages: Vec<u16>,
}

impl<'a> Machine<'a> {
    fn solve_part1(&self) -> u32 {
        let mut best: Option<u32> = None;
        for mut i in 1..2u32.pow(self.buttons.len() as u32) {
            let mut button_idx_bits = i;
            let mut combined_buttons = EMPTY_LIGHTSET;

            // Iterate button indexes
            for bit_idx in 0..16 {
                let present = button_idx_bits & 1 == 1;
                if present {
                    combined_buttons ^= self.buttons[bit_idx];
                }
                button_idx_bits >>= 1;
                if button_idx_bits == 0 {
                    break;
                }
            }
            if combined_buttons == self.lights {
                let count = i.count_ones();
                best = match best {
                    Some(b) => Some(b.min(count)),
                    None => Some(count),
                };
            }
        }
        best.unwrap()
    }

    fn solve_part2(&self) -> u32 {
        let mut best: Option<u32> = None;

        print_matrix(&self.buttons_matrix);

        // Convert to reduced row echelon form
        // self.buttons_matrix

        best.unwrap()
    }
}

impl<'a> From<&'a str> for Machine<'a> {
    fn from(line: &'a str) -> Self {
        let input_regex = Regex::new(r"\[(.+)] (.+) \{(.+)}").unwrap();
        let (_, [a, b, c]) = input_regex.captures(line).unwrap().extract();

        let mut lights = EMPTY_LIGHTSET;
        for (i, c) in a.chars().enumerate() {
            set_bit(&mut lights, i, c == '#');
        }

        let mut joltages = c.split(',').map(|s| s.parse::<u16>().unwrap()).collect_vec();

        let buttons = buttons_from_str(b);

        let mut buttons_matrix = DMatrix::from_element(c.split(',').count(), buttons.len(), 0i16);
        // Each joltage is a row
        // Each button is a column
        for (col, button_str) in b.split(' ').enumerate() {
            let button_str = &button_str[1..button_str.len() - 1];
            for joltage_idx in button_str.split(',').map(|s| s.parse::<i16>().unwrap()) {
                buttons_matrix[(joltage_idx as usize, col)] = 1;
            }
        }

        Machine {
            line,
            lights,
            buttons,
            buttons_matrix,
            joltages,
        }
    }
}

fn set_bit(val: &mut u16, idx: usize, set: bool) -> () {
    if set {
        *val |= 1 << idx;
    } else {
        *val &= !(1 << idx);
    }
}

fn get_bit(val: &u16, idx: usize) -> bool {
    (val & (1 << idx)) != 0
}

fn add_joltages(lhs: [u16; 10], rhs: [u16; 10]) -> [u16; 10] {
    lhs.iter()
        .zip(rhs)
        .map(|(a, b)| a + b)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn button_from_str(s: &str) -> LightSet {
    let mut output = EMPTY_LIGHTSET;
    for num in s[1..s.len() - 1].split(',') {
        set_bit(&mut output, num.parse::<usize>().unwrap(), true);
    }
    output
}

fn buttons_from_str(s: &str) -> Vec<LightSet> {
    s.split(' ').map(button_from_str).collect_vec()
}

fn print_matrix(matrix: &DMatrix<i16>) {
    for r in 0..matrix.nrows() {
        for c in 0..matrix.ncols() {
            print!("{:3}", matrix[(r, c)]);
        }
        println!();
    }
}

pub fn day10(input: &str) -> SolutionResult {
    let lines = input.lines();
    let machines = lines.map(Machine::from).collect::<Vec<_>>();

    let a = machines.iter().map(Machine::solve_part1).sum::<u32>();

    println!(
        "Highest Joltage: {}",
        machines
            .iter()
            .map(|m| m.joltages.iter().max().unwrap())
            .max()
            .unwrap()
    );

    for (i, m) in machines.iter().enumerate() {
        println!("Machine {}: {} buttons, {} joltages", i, m.buttons.len(), m.joltages.len());
    }

    machines[0].solve_part2();

    let b = machines.iter().map(Machine::solve_part2).sum::<u32>();

    SolutionResult {
        a: a.to_string(),
        b: b.to_string(),
    }
}
