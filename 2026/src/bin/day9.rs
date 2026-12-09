use itertools::Itertools;

aoc::main!(day9);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::DownRight,
            '7' => Tile::DownLeft,
            'L' => Tile::UpRight,
            'J' => Tile::UpLeft,
            _ => unreachable!("unknown value type {value}"),
        }
    }
}

impl From<Tile> for char {
    fn from(value: Tile) -> Self {
        match value {
            Tile::Obstruction => '█',
            Tile::Damaged => '.',
            Tile::Vertical => '│',
            Tile::Horizontal => '─',
            Tile::DownRight => '┌',
            Tile::DownLeft => '┐',
            Tile::UpRight => '└',
            Tile::UpLeft => '┘',
        }
    }
}

impl Tile {
    fn print_time(&self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
            _ => 0,
        }
    }

    fn has_right(&self) -> bool {
        matches!(self, Tile::Horizontal | Tile::DownRight | Tile::UpRight)
    }

    fn has_down(&self) -> bool {
        matches!(self, Tile::Vertical | Tile::DownLeft | Tile::DownRight)
    }

    fn has_up(&self) -> bool {
        matches!(self, Tile::Vertical | Tile::UpLeft | Tile::UpRight)
    }

    fn has_left(&self) -> bool {
        matches!(self, Tile::Horizontal | Tile::DownLeft | Tile::UpLeft)
    }

    fn from_sides(right: bool, down: bool, left: bool, up: bool) -> Option<Tile> {
        match (right, down, left, up) {
            (true, true, false, false) => Some(Tile::DownRight),
            (true, false, true, false) => Some(Tile::Horizontal),
            (true, false, false, true) => Some(Tile::UpRight),
            (false, true, true, false) => Some(Tile::DownLeft),
            (false, true, false, true) => Some(Tile::Vertical),
            (false, false, true, true) => Some(Tile::UpLeft),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
struct TileGrid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl From<&str> for TileGrid {
    fn from(value: &str) -> Self {
        let mut width = 0;
        let mut height = 0;
        let mut tiles = Vec::new();

        for (y, line) in value.lines().enumerate() {
            height = height.max(y + 1);
            for (x, c) in line.chars().enumerate() {
                width = width.max(x + 1);
                tiles.push(Tile::from(c));
            }
        }

        TileGrid {
            width,
            height,
            tiles,
        }
    }
}

impl std::fmt::Display for TileGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            (0..self.height + 2)
                .map(|y| {
                    (0..self.width + 2)
                        .map(|x| char::from(self.get(x, y)))
                        .collect::<String>()
                })
                .join("\n")
        )
    }
}

impl TileGrid {
    fn print_time(&self) -> usize {
        let mut cost = 0;
        for x in 1..=self.width {
            for y in 1..=self.height {
                cost += self.get(x, y).print_time() * (1 + (y - 1) + (x - 1) * 1000);
            }
        }
        cost
    }

    fn get(&self, x: usize, y: usize) -> Tile {
        if x == 0 || y == 0 || x > self.width || y > self.height {
            Tile::Obstruction
        } else {
            self.tiles[(x - 1) + (y - 1) * self.width]
        }
    }

    fn set(&mut self, x: usize, y: usize, t: Tile) {
        self.tiles[(x - 1) + (y - 1) * self.width] = t;
    }

    fn clone_set(&self, x: usize, y: usize, t: Tile) -> TileGrid {
        let mut new_grid = self.clone();
        new_grid.set(x, y, t);
        new_grid
    }

