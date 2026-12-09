//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::Itertools;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Ord, Eq, PartialOrd, PartialEq)]
struct RelativePos<'a> {
    offset: Vec2<i64>,
    other: &'a str,
}

struct InputMaps<'a> {
    known_locations: BTreeMap<&'a str, Vec2<i64>>,
    relative_locations: BTreeMap<&'a str, BTreeSet<RelativePos<'a>>>,
    between_locations: BTreeMap<&'a str, BTreeSet<(&'a str, &'a str)>>,
}

fn parse_input(input: &str) -> InputMaps {
    let lines = input.lines().collect_vec();

    let mut known_locations = BTreeMap::new();
    let mut relative_locations = BTreeMap::new();
    let mut between_locations = BTreeMap::new();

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
            let entry_vec = relative_locations.entry(location).or_insert_with(BTreeSet::new);
            entry_vec.insert(RelativePos { offset, other });

            // Also invert this location
            let inverted_offset = Vec2::new(-x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
            let entry_vec = relative_locations.entry(other).or_insert_with(BTreeSet::new);
            entry_vec.insert(RelativePos {
                offset: inverted_offset,
                other: location,
            });
        } else if let Some(captures) = between_regex.captures(line) {
            let (_, [location, other_a, other_b]) = captures.extract();
            let entry_vec = between_locations.entry(location).or_insert_with(BTreeSet::new);
            entry_vec.insert((other_a, other_b));
        }
    }

    // If two different "between" lines for the same location share one endpoint, then their other
    // endpoints equal the same location, so add a RelativePos for those two.
    for between_pos_vec in between_locations.values() {
        for (&(a1, a2), &(b1, b2)) in between_pos_vec.iter().cartesian_product(between_pos_vec) {
            let mut maybe_same_locations = None;
            if a1 == b1 {
                // a2 and b2 are the same location
                maybe_same_locations = Some((b2, b2));
            } else if a2 == b2 {
                maybe_same_locations = Some((a1, b1));
            } else if a1 == b2 {
                maybe_same_locations = Some((a2, b1));
            } else if a2 == b1 {
                maybe_same_locations = Some((a1, b2));
            }
            if let Some((a, b)) = maybe_same_locations && a != b {
                relative_locations
                    .entry(a)
                    .or_insert(BTreeSet::new())
                    .insert(RelativePos {
                        offset: Vec2::new(0, 0),
                        other: b,
                    });
                relative_locations
                    .entry(b)
                    .or_insert(BTreeSet::new())
                    .insert(RelativePos {
                        offset: Vec2::new(0, 0),
                        other: a,
                    });
            }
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
        for (&id, relative_pos_vec) in &input_maps.relative_locations {
            for relative_pos in relative_pos_vec {
                if let Some(&location) = input_maps.known_locations.get(relative_pos.other) {
                    input_maps
                        .known_locations
                        .insert(id, location + relative_pos.offset);
                    locations_to_remove.push(id);
                }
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

        for (&x_id, between_pairs_vec) in &input_maps.between_locations {
            for (other_a, other_b) in between_pairs_vec {
                if let Some(&a) = input_maps.known_locations.get(other_a) {
                    if let Some(&b) = input_maps.known_locations.get(other_b) {
                        // solve for x = (a + b) / 2
                        let this_location = Vec2::new((a.x + b.x) / 2, (a.y + b.y) / 2);
                        input_maps.known_locations.insert(x_id, this_location);
                        locations_to_remove.push(x_id);
                    } else if let Some(&x) = input_maps.known_locations.get(&x_id) {
                        // solve for b = -a + 2x
                        let b_location = Vec2::new(-a.x, -a.y) + Vec2::new(2 * x.x, 2 * x.y);
                        input_maps.known_locations.insert(other_b, b_location);
                        locations_to_remove.push(x_id);
                    }
                } else if let Some(&b) = input_maps.known_locations.get(other_b)
                    && let Some(&x) = input_maps.known_locations.get(&x_id)
                {
                    // solve for a = -b + 2x
                    let a_location = Vec2::new(-b.x, -b.y) + Vec2::new(2 * x.x, 2 * x.y);
                    input_maps.known_locations.insert(other_a, a_location);
                    locations_to_remove.push(x_id);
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

    println!(
        "Relative locations remaining: {}",
        input_maps.relative_locations.len()
    );
    println!(
        "Between locations remaining: {}",
        input_maps.between_locations.len()
    );

    for (id, locations) in input_maps.relative_locations.iter() {
        for &RelativePos { other, offset } in locations {
            println!("{id} is {offset} from {other}");
        }
    }

    for (id, locations) in input_maps.between_locations.iter() {
        for &(a, b) in locations {
            println!("{id} is between {a} and {b}");
        }
    }

    let shovel_location = input_maps.known_locations["SHOVEL"];
    let a = format!("{},{}", shovel_location.x, shovel_location.y).to_string();

    let x_location = input_maps.known_locations["X"];
    let b = format!("{},{}", x_location.x, x_location.y).to_string();

    SolutionResult { a, b }
}
