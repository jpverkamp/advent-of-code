use std::cmp::Reverse;
use std::collections::BinaryHeap;

use itertools::Itertools;

aoc::main!(day10);

#[derive(Clone, Debug)]
struct Maze {
    width: usize,
    height: usize,
    walls: Vec<bool>,
    start: (usize, usize),
    finish: (usize, usize),
    distances: Vec<Option<usize>>,
}

impl std::fmt::Display for Maze {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            (0..self.height)
                .map(|y| (0..self.width)
                    .map(|x| if (x, y) == self.start {
                        '@'
                    } else if (x, y) == self.finish {
                        'S'
                    } else if self.walls[x + y * self.width] {
                        '#'
                    } else {
                        '.'
                    })
                    .collect::<String>())
                .join("\n")
        )
    }
}

impl Maze {
    fn load_mazes(input: &str) -> Vec<Maze> {
        let mut tiles: Vec<char> = Vec::new();
        let mut total_width = 0;
        let mut total_height = 0;

        for (y, line) in input.lines().enumerate() {
            total_height = total_height.max(y + 1);
            for (x, c) in line.chars().enumerate() {
                total_width = total_width.max(x + 1);
                tiles.push(c);
            }
        }

        // Find all solid vertical or horizontal walls (all #)
        let vertical_walls = (0..total_width)
            .filter(|x| (0..total_height).all(|y| tiles[x + y * total_width] == '#'))
            .collect_vec();

        let horizontal_walls = (0..total_height)
            .filter(|y| (0..total_width).all(|x| tiles[x + y * total_width] == '#'))
            .collect_vec();

        let mut mazes = Vec::new();

        // For each pair of solid walls (top/bottom and left/right), extract a single maze
        for (&left, &right) in vertical_walls.iter().zip(vertical_walls.iter().skip(1)) {
            for (&top, &bottom) in horizontal_walls.iter().zip(horizontal_walls.iter().skip(1)) {
                let width = right - left + 1;
                let height = bottom - top + 1;

                let mut start = (0, 0);
                let mut finish = (0, 0);
                let mut walls = Vec::new();

                for y in top..=bottom {
                    for x in left..=right {
                        match tiles[x + y * total_width] {
                            '@' => {
                                start = (x - left, y - top);
                                walls.push(false);
                            }
                            '#' => {
                                walls.push(true);
                            }
                            '.' => {
                                walls.push(false);
                            }
                            'S' => {
                                finish = (x - left, y - top);
                                walls.push(false)
                            }
                            _ => unreachable!("tile that shouldn't be in a map"),
                        }
                    }
                }

                // Calculate the minimum distances from each point to the finish
                // Start with 0 distance to finish and then, until stable
                // Find the non-wall neighbor with the minimum distance and set mine to d+1
                let mut distances = vec![None; width * height];
                distances[finish.0 + finish.1 * width] = Some(0);

                loop {
                    let mut changed = false;
                    for x in 0..width {
                        for y in 0..height {
                            if walls[x + y * width] {
                                continue;
                            }

                            if let Some(d) = [
                                distances[x + 1 + y * width],
                                distances[x - 1 + y * width],
                                distances[x + (y + 1) * width],
                                distances[x + (y - 1) * width],
                            ]
                            .iter()
                            .filter(|m| m.is_some())
                            .min()
                                && (distances[x + y * width].is_none()
                                    || distances[x + y * width].unwrap() > d.unwrap() + 1)
                            {
                                distances[x + y * width] = Some(d.unwrap() + 1);
                                changed = true;
                            }
                        }
                    }

                    if !changed {
                        break;
                    }
                }

                mazes.push(Maze {
                    width,
                    height,
                    walls,
                    start,
                    finish,
                    distances,
                });
            }
        }

        mazes
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    input
        .split("\n\n")
        .map(|maze_group| {
            // ^ For each group of mazes
            // v Find the minimum distance from start to finish in each maze
            Maze::load_mazes(maze_group)
                .iter()
                .map(|maze| maze.distances[maze.start.0 + maze.start.1 * maze.width].unwrap())
                .sum::<usize>()
        })
        .product::<usize>()
        .to_string()
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let mut score = 1;
    for maze_group in input.split("\n\n") {
        let mazes = Maze::load_mazes(maze_group);
        let start = mazes.iter().map(|maze| maze.start).collect_vec();

        // We want to run A* across all the of the mazes at once.
        // A heuristic must be an undercount on the actual answer, so take the maximum of any maze's distance to the exit
        let heuristic = |positions: &[(usize, usize)]| {
            mazes
                .iter()
                .zip(positions)
                .map(|(maze, &(x, y))| maze.distances[x + y * maze.width])
                .collect::<Option<Vec<_>>>()
                .map(|distances| distances.into_iter().max().unwrap_or(0))
        };

        // Queue will be the heuristic, distance so far, and starting points of the robots
        let mut queue = BinaryHeap::new();
        queue.push(Reverse((heuristic(&start).unwrap(), 0, start.clone())));

        // For A*, we keep track of our best way to get to each point (set of points I guess)
        // That way, if we ever get to a point by a worse way, we can ignore that branch of the search space
        let mut best = fxhash::FxHashMap::default();
        best.insert(start, 0usize);

        // Keep going until we either find a solution or the queue empties
        // Which should be impossible with the puzzle input
        let moves = loop {
            let Reverse((_, moves, positions)) = queue.pop().expect("no shared route found");

            // If the best known way to get to this point so far is better than the current state, don't keep looking down this path
            if best.get(&positions).is_some_and(|&known| moves > known) {
                continue;
            }

            // Because our heuristic is <= distance
            // As soon as we reach the solved state (all robots on finishes), this is the best solution
            if positions
                .iter()
                .zip(&mazes)
                .all(|(&position, maze)| position == maze.finish)
            {
                break moves;
            }

            // Try moving each robot in each direction
            // Any that fail to move (because walls) just stays where it was
            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let next = positions
                    .iter()
                    .zip(&mazes)
                    .map(|(&(x, y), maze)| {
                        match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                            // Valid move
                            (Some(next_x), Some(next_y))
                                if next_x < maze.width
                                    && next_y < maze.height
                                    && !maze.walls[next_x + next_y * maze.width] =>
                            {
                                (next_x, next_y)
                            }
                            // Failed to move
                            _ => (x, y),
                        }
                    })
                    .collect_vec();

                // If the next_move is not better than our current best, don't save it
                let next_moves = moves + 1;
                if best.get(&next).is_some_and(|&known| known <= next_moves) {
                    continue;
                }

                // We should at this point always have a heuristic for the next move
                // So update our best moves with this new move
                // And queue up the result of moving in that direction
                if let Some(distance) = heuristic(&next) {
                    best.insert(next.clone(), next_moves);
                    queue.push(Reverse((next_moves + distance, next_moves, next)));
                }
            }
        };

