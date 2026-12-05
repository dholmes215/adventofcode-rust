//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn str_to_button(str: &str) -> Button {
    let str = str.trim_start_matches('[').trim_end_matches(']');

    if str == "oct" {
        return Button::Octal;
    }
    if str == "bksp" {
        return Button::Backspace;
    }
    if str.starts_with('/') {
        return Button::Divide(str.trim_start_matches('/').parse::<u64>().unwrap());
    }
    if str.starts_with('*') {
        return Button::Multiply(str.trim_start_matches('*').parse::<u64>().unwrap());
    }
    if str.contains("->") {
        let (l, r) = str.split("->").collect_tuple::<(_, _)>().unwrap();
        return Button::Replace(l.parse::<u64>().unwrap(), r.parse::<u64>().unwrap());
    }
    Button::Append(str.parse::<u64>().unwrap())
}

fn press_button_unchecked(display: u64, button: &Button) -> u64 {
    match button {
        Button::Append(n) => display * 10 + n,
        Button::Multiply(n) => display * n,
        Button::Divide(n) => display / n,
        Button::Replace(l, r) => {
            let mut string = display.to_string();
            string
                .replace(l.to_string().as_str(), r.to_string().as_str())
                .parse::<u64>()
                .unwrap()
        }
        Button::Octal => format!("{:o}", display).parse::<u64>().unwrap(),
        Button::Backspace => display / 10,
    }
}

fn press_button(display: u64, button: &Button) -> u64 {
    let unchecked = press_button_unchecked(display, button);
    if unchecked >= 10000 {
        display
    } else {
        unchecked
    }
}

fn press_all_buttons_for_all(all_displays: &[u64], all_buttons: &[Button]) -> Vec<u64> {
    let mut results = Vec::new();

    for &display in all_displays {
        for b in all_buttons {
            results.push(press_button(display, &b));
        }
    }

    results.sort();
    results.dedup();
    results
}

fn press_until_all_numbers_found(all_displays: &[u64], all_buttons: &[Button]) -> Vec<u64> {
    let mut cumulative_results = all_displays.to_vec();
    let size_before = cumulative_results.len();

    cumulative_results.extend_from_slice(&press_all_buttons_for_all(
        &cumulative_results.clone(),
        all_buttons,
    ));
    cumulative_results.sort();
    cumulative_results.dedup();

    let size_after = cumulative_results.len();
    if size_before == size_after {
        return cumulative_results;
    }

    press_until_all_numbers_found(&cumulative_results, all_buttons)
}

pub fn day05(input: &str) -> SolutionResult {
    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(str_to_button)
        .collect_vec();

    let one_button_press_results = press_all_buttons_for_all(&[0u64], &buttons);
    let two_button_press_results = press_all_buttons_for_all(&one_button_press_results, &buttons);
    let three_button_press_results = press_all_buttons_for_all(&two_button_press_results, &buttons);

    let mut reachable_numbers = Vec::new();
    reachable_numbers.push(0);
    reachable_numbers.extend_from_slice(&one_button_press_results);
    reachable_numbers.extend_from_slice(&two_button_press_results);
    reachable_numbers.extend_from_slice(&three_button_press_results);
    reachable_numbers.sort();
    reachable_numbers.dedup();
    let a = reachable_numbers.iter().sum::<u64>().to_string();

    let reachable_numbers = press_until_all_numbers_found(&reachable_numbers, &buttons);
    let b = reachable_numbers.iter().sum::<u64>().to_string();

    SolutionResult { a, b }
}
