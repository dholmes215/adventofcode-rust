//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashMap;

struct RelativePos<'a> {
    offset: Vec2<i64>,
    other: &'a str,
}

struct InputMaps<'a> {
    known_locations: HashMap<&'a str, Vec2<i64>>,
    relative_locations: HashMap<&'a str, RelativePos<'a>>,
    between_locations: HashMap<&'a str, (&'a str, &'a str)>,
}

fn parse_input(input: &str) -> InputMaps {
    let lines = input.lines().collect_vec();

    let mut known_locations = HashMap::new();
    let mut relative_locations = HashMap::new();
    let mut between_locations = HashMap::new();

    for line in lines {
        let at_regex = Regex::new(r"(.+) is at (.+),(.+)").unwrap();
        let from_regex = Regex::new(r"(.+) is (.+),(.+) from (.+)").unwrap();
        let between_regex = Regex::new(r"(.+) is between (.+) and (.+)").unwrap();
        if let Some(captures) = at_regex.captures(line) {
            let (_, [location, x, y]) = captures.extract();
            known_locations.insert(
                location,
                Vec2::from_tuple((x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())),
            );
        } else if let Some(captures) = from_regex.captures(line) {
            let (_, [location, x, y, other]) = captures.extract();
            let offset = Vec2::new(x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
            relative_locations.insert(location, RelativePos { offset, other });

            // Also invert this location
            let inverted_offset = Vec2::new(-x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
            relative_locations.insert(
                other,
                RelativePos {
                    offset: inverted_offset,
                    other: location,
                },
            );
        } else if let Some(captures) = between_regex.captures(line) {
            let (_, [location, other_a, other_b]) = captures.extract();
            between_locations.insert(location, (other_a, other_b));
        }
    }

    InputMaps {
        known_locations,
        relative_locations,
        between_locations,
    }
}

pub fn day07(input: &str) -> SolutionResult {
    let mut input_maps = parse_input(input);

    let mut stop = false;
    while !stop {
        stop = true;
        let mut locations_to_remove = vec![];
        for (&id, &RelativePos { offset, other }) in &input_maps.relative_locations {
            if let Some(&location) = input_maps.known_locations.get(other) {
                input_maps.known_locations.insert(id, location + offset);
                locations_to_remove.push(id);
            }
        }
        if !locations_to_remove.is_empty() {
            stop = false;
        }
        for &id in &locations_to_remove {
            input_maps.relative_locations.remove(id);
            println!("Removed relative location {id}");
        }
        locations_to_remove.clear();

        for (&id, &(other_a, other_b)) in &input_maps.between_locations {
            if let Some(&a) = input_maps.known_locations.get(&other_a) {
                if let Some(&b) = input_maps.known_locations.get(&other_b) {
                    let this_location = Vec2::new((a.x + b.x) / 2, (a.y + b.y) / 2);
                    input_maps.known_locations.insert(id, this_location);
                    locations_to_remove.push(id);
                }
            }
        }
        if !locations_to_remove.is_empty() {
            stop = false;
        }
        for &id in &locations_to_remove {
            input_maps.between_locations.remove(id);
            println!("Removed between location {id}");
        }
    }

    let shovel_location = input_maps.known_locations["SHOVEL"];
    let a = format!("{},{}", shovel_location.x, shovel_location.y).to_string();

    let x_location = input_maps.known_locations["X"];
    let b = format!("{},{}", x_location.x, x_location.y).to_string();

    SolutionResult { a, b }
}