    // Given a subregion (set of points), iterate over all possible solutions for that subregion
    fn subregion_solutions<'a>(
        &'a self,
        region: &fxhash::FxHashSet<(usize, usize)>,
    ) -> impl Iterator<Item = fxhash::FxHashMap<(usize, usize), Tile>> + use<'a> {
        let mut positions = region.iter().copied().collect_vec();
        positions.sort_unstable();
        let mut queue = vec![(0, fxhash::FxHashMap::default())];

        std::iter::from_fn(move || {
            while let Some((index, assigned)) = queue.pop() {
                if index == positions.len() {
                    return Some(assigned);
                }

                let (x, y) = positions[index];
                for tile in [
                    Tile::Vertical,
                    Tile::Horizontal,
                    Tile::DownRight,
                    Tile::DownLeft,
                    Tile::UpRight,
                    Tile::UpLeft,
                ] {
                    let neighbors = [
                        (
                            (x + 1, y),
                            tile.has_right(),
                            Tile::has_left as fn(&Tile) -> bool,
                        ),
                        ((x, y + 1), tile.has_down(), Tile::has_up),
                        ((x - 1, y), tile.has_left(), Tile::has_right),
                        ((x, y - 1), tile.has_up(), Tile::has_down),
                    ];
                    let valid = neighbors
                        .iter()
                        .all(|&(point, connects, neighbor_connects)| {
                            let neighbor = assigned
                                .get(&point)
                                .copied()
                                .unwrap_or_else(|| self.get(point.0, point.1));
                            neighbor == Tile::Damaged || connects == neighbor_connects(&neighbor)
                        });

                    if valid {
                        let mut next = assigned.clone();
                        next.insert((x, y), tile);
                        let candidate = self.clone_apply_subregion_solution(&next);
                        if !candidate.is_complete() && candidate.has_loop() {
                            continue;
                        }
                        queue.push((index + 1, next));
                    }
                }
            }
            None
        })
    }

    fn clone_apply_subregion_solution(
        &self,
        tiles: &fxhash::FxHashMap<(usize, usize), Tile>,
    ) -> TileGrid {
        let mut new_grid = self.clone();
        for ((x, y), t) in tiles.iter() {
            new_grid.set(*x, *y, *t);
        }
        new_grid
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let mut grid = TileGrid::from(input);

    loop {
        log::debug!("iterating, grid:\n{grid}");

        let mut modified = false;

        for x in 1..=grid.width {
            for y in 1..=grid.height {
                if grid.get(x, y) != Tile::Damaged {
                    continue;
                }

                let right = grid.get(x + 1, y);
                let down = grid.get(x, y + 1);
                let left = grid.get(x - 1, y);
                let up = grid.get(x, y - 1);

                // We will get a tile back if exactly *2* neighbors are either damaged or valid
                // This one is primarily to handle literal 'corner' cases
                if let Some(tile) = Tile::from_sides(
                    right == Tile::Damaged || right.has_left(),
                    down == Tile::Damaged || down.has_up(),
                    left == Tile::Damaged || left.has_right(),
                    up == Tile::Damaged || up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }

                // Now, check if we have ones with exactly two actual traces
                // If this is true, since there are no Ts we know that this trace is set
                if let Some(tile) = Tile::from_sides(
                    right.has_left(),
                    down.has_up(),
                    left.has_right(),
                    up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }
            }
        }

        if !modified {
            break;
        }
    }
    log::debug!("final grid:\n{grid}");

    grid.print_time().to_string()
}

impl TileGrid {
    fn is_complete(&self) -> bool {
        !self.tiles.contains(&Tile::Damaged)
    }

    fn has_loop(&self) -> bool {
        let mut visited = fxhash::FxHashSet::default();

        for x in 1..=self.width {
            for y in 1..=self.height {
                let start = (x, y);
                if matches!(self.get(x, y), Tile::Obstruction | Tile::Damaged)
                    || !visited.insert(start)
                {
                    continue;
                }

                let mut queue = vec![(start, None)];
                while let Some(((x, y), parent)) = queue.pop() {
                    let tile = self.get(x, y);
                    let neighbors = [
                        ((x + 1, y), tile.has_right(), self.get(x + 1, y).has_left()),
                        ((x, y + 1), tile.has_down(), self.get(x, y + 1).has_up()),
                        ((x - 1, y), tile.has_left(), self.get(x - 1, y).has_right()),
                        ((x, y - 1), tile.has_up(), self.get(x, y - 1).has_down()),
                    ];

                    for (neighbor, connects, connects_back) in neighbors {
                        if !connects || !connects_back || Some(neighbor) == parent {
                            continue;
                        }
                        if !visited.insert(neighbor) {
                            return true;
                        }
                        queue.push((neighbor, Some((x, y))));
                    }
                }
            }
        }

        false
    }

