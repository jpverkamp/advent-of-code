use fxhash::FxHashMap;
use itertools::Itertools;
use rand::Rng;

aoc::main!(day12);

#[derive(Clone, Debug)]
struct Map {
    id: char,
    size: usize,
    recursive_tiles: Vec<char>,
    mundane_walls: Vec<bool>,
}

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let parts = value.split("\n\n").collect_vec();
        let id = parts[0].chars().nth(6).unwrap();

        let recursive_tiles = parts[1].chars().filter(|c| *c != '\n').collect_vec();
        let mundane_walls = parts[2]
            .chars()
            .filter(|c| *c != '\n')
            .map(|c| c == '#')
            .collect_vec();

        let size = recursive_tiles.len().isqrt();

        Map {
            id,
            size,
            recursive_tiles,
            mundane_walls,
        }
    }
}

impl Map {
    fn get_recursive_id(&self, (x, y): (usize, usize)) -> char {
        self.recursive_tiles[x + y * self.size]
    }

    fn get_mundane(&self, (x, y): (usize, usize)) -> bool {
        self.mundane_walls[x + y * self.size]
    }
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
enum Border {
    North,
    East,
    South,
    West,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
struct CacheKey {
    map_id: char,
    level: usize,
    start: Border,
    end: Border,
}

#[derive(Clone, Debug)]
struct RecursiveMapsOfDOOM {
    maps: FxHashMap<char, Map>,
    cache: FxHashMap<CacheKey, Option<usize>>,
}

impl From<&str> for RecursiveMapsOfDOOM {
    fn from(value: &str) -> Self {
        let maps = value
            .split("\n\n\n")
            .map(Map::from)
            .map(|map| (map.id, map))
            .collect::<FxHashMap<char, Map>>();

        let cache = FxHashMap::default();

        RecursiveMapsOfDOOM { maps, cache }
    }
}

impl RecursiveMapsOfDOOM {
    // Get walls at any recursive depth
    // depth = 0 is 1 level of recursive map filled each with the tiled maps
    // Otherwise, use only the recursive grid and depth - 1
    fn get(&self, map_id: char, depth: usize, (x, y): (usize, usize)) -> bool {
        if depth == 0 {
            let s = self.maps[&map_id].size;

            let tx = x / s;
            let ty = y / s;
            let t = self.maps[&map_id].get_recursive_id((tx, ty));

            let wx = x % s;
            let wy = y % s;
            self.maps[&t].get_mundane((wx, wy))
        } else {
            let grid_size = self.maps[&map_id].size.pow(depth as u32 + 1);
            let cx = x / grid_size;
            let cy = y / grid_size;

            let next_map_id = self.maps[&map_id].get_recursive_id((cx, cy));
            let nx = x % grid_size;
            let ny = y % grid_size;

            self.get(next_map_id, depth - 1, (nx, ny))
        }
    }