        score *= moves;
    }
    score.to_string()
}

#[aoc::register_render(scale = 4, sample = 100)]
fn part2_render(input: &str) {
    let groups: Vec<Vec<Maze>> = input.split("\n\n").map(Maze::load_mazes).collect();

    let width = groups
        .iter()
        .map(|mazes| mazes.iter().map(|maze| maze.width + 1).sum::<usize>())
        .max()
        .unwrap_or(1);

    let height = groups
        .iter()
        .flat_map(|mazes| mazes.iter().map(|maze| maze.height))
        .max()
        .unwrap_or(1);

    for mazes in &groups {
        let start = mazes.iter().map(|maze| maze.start).collect_vec();
        let heuristic = |positions: &[(usize, usize)]| {
            mazes
                .iter()
                .zip(positions)
                .map(|(maze, &(x, y))| maze.distances[x + y * maze.width])
                .collect::<Option<Vec<_>>>()
                .map(|distances| distances.into_iter().max().unwrap_or(0))
        };

        let mut visited = mazes
            .iter()
            .map(|maze| vec![false; maze.width * maze.height])
            .collect_vec();

        for (index, maze) in mazes.iter().enumerate() {
            visited[index][maze.start.0 + maze.start.1 * maze.width] = true;
        }

        let draw = |positions: &[(usize, usize)], visited: &[Vec<bool>], frame: bool| {
            let pixel = |x: usize, y: usize| {
                let mut offset = 0;
                for (index, maze) in mazes.iter().enumerate() {
                    if x >= offset && x < offset + maze.width && y < maze.height {
                        let point = (x - offset, y);
                        let tile = point.0 + point.1 * maze.width;
                        return if positions[index] == point {
                            (0, 255, 0)
                        } else if mazes[index].start == (x - offset, y)
                            || mazes[index].finish == (x - offset, y)
                        {
                            (255, 0, 0)
                        } else if maze.walls[tile] {
                            (255, 255, 255)
                        } else if visited[index][tile] {
                            (32, 72, 128)
                        } else {
                            (0, 0, 0)
                        };
                    }
                    offset += maze.width + 1;
                }
                (0, 0, 0)
            };

            if frame {
                aoc::render_frame!(width, height, pixel);
            } else {
                aoc::render_image!(image, width, height, pixel);
            }
        };

        draw(&start, &visited, true);
        let mut queue = BinaryHeap::new();
        queue.push(Reverse((heuristic(&start).unwrap(), 0, start.clone())));

        let mut best = fxhash::FxHashMap::default();
        best.insert(start, 0usize);

        loop {
            let Reverse((_, moves, positions)) = queue.pop().expect("no shared route found");
            if best.get(&positions).is_some_and(|&known| moves > known) {
                continue;
            }

            draw(&positions, &visited, true);

            if positions
                .iter()
                .zip(mazes)
                .all(|(&position, maze)| position == maze.finish)
            {
                draw(&positions, &visited, false);
                break;
            }

            for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                let next = positions
                    .iter()
                    .zip(mazes)
                    .map(|(&(x, y), maze)| {
                        match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                            (Some(next_x), Some(next_y))
                                if next_x < maze.width
                                    && next_y < maze.height
                                    && !maze.walls[next_x + next_y * maze.width] =>
                            {
                                (next_x, next_y)
                            }
                            _ => (x, y),
                        }
                    })
                    .collect_vec();

                let next_moves = moves + 1;
                if best.get(&next).is_some_and(|&known| known <= next_moves) {
                    continue;
                }

                if let Some(distance) = heuristic(&next) {
                    for (index, (&(x, y), maze)) in next.iter().zip(mazes).enumerate() {
                        visited[index][x + y * maze.width] = true;
                    }
                    best.insert(next.clone(), next_moves);
                    queue.push(Reverse((next_moves + distance, next_moves, next)));
                }
            }
        }
    }
}

aoc::test!(
    text = "\
#####
#@#S#
#...#
#...#
#####
",
    [part2] => "4"
);

aoc::test!(
    text = "\
######
#@#S.#
#....#
#....#
#....#
######
",
    [part2] => "4"
);

aoc::test!(
    text = "\
#########
#@.S#.@S#
#...#...#
#...#...#
#########
",
    [part2] => "2"
);

aoc::test!(
    text = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
", 
    [part1] => "48384",
    [part2] => "11424"
);

aoc::test!(
    file = "input/2026/day10.txt",
    [part1] => "40848261120",
    [part2] => "762720000"
);