    fn is_solved(&self) -> bool {
        // If any tiles are still damaged, the grid is not solved
        if !self.is_complete() {
            return false;
        }

        let mut queue = Vec::new();
        'found_point: for x in 0..=self.width {
            for y in 0..=self.height {
                if self.get(x, y) != Tile::Obstruction {
                    queue.push((x, y));
                    break 'found_point;
                }
            }
        }

        let mut visited = fxhash::FxHashSet::default();
        while let Some((x, y)) = queue.pop() {
            if visited.contains(&(x, y)) {
                continue;
            }
            visited.insert((x, y));

            let t = self.get(x, y);
            if t.has_right() {
                queue.push((x + 1, y))
            };
            if t.has_down() {
                queue.push((x, y + 1))
            };
            if t.has_left() {
                queue.push((x - 1, y))
            };
            if t.has_up() {
                queue.push((x, y - 1))
            };
        }

        for x in 0..=self.width {
            for y in 0..=self.height {
                if self.get(x, y) != Tile::Obstruction && !visited.contains(&(x, y)) {
                    return false;
                }
            }
        }

        true
    }

    fn render_pixel(&self, x: usize, y: usize) -> (u8, u8, u8) {
        let gx = x / 3;
        let gy = y / 3;
        let t = self.get(gx, gy);

        // Obstructions and damaged tiles are not set yet
        if t == Tile::Obstruction {
            return (128, 128, 128);
        }
        if t == Tile::Damaged {
            return (32, 32, 32);
        }

        // Any remaining centers of tiles are highlighted
        if x % 3 == 1 && y % 3 == 1 {
            return (255, 255, 255);
        }

        // The remaining tiles are set by if they 'have' a side
        if x % 3 == 1 && y.is_multiple_of(3) && t.has_up() {
            return (255, 255, 255);
        }
        if x % 3 == 1 && y % 3 == 2 && t.has_down() {
            return (255, 255, 255);
        }
        if x.is_multiple_of(3) && y % 3 == 1 && t.has_left() {
            return (255, 255, 255);
        }
        if x % 3 == 2 && y % 3 == 1 && t.has_right() {
            return (255, 255, 255);
        }

        (0, 0, 0)
    }
}

#[cfg(test)]
mod grid_loop_tests {
    use super::{Tile, TileGrid};

    #[test]
    fn detects_loop_in_a_separate_component() {
        let grid = TileGrid::from("##F7\n..LJ\n");
        assert!(grid.has_loop());
        assert!(!grid.is_complete());
    }

    #[test]
    fn ignores_open_or_mismatched_wires() {
        let grid = TileGrid::from("F7\nL-\n");
        assert!(!grid.has_loop());
        assert!(grid.is_complete());
    }

    #[test]
    fn detects_a_complete_loop() {
        let grid = TileGrid::from("F7\nLJ\n");
        assert!(grid.has_loop());
        assert!(grid.is_complete());
    }

    #[test]
    fn subregion_rejects_a_premature_loop() {
        let grid = TileGrid::from("F.#.\nLJ##\n");
        let region = [(2, 1)].into_iter().collect();
        assert_eq!(grid.subregion_solutions(&region).count(), 0);
    }

    #[test]
    fn subregion_allows_a_loop_when_complete() {
        let grid = TileGrid::from("F.\nLJ\n");
        let region = [(2, 1)].into_iter().collect();
        assert_eq!(grid.subregion_solutions(&region).count(), 1);
    }