    // Recursive + memoized solver for any level of the maze
    // At level = 0, solve directly with A*
    // Otherwise, we'll go from any point on the start border to any point on the end border
    // The best path is cached at this level
    fn solve(&mut self, map_id: char, level: usize, start: Border, end: Border) -> &Option<usize> {
        #[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
        enum SearchState {
            // A special state at the start, which will move to all tiles along that border
            Start,
            // Within the grid at point (x, y) and which child_map we're going into
            Tile {
                x: usize,
                y: usize,
                child_map: char,
                entered_from: Border,
            },
            // Represents the end state :smile:
            Goal,
        }

        // Check if we have already solved this recursively
        let cache_key = CacheKey {
            map_id,
            level,
            start,
            end,
        };
        if let Some(result) = self.cache.get(&cache_key) {
            return result;
        }

        // If we're at the 'lowest' level 0, solve the maze as a mundane maze
        if level == 0 {
            let s = self.maps[&map_id].size * self.maps[&map_id].size;

            let (start_x, start_y) = match start {
                Border::North => (s / 2, 0),
                Border::East => (s - 1, s / 2),
                Border::South => (s / 2, s - 1),
                Border::West => (0, s / 2),
            };

            let (end_x, end_y) = match end {
                Border::North => (s / 2, 0),
                Border::East => (s - 1, s / 2),
                Border::South => (s / 2, s - 1),
                Border::West => (0, s / 2),
            };

            // Successors that stay on the map
            // checked_sub returns None on boundaries and flatten removes those
            let successors = |&(x, y): &(usize, usize)| {
                [
                    x.checked_sub(1).map(|next_x| (next_x, y)),
                    (x + 1 < s).then_some((x + 1, y)),
                    y.checked_sub(1).map(|next_y| (x, next_y)),
                    (y + 1 < s).then_some((x, y + 1)),
                ]
                .into_iter()
                .flatten()
                .filter(|&(next_x, next_y)| !self.get(map_id, 0, (next_x, next_y)))
                .map(|next| (next, 1usize))
                .collect::<Vec<_>>()
            };

            // Manhattan distance is a fine heuristic for this size of map
            let heuristic = |&(x, y): &(usize, usize)| x.abs_diff(end_x) + y.abs_diff(end_y);

            let success = |&(x, y): &(usize, usize)| (x, y) == (end_x, end_y);

            let result = pathfinding::directed::astar::astar(
                &(start_x, start_y),
                successors,
                heuristic,
                success,
            )
            .map(|(_, cost)| cost);

            self.cache.insert(cache_key, result);
            return self.cache.get(&cache_key).unwrap();
        }

        // Otherwise: search the current map's grid of child maps
        // Enter a child map through one border, pay its cached crossing cost, then go to the next direction
        let size = self.maps[&map_id].size;
        let successors = |state: &SearchState| -> Vec<(SearchState, usize)> {
            match *state {
                // If we're in the start state generate all nodes along the border
                SearchState::Start => (0..size)
                    .map(|offset| match start {
                        Border::North => (offset, 0),
                        Border::East => (size - 1, offset),
                        Border::South => (offset, size - 1),
                        Border::West => (0, offset),
                    })
                    .map(|(x, y)| {
                        let child_map = self.maps[&map_id].get_recursive_id((x, y));
                        (
                            SearchState::Tile {
                                x,
                                y,
                                child_map,
                                entered_from: start,
                            },
                            0,
                        )
                    })
                    .collect(),
                // No successors from the goal
                SearchState::Goal => Vec::new(),
                // In a tile, we're going to:
                // - Test if we're at the end border (generate End state)
                // - Otherwise, expand into each neighboring tiles on our shared border
                SearchState::Tile {
                    x,
                    y,
                    child_map,
                    entered_from,
                } => {
                    let mut next_states = Vec::new();
                    let at_end_border = match end {
                        Border::North => y == 0,
                        Border::East => x + 1 == size,
                        Border::South => y + 1 == size,
                        Border::West => x == 0,
                    };

                    if at_end_border
                        && let Some(cost) = *self.solve(child_map, level - 1, entered_from, end)
                    {
                        next_states.push((SearchState::Goal, cost));
                    }

                    for (dx, dy, exit_side, enter_side) in [
                        (0isize, -1isize, Border::North, Border::South),
                        (1, 0, Border::East, Border::West),
                        (0, 1, Border::South, Border::North),
                        (-1, 0, Border::West, Border::East),
                    ] {
                        // Skipping points out of bounds while unwrapping the (next_x, next_y)
                        let Some(next_x) = x.checked_add_signed(dx) else {
                            continue;
                        };
                        let Some(next_y) = y.checked_add_signed(dy) else {
                            continue;
                        };
                        if next_x >= size || next_y >= size {
                            continue;
                        }

                        // Recursively solve that next node
                        let Some(crossing_cost) =
                            *self.solve(child_map, level - 1, entered_from, exit_side)
                        else {
                            continue;
                        };
                        let next_map = self.maps[&map_id].get_recursive_id((next_x, next_y));

                        // Generate the state from this point
                        next_states.push((
                            SearchState::Tile {
                                x: next_x,
                                y: next_y,
                                child_map: next_map,
                                entered_from: enter_side,
                            },
                            crossing_cost + 1,
                        ));
                    }
                    next_states
                }
            }
        };

        // Distance only along the axis to the target border, since we can go to any point on that border
        let heuristic = |state: &SearchState| match state {
            SearchState::Start | SearchState::Goal => 0,
            SearchState::Tile { x, y, .. } => match end {
                Border::North => *y,
                Border::East => size - 1 - *x,
                Border::South => size - 1 - *y,
                Border::West => *x,
            },
        };

        let is_goal = |state: &SearchState| matches!(state, SearchState::Goal);

        // Finally... pathfind!
        let result = pathfinding::directed::astar::astar(
            &SearchState::Start,
            successors,
            heuristic,
            is_goal,
        )
        .map(|(_, cost)| cost);

        self.cache.insert(cache_key, result);
        self.cache.get(&cache_key).unwrap()
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    RecursiveMapsOfDOOM::from(input)
        .solve('T', 8, Border::West, Border::East)
        .unwrap()
        .to_string()
}

#[aoc::register_render]
fn part1_render(input: &str) {
    let rmod = RecursiveMapsOfDOOM::from(input);

    let mut tile_colors = Vec::new();
    for i in 0..rmod.maps.len() {
        let hue = (360 * i / rmod.maps.len()) as f64;

        let h = hue.rem_euclid(360.0) / 60.0;
        let x = 255.0 * (1.0 - (h % 2.0 - 1.0).abs());

        let (r, g, b) = match h as u8 {
            0 => (255.0, x, 0.0),
            1 => (x, 255.0, 0.0),
            2 => (0.0, 255.0, x),
            3 => (0.0, x, 255.0),
            4 => (x, 0.0, 255.0),
            _ => (255.0, 0.0, x),
        };

        tile_colors.push((r.round() as u8, g.round() as u8, b.round() as u8))
    }
    let tile_colors: FxHashMap<char, (u8, u8, u8)> = rmod
        .maps
        .keys()
        .copied()
        .sorted()
        .zip(tile_colors)
        .collect();

    const MAX_DEPTH: u32 = 2;

    // Add some jitter to each line so that it's not just weird straight lines
    let top = &rmod.maps[&'T'];
    let size = top.size.pow(MAX_DEPTH);
    let centers = [size / 3, 2 * size / 3];
    let amplitude = size / 30;
    let mut current_boundaries = centers;
    let mut rng = rand::rng();
    let boundaries: Vec<_> = (0..size)
        .map(|_| {
            for (boundary, center) in current_boundaries.iter_mut().zip(centers) {
                let step = rng.random_range(-1i8..=1);
                *boundary = boundary
                    .saturating_add_signed(isize::from(step))
                    .clamp(center - amplitude, center + amplitude);
            }
            (current_boundaries[0], current_boundaries[1])
        })
        .collect();

    // Render with 3 stripes at depth = 2, 1, 0
    aoc::render_image!(sample, size, size, |x, y| {
        let (first, second) = boundaries[y];
        if x < first {
            let id = top.get_recursive_id((x / top.size, y / top.size));
            tile_colors[&id]
        } else if x < second {
            let child_id = top.get_recursive_id((x / top.size, y / top.size));
            let child = &rmod.maps[&child_id];
            let id = child.get_recursive_id((x % top.size, y % top.size));
            tile_colors[&id]
        } else {
            if rmod.get('T', MAX_DEPTH as usize, (x, y)) {
                (255, 255, 255)
            } else {
                (0, 0, 0)
            }
        }
    });
}

aoc::test!(
    text = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
", 
    [part1] => "19472200"
);

aoc::test!(
    file = "input/2026/day12.txt",
    [part1] => "960252079582618"
);
