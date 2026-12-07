//
// Copyright (c) 2026 David Holmes (dholmes at dholmes dot us)
//
// Distributed under the Boost Software License, Version 1.0. (See accompanying
// file LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)
//

use adventofcode_rust::aoc::*;
use itertools::{min, Itertools};
use std::collections::BTreeMap;

fn is_corner(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> bool {
    connections[&light].len() == 2
}

fn is_edge(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> bool {
    connections[&light].len() == 3
}

fn is_interior(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> bool {
    connections[&light].len() == 4
}

fn corner_neighbors(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> Vec<u32> {
    connections[&light]
        .iter()
        .filter(|&c| is_corner(connections, *c))
        .cloned()
        .collect()
}

fn edge_neighbors(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> Vec<u32> {
    connections[&light]
        .iter()
        .filter(|&c| is_edge(connections, *c))
        .cloned()
        .collect()
}

fn interior_neighbors(connections: &BTreeMap<u32, Vec<u32>>, light: u32) -> Vec<u32> {
    connections[&light]
        .iter()
        .filter(|&c| is_interior(connections, *c))
        .cloned()
        .collect()
}

fn rotate_clockwise(grid: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let mut out = vec![vec![0; grid.len()]; grid.len()];

    for y in 0..grid.len() {
        for x in 0..grid.len() {
            out[x][grid.len() - y - 1] = grid[y][x];
        }
    }

    out
}

fn flip_x(grid: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let mut out = vec![vec![0; grid.len()]; grid.len()];

    for y in 0..grid.len() {
        for x in 0..grid.len() {
            out[y][x] = grid[y][grid.len() - x - 1];
        }
    }

    out
}

fn flip_y(grid: &Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    let mut out = vec![vec![0; grid.len()]; grid.len()];

    for y in 0..grid.len() {
        for x in 0..grid.len() {
            out[y][x] = grid[grid.len() - y - 1][x];
        }
    }

    out
}

type ThreeCoords = ((usize, usize), (usize, usize), (usize, usize));

fn find_lights(grid: &Vec<Vec<u32>>) -> ThreeCoords {
    let width = grid.len();
    let mut out = ((0, 0), (0, 0), (0, 0));
    for (x, y) in (0..width).cartesian_product(0..width) {
        if grid[y][x] == 1 {
            out.0 = (x, y);
        }
        if grid[y][x] == 2 {
            out.1 = (x, y);
        }
        if grid[y][x] == 3 {
            out.2 = (x, y);
        }
    }
    out
}

fn shift_origin(coords: ThreeCoords) -> ThreeCoords {
    let xmin = *min([coords.0 .0, coords.1 .0, coords.2 .0].iter()).unwrap();
    let ymin = *min([coords.0 .1, coords.1 .1, coords.2 .1].iter()).unwrap();
    (
        (coords.0 .0 - xmin, coords.0 .1 - ymin),
        (coords.1 .0 - xmin, coords.1 .1 - ymin),
        (coords.2 .0 - xmin, coords.2 .1 - ymin),
    )
}

fn try_solve_part2(modified_grid: &Vec<Vec<u32>>) -> Option<(usize, usize)> {
    let light1 = (47usize, 30usize);
    let light2 = (29usize, 59usize);
    let light3 = (56usize, 35usize);

    let lights = (light1, light2, light3);
    let shifted_lights = shift_origin(lights);

    let (found1, found2, found3) = find_lights(&modified_grid);
    let shifted_found = shift_origin((found1, found2, found3));

    if shifted_lights == shifted_found {
        // This is the correct rotation and flipping of the grid for the solution
        let shift_x = light1.0 - found1.0;
        let shift_y = light1.1 - found1.1;

        let width = modified_grid.len();
        for (x, y) in (0..width).cartesian_product(0..width) {
            if modified_grid[y][x] == 2026 {
                return Some((x + shift_x, y + shift_y));
            }
        }
        unreachable!();
    }

    None
}

pub fn day06(input: &str) -> SolutionResult {
    let mut connections: BTreeMap<u32, Vec<u32>> = BTreeMap::new();

    for line in input.trim().lines() {
        let (l, r) = line.split_once('-').unwrap();
        let l = l.parse::<u32>().unwrap();
        for r in r.split(',').map(|x| x.parse::<u32>().unwrap()) {
            connections.entry(l).or_insert(Vec::new()).push(r);
            connections.entry(r).or_insert(Vec::new()).push(l);
        }
    }

    let light_count = connections.len();
    let width = light_count.isqrt();

    let corners = connections
        .keys()
        .filter(|n| is_corner(&connections, **n))
        .collect_vec();

    let mut top = Vec::new();
    let start = *corners[0];
    top.push(start);
    let next = edge_neighbors(&connections, start)[0];
    top.push(next);

    for i in 2..width - 1 {
        let last = top[i - 1];
        let before_last = top[i - 2];
        let next = *edge_neighbors(&connections, last)
            .iter()
            .filter(|&&n| n != before_last)
            .next()
            .unwrap();
        top.push(next);
    }

    top.push(corner_neighbors(&connections, *top.last().unwrap())[0]);

    assert_eq!(top.len(), width);

    // Build out second row
    let mut second_row = vec![0; width];
    second_row.resize(width, 0);
    second_row[0] = *edge_neighbors(&connections, top[0])
        .iter()
        .filter(|&&n| n != top[1])
        .next()
        .unwrap();
    for i in 1..width - 1 {
        second_row[i] = interior_neighbors(&connections, top[i])
            .first()
            .unwrap()
            .clone();
    }
    second_row[width - 1] = *edge_neighbors(&connections, top[width - 1])
        .iter()
        .filter(|&&n| n != top[width - 2])
        .next()
        .unwrap();

    // Build out all remaining rows
    let mut grid = vec![top, second_row];
    grid.resize(width, vec![0; width]);

    for y in 2..width {
        grid[y][0] = *connections[&grid[y - 1][0]]
            .iter()
            .filter(|&n| n != &grid[y - 2][0] && n != &grid[y - 1][1])
            .next()
            .unwrap();

        for x in 1..width - 1 {
            grid[y][x] = *connections[&grid[y - 1][x]]
                .iter()
                .filter(|&n| {
                    n != &grid[y - 2][x] && n != &grid[y - 1][x - 1] && n != &grid[y - 1][x + 1]
                })
                .next()
                .unwrap();
        }

        grid[y][width - 1] = *connections[&grid[y - 1][width - 1]]
            .iter()
            .filter(|&n| n != &grid[y - 2][width - 1] && n != &grid[y - 1][width - 2])
            .next()
            .unwrap();
    }

    let mid = width / 2;
    let a = grid[mid][mid].to_string();

    let mut rotated = grid.clone();

    let mut found_b = None;
    while found_b.is_none() {
        rotated = rotate_clockwise(&rotated);
        let flipped_x = flip_x(&rotated);
        let flipped_y = flip_y(&rotated);
        let flipped_xy = flip_y(&flipped_x);

        let found = try_solve_part2(&rotated);
        if found.is_some() {
            found_b = found;
            break;
        }
        let found = try_solve_part2(&flipped_x);
        if found.is_some(){
            found_b = found;
            break;
        }
        let found = try_solve_part2(&flipped_y);
        if found.is_some(){
            found_b = found;
            break;
        }
        let found = try_solve_part2(&flipped_xy);
        if found.is_some(){
            found_b = found;
            break;
        }
    }

    let found_b = found_b.unwrap();
    let b = format!("{},{}", found_b.0, found_b.1);

    SolutionResult { a, b }
}