    #[test]
    fn detects_loop_with_another_completed_component() {
        let grid = TileGrid::from("F7#F7\nLJ#LJ\n");

        assert!(grid.is_complete());
        assert!(grid.has_loop());
        assert!(!grid.is_solved());
    }

    #[test]
    fn subregion_keeps_open_partial_assignments() {
        let grid = TileGrid::from("F..7\nL..J\n");
        let region = [(2, 1), (3, 1)].into_iter().collect();
        let solutions: Vec<_> = grid.subregion_solutions(&region).collect();

        assert_eq!(solutions.len(), 2);
        assert!(solutions.iter().any(|solution| {
            solution[&(2, 1)] == Tile::Horizontal && solution[&(3, 1)] == Tile::Horizontal
        }));
        assert!(solutions.iter().any(|solution| {
            solution[&(2, 1)] == Tile::DownLeft && solution[&(3, 1)] == Tile::DownRight
        }));
        for solution in &solutions {
            let candidate = grid.clone_apply_subregion_solution(solution);
            assert!(!candidate.is_complete());
            assert!(!candidate.has_loop());
        }
        assert_eq!(grid.get(2, 1), Tile::Damaged);
        assert_eq!(grid.get(3, 1), Tile::Damaged);
    }

    #[test]
    fn subregion_prunes_split_loops_but_keeps_perimeter() {
        let grid = TileGrid::from("....\n....\n");
        let region = (1..=4).flat_map(|x| (1..=2).map(move |y| (x, y))).collect();
        let solutions: Vec<_> = grid.subregion_solutions(&region).collect();

        assert_eq!(solutions.len(), 1);
        let candidate = grid.clone_apply_subregion_solution(&solutions[0]);
        assert!(candidate.is_complete());
        assert!(candidate.has_loop());
        assert!(candidate.is_solved());
        assert_eq!(candidate.get(2, 1), Tile::Horizontal);
        assert_eq!(candidate.get(3, 2), Tile::Horizontal);
    }
}

#[aoc::register]
fn part2_dfs(input: &str) -> impl Into<String> {
    let mut grid = TileGrid::from(input);

    loop {
        log::debug!("iterating, grid:\n{grid}");

        let mut modified = false;

        for x in 1..=grid.width {
            for y in 1..=grid.height {
                if grid.get(x, y) != Tile::Damaged {
                    continue;
                }

                let right = grid.get(x + 1, y);
                let down = grid.get(x, y + 1);
                let left = grid.get(x - 1, y);
                let up = grid.get(x, y - 1);

                // We will get a tile back if exactly *2* neighbors are either damaged or valid
                // This one is primarily to handle literal 'corner' cases
                if let Some(tile) = Tile::from_sides(
                    right == Tile::Damaged || right.has_left(),
                    down == Tile::Damaged || down.has_up(),
                    left == Tile::Damaged || left.has_right(),
                    up == Tile::Damaged || up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }

                // Now, check if we have ones with exactly two actual traces
                // If this is true, since there are no Ts we know that this trace is set
                if let Some(tile) = Tile::from_sides(
                    right.has_left(),
                    down.has_up(),
                    left.has_right(),
                    up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }
            }
        }

        if !modified {
            break;
        }
    }

    let mut queue = Vec::new();
    queue.push(grid);

    let mut iteration = 0;
    'main_loop: while let Some(grid) = queue.pop() {
        iteration += 1;
        if iteration % 100_000 == 0 {
            if std::env::var("DEBUG_GRID").is_ok() {
                log::debug!(
                    "at iteration={iteration}, queue_size={}, grid:\n{grid}",
                    queue.len()
                );
            } else {
                log::debug!("at iteration={iteration}, queue_size={}", queue.len());
            }
        }

        // A solved grid does not have any damaged tiles
        if grid.is_solved() {
            log::debug!("final (solved) grid:\n{grid}");
            return grid.print_time().to_string();
        }

        // Try placing each of the six tiles in the first available space
        for x in 1..=grid.width {
            for y in 1..=grid.height {
                if grid.get(x, y) != Tile::Damaged {
                    continue;
                }

                let right = grid.get(x + 1, y);
                let down = grid.get(x, y + 1);
                let left = grid.get(x - 1, y);
                let up = grid.get(x, y - 1);

                let right_valid = right == Tile::Damaged || right.has_left();
                let down_valid = down == Tile::Damaged || down.has_up();
                let left_valid = left == Tile::Damaged || left.has_right();
                let up_valid = up == Tile::Damaged || up.has_down();

                if right_valid && left_valid && !up.has_down() && !down.has_up() {
                    queue.push(grid.clone_set(x, y, Tile::Horizontal));
                }

                if right_valid && up_valid && !left.has_right() && !down.has_up() {
                    queue.push(grid.clone_set(x, y, Tile::UpRight));
                }

                if right_valid && down_valid && !left.has_right() && !up.has_down() {
                    queue.push(grid.clone_set(x, y, Tile::DownRight));
                }

                if left_valid && up_valid && !right.has_left() && !down.has_up() {
                    queue.push(grid.clone_set(x, y, Tile::UpLeft));
                }

                if left_valid && down_valid && !right.has_left() && !up.has_down() {
                    queue.push(grid.clone_set(x, y, Tile::DownLeft));
                }

                if up_valid && down_valid && !left.has_right() && !right.has_left() {
                    queue.push(grid.clone_set(x, y, Tile::Vertical))
                }

                // We have generated branches for a tile, continue main loop
                continue 'main_loop;
            }
        }
    }

    unreachable!("no solution found")
}

#[aoc::register]
fn part2_subregion(input: &str) -> impl Into<String> {
    let mut grid = TileGrid::from(input);

    loop {
        log::debug!("iterating, grid:\n{grid}");

        let mut modified = false;

        for x in 1..=grid.width {
            for y in 1..=grid.height {
                if grid.get(x, y) != Tile::Damaged {
                    continue;
                }

                let right = grid.get(x + 1, y);
                let down = grid.get(x, y + 1);
                let left = grid.get(x - 1, y);
                let up = grid.get(x, y - 1);

                // We will get a tile back if exactly *2* neighbors are either damaged or valid
                // This one is primarily to handle literal 'corner' cases
                if let Some(tile) = Tile::from_sides(
                    right == Tile::Damaged || right.has_left(),
                    down == Tile::Damaged || down.has_up(),
                    left == Tile::Damaged || left.has_right(),
                    up == Tile::Damaged || up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }

                // Now, check if we have ones with exactly two actual traces
                // If this is true, since there are no Ts we know that this trace is set
                if let Some(tile) = Tile::from_sides(
                    right.has_left(),
                    down.has_up(),
                    left.has_right(),
                    up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }
            }
        }

        if !modified {
            break;
        }
    }

    let mut visited = fxhash::FxHashSet::default();
    let mut regions = Vec::new();

    for x in 0..=grid.width {
        for y in 0..=grid.height {
            if visited.contains(&(x, y)) || grid.get(x, y) != Tile::Damaged {
                continue;
            }

            let mut new_region = fxhash::FxHashSet::default();
            let mut queue = vec![(x, y)];

            while let Some((x, y)) = queue.pop() {
                if new_region.contains(&(x, y)) {
                    continue;
                }

                new_region.insert((x, y));
                visited.insert((x, y));

                if grid.get(x - 1, y) == Tile::Damaged {
                    queue.push((x - 1, y))
                };
                if grid.get(x + 1, y) == Tile::Damaged {
                    queue.push((x + 1, y))
                };
                if grid.get(x, y - 1) == Tile::Damaged {
                    queue.push((x, y - 1))
                };
                if grid.get(x, y + 1) == Tile::Damaged {
                    queue.push((x, y + 1))
                };
            }

            regions.push(new_region);
        }
    }

    log::debug!("{} regions found", regions.len());
    let mut subregion_solutions = Vec::new();

    for region in regions.iter() {
        let solutions = grid.subregion_solutions(region).collect_vec();

        log::debug!(
            "- {} tiles with {} solution(s)",
            region.len(),
            solutions.len()
        );

        if solutions.is_empty() {
            panic!();
        }

        subregion_solutions.push(solutions);
    }
    subregion_solutions.sort_by_key(|s1| s1.len());

    // Apply all of the subregion solutions that have exactly 1 solution and remove them from this list
    for solutions in subregion_solutions.iter() {
        if solutions.len() == 1 {
            grid = grid.clone_apply_subregion_solution(&solutions[0]);
        }
    }
    subregion_solutions.retain(|s| s.len() > 1);
    log::debug!(
        "{} regions remaining with {} combinations",
        subregion_solutions.len(),
        subregion_solutions
            .iter()
            .map(|s| s.len())
            .product::<usize>()
    );

    let mut queue = vec![(0, grid.clone())];
    let mut iteration = 0;
    while let Some((subregion_index, grid)) = queue.pop() {
        iteration += 1;
        if iteration % 10_000 == 0 {
            log::debug!(
                "iteration: {iteration}, subregion: {subregion_index}, queue size: {}",
                queue.len()
            );
        }

        if grid.is_solved() {
            log::debug!("found solution:\n{grid}");
            return grid.print_time().to_string();
        }

        if !grid.is_complete() && grid.has_loop() {
            continue;
        }

        if subregion_index >= subregion_solutions.len() {
            continue;
        }

        for solution in subregion_solutions[subregion_index].iter() {
            queue.push((
                subregion_index + 1,
                grid.clone_apply_subregion_solution(solution),
            ));
        }
    }

    panic!("no solution found");
}

#[aoc::register_render]
fn part2_subregion_render(input: &str) {
    let mut grid = TileGrid::from(input);
    let render_width = 3 * (grid.width + 1) + 1;
    let render_height = 3 * (grid.height + 1) + 1;

    aoc::render_image!(initial, render_width, render_height, |x, y| grid
        .render_pixel(x, y));
    aoc::render_frame!(render_width, render_height, |x, y| grid.render_pixel(x, y));

    loop {
        log::debug!("iterating, grid:\n{grid}");
        aoc::render_frame!(render_width, render_height, |x, y| grid.render_pixel(x, y));

        let mut modified = false;

        for x in 1..=grid.width {
            for y in 1..=grid.height {
                if grid.get(x, y) != Tile::Damaged {
                    continue;
                }

                let right = grid.get(x + 1, y);
                let down = grid.get(x, y + 1);
                let left = grid.get(x - 1, y);
                let up = grid.get(x, y - 1);

                // We will get a tile back if exactly *2* neighbors are either damaged or valid
                // This one is primarily to handle literal 'corner' cases
                if let Some(tile) = Tile::from_sides(
                    right == Tile::Damaged || right.has_left(),
                    down == Tile::Damaged || down.has_up(),
                    left == Tile::Damaged || left.has_right(),
                    up == Tile::Damaged || up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }

                // Now, check if we have ones with exactly two actual traces
                // If this is true, since there are no Ts we know that this trace is set
                if let Some(tile) = Tile::from_sides(
                    right.has_left(),
                    down.has_up(),
                    left.has_right(),
                    up.has_down(),
                ) {
                    grid.set(x, y, tile);
                    modified = true;
                }
            }
        }

        if !modified {
            break;
        }
    }
    aoc::render_image!(step1, render_width, render_height, |x, y| grid
        .render_pixel(x, y));

    let mut visited = fxhash::FxHashSet::default();
    let mut regions = Vec::new();

    for x in 0..=grid.width {
        for y in 0..=grid.height {
            if visited.contains(&(x, y)) || grid.get(x, y) != Tile::Damaged {
                continue;
            }

            let mut new_region = fxhash::FxHashSet::default();
            let mut queue = vec![(x, y)];

            while let Some((x, y)) = queue.pop() {
                if new_region.contains(&(x, y)) {
                    continue;
                }

                new_region.insert((x, y));
                visited.insert((x, y));

                if grid.get(x - 1, y) == Tile::Damaged {
                    queue.push((x - 1, y))
                };
                if grid.get(x + 1, y) == Tile::Damaged {
                    queue.push((x + 1, y))
                };
                if grid.get(x, y - 1) == Tile::Damaged {
                    queue.push((x, y - 1))
                };
                if grid.get(x, y + 1) == Tile::Damaged {
                    queue.push((x, y + 1))
                };
            }

            regions.push(new_region);
        }
    }

    log::debug!("{} regions found", regions.len());
    let mut subregion_solutions = Vec::new();

    aoc::render_image!(region0, render_width, render_height, |x, y| {
        if regions[0].contains(&(x / 3, y / 3)) {
            (0, 128, 0)
        } else {
            grid.render_pixel(x, y)
        }
    });

    for region in regions.iter() {
        let solutions = grid.subregion_solutions(region).collect_vec();

        aoc::render_frame!(render_width, render_height, |x, y| {
            if region.contains(&(x / 3, y / 3)) {
                if solutions.len() == 1 {
                    (0, 128, 0)
                } else {
                    (128, 0, 0)
                }
            } else {
                grid.render_pixel(x, y)
            }
        });

        log::debug!(
            "- {} tiles with {} solution(s)",
            region.len(),
            solutions.len()
        );

        if solutions.is_empty() {
            panic!("a subregion was found with no solutions: {region:?}");
        }

        subregion_solutions.push(solutions);
    }
    subregion_solutions.sort_by_key(|s1| s1.len());

    // Apply all of the subregion solutions that have exactly 1 solution and remove them from this list
    for solutions in subregion_solutions.iter() {
        if solutions.len() == 1 {
            grid = grid.clone_apply_subregion_solution(&solutions[0]);
            aoc::render_frame!(render_width, render_height, |x, y| grid.render_pixel(x, y));
        }
    }
    subregion_solutions.retain(|s| s.len() > 1);
    log::debug!(
        "{} regions remaining with {} combinations",
        subregion_solutions.len(),
        subregion_solutions
            .iter()
            .map(|s| s.len())
            .product::<usize>()
    );
    aoc::render_image!(step2, render_width, render_height, |x, y| grid
        .render_pixel(x, y));

    let mut queue = vec![(0, grid.clone())];
    let mut iteration = 0;
    while let Some((subregion_index, grid)) = queue.pop() {
        iteration += 1;
        log::debug!(
            "iteration: {iteration}, subregion: {subregion_index}, queue size: {}",
            queue.len()
        );
        aoc::render_frame!(render_width, render_height, |x, y| grid.render_pixel(x, y));

        if grid.is_solved() {
            log::debug!("found solution:\n{grid}");
            aoc::render_image!(solution, render_width, render_height, |x, y| grid
                .render_pixel(x, y));
            break;
        }

        if !grid.is_complete() && grid.has_loop() {
            continue;
        }

        if subregion_index >= subregion_solutions.len() {
            continue;
        }

        for solution in subregion_solutions[subregion_index].iter() {
            queue.push((
                subregion_index + 1,
                grid.clone_apply_subregion_solution(solution),
            ));
        }
    }
}

aoc::test!(
    text = "\
...#..
......
F...F.
L..7..
......
...#..
", 
    [part1] => "290521",
    [part2_dfs, part2_subregion] => "662985"
);

aoc::test!(
    text = "\
F-7
|#|
L-J
",
    [part1] => "50104"
);

aoc::test!(
    text = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
    [part1] => "1853455",
    [part2_dfs, part2_subregion] => "2663193"
);

aoc::test!(
    file = "input/2026/day9.txt",
    [part1] => "8020142987",
    [part2_subregion] => "8785514260"
);
