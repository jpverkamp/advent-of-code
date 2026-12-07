use fxhash::{FxHashMap, FxHashSet};

aoc::main!(day6);

#[aoc::register]
fn part1_distance(input: &str) -> impl Into<String> {
    // Load the input into a graph defined by nodes (ids) and edges
    let mut ids: FxHashSet<usize> = FxHashSet::default();
    let mut edges: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();

    for line in input.lines() {
        let (id, values) = line.split_once("-").unwrap();
        let id = id.parse::<usize>().unwrap();
        ids.insert(id);

        for neighbor_id in values.split(",") {
            let neighbor_id = neighbor_id.parse::<usize>().unwrap();
            ids.insert(neighbor_id);

            edges.entry(id).or_default().insert(neighbor_id);
            edges.entry(neighbor_id).or_default().insert(id);
        }
    }

    // Corners are the (exactly) 4 nodes that have 2 neighbors
    let corners: Vec<_> = ids
        .iter()
        .filter(|id| edges.get(id).unwrap().len() == 2)
        .collect();

    // Dynamically fill in a table of the distance between all pairs of nodes
    // Start with each node is distance 0 from itself
    // Then if we ever have (id1, neighbor, id2) with a shorter distance (or no distance), save it

    let mut distances: FxHashMap<(usize, usize), usize> = FxHashMap::default();

    for &id in ids.iter() {
        distances.insert((id, id), 0);
    }

    loop {
        let mut changed = false;
        for &id1 in ids.iter() {
            for &id2 in ids.iter() {
                let current_dist = distances.get(&(id1, id2));

                // For each neighbor, find the minimum current distance
                if let Some(new_dist) = edges
                    .get(&id1)
                    .unwrap()
                    .iter()
                    .filter_map(|&neighbor| {
                        distances
                            .get(&(neighbor, id2))
                            .map(|&distance| distance + 1)
                    })
                    .min()
                {
                    // Then if we don't have a current dist or this is better, save it
                    if current_dist.is_none() || new_dist < *current_dist.unwrap() {
                        distances.insert((id1, id2), new_dist);
                        changed = true;
                    }
                }
            }
        }

        // Once we don't find any new distances, the distance map is done
        if !changed {
            break;
        }
    }

    let dist_to_center = ids.len().isqrt() - 1;

    ids.iter()
        .find(|&&id| {
            corners
                .iter()
                .all(|&&corner_id| distances.get(&(id, corner_id)) == Some(&dist_to_center))
        })
        .unwrap()
        .to_string()
}

#[aoc::register]
fn part1_physicsish(input: &str) -> impl Into<String> {
    // Load the input into a graph defined by nodes (ids) and edges
    let mut ids: FxHashSet<usize> = FxHashSet::default();
    let mut edges: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();

    for line in input.lines() {
        let (id, values) = line.split_once("-").unwrap();
        let id = id.parse::<usize>().unwrap();
        ids.insert(id);

        for neighbor_id in values.split(",") {
            let neighbor_id = neighbor_id.parse::<usize>().unwrap();
            ids.insert(neighbor_id);

            edges.entry(id).or_default().insert(neighbor_id);
            edges.entry(neighbor_id).or_default().insert(id);
        }
    }

    let mut locations = FxHashMap::default();
    let mut x = 0f32;
    let mut y = 0f32;

    let width = ids.len().isqrt() as f32;

    for &id in ids.iter() {
        locations.insert(id, (x, y));
        x += 1f32;
        if x >= width {
            x = 0f32;
            y += 1f32;
        }
    }

    let mut new_locations = FxHashMap::default();
    for _ in 0..10_000 {
        let mut all_center = ids
            .iter()
            .map(|neighbor_id| locations.get(neighbor_id).unwrap())
            .fold((0f32, 0f32), |(ax, ay), (nx, ny)| (ax + nx, ay + ny));

        all_center.0 /= ids.len() as f32;
        all_center.1 /= ids.len() as f32;

        for id in ids.iter() {
            let location = locations.get(id).unwrap();
            let mut new_location = *location;

            // Move towards the center of our neighbors
            let mut neighbor_center = edges
                .get(id)
                .unwrap()
                .iter()
                .map(|neighbor_id| locations.get(neighbor_id).unwrap())
                .fold((0f32, 0f32), |(ax, ay), (nx, ny)| (ax + nx, ay + ny));

            neighbor_center.0 /= edges.get(id).unwrap().len() as f32;
            neighbor_center.1 /= edges.get(id).unwrap().len() as f32;

            let direction = (
                neighbor_center.0 - location.0,
                neighbor_center.1 - location.1,
            );
            let direction_length = (direction.0 * direction.0 + direction.1 * direction.1).sqrt();
            if direction_length > 0f32 {
                new_location.0 += direction.0 / direction_length * 1.0f32;
                new_location.1 += direction.1 / direction_length * 1.0f32;
            }

            // Move away from the center of all nodes
            let direction = (all_center.0 - location.0, all_center.1 - location.1);
            let direction_length = (direction.0 * direction.0 + direction.1 * direction.1).sqrt();

            if direction_length > 0f32 {
                new_location.0 -= direction.0 / direction_length * 1.0f32;
                new_location.1 -= direction.1 / direction_length * 1.0f32;
            }

            new_locations.insert(*id, new_location);
        }

        std::mem::swap(&mut locations, &mut new_locations);
        new_locations.clear();
    }

    // Calculate the final center
    let mut all_center = ids
        .iter()
        .map(|neighbor_id| locations.get(neighbor_id).unwrap())
        .fold((0f32, 0f32), |(ax, ay), (nx, ny)| (ax + nx, ay + ny));

    all_center.0 /= ids.len() as f32;
    all_center.1 /= ids.len() as f32;

    // And find the node closest to that point
    let mut best_id = 0;
    let mut best_distance = f32::MAX;

    for id in ids.iter() {
        let dx = locations.get(id).unwrap().0 - all_center.0;
        let dy = locations.get(id).unwrap().1 - all_center.1;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist < best_distance {
            best_id = *id;
            best_distance = dist;
        }
    }

    best_id.to_string()
}

#[aoc::register_render(sample = 50)]
fn part1_physicsish_render(input: &str) {
    const SVG_WIDTH: usize = 800;
    const SVG_HEIGHT: usize = 800;

    fn graph_svg(
        ids: &FxHashSet<usize>,
        edges: &FxHashMap<usize, FxHashSet<usize>>,
        locations: &FxHashMap<usize, (f32, f32)>,
        iteration: usize,
    ) -> String {
        let (min_x, max_x, min_y, max_y) = locations.values().fold(
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
            |(min_x, max_x, min_y, max_y), &(x, y)| {
                (min_x.min(x), max_x.max(x), min_y.min(y), max_y.max(y))
            },
        );
        let scale = 740.0 / (max_x - min_x).max(max_y - min_y).max(1.0);
        let project =
            |(x, y): (f32, f32)| (30.0 + (x - min_x) * scale, 770.0 - (y - min_y) * scale);

        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><rect width="100%" height="100%" fill="#151c20"/><text x="20" y="24" font-family="monospace" font-size="14" fill="#e6ece8">iteration {iteration}</text>"##
        );

        for (&id, neighbors) in edges {
            let a = project(locations[&id]);
            for &neighbor in neighbors {
                if id < neighbor {
                    let b = project(locations[&neighbor]);
                    svg.push_str(&format!(
                        r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#43535a" stroke-width="1"/>"##,
                        a.0, a.1, b.0, b.1
                    ));
                }
            }
        }

        for id in ids {
            let (x, y) = project(locations[id]);
            svg.push_str(&format!(
                r##"<circle cx="{x}" cy="{y}" r="2.5" fill="#62c99a"/>"##
            ));
        }

        svg.push_str("</svg>");
        svg
    }

    // Load the input into a graph defined by nodes (ids) and edges
    let mut ids: FxHashSet<usize> = FxHashSet::default();
    let mut edges: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();

    for line in input.lines() {
        let (id, values) = line.split_once("-").unwrap();
        let id = id.parse::<usize>().unwrap();
        ids.insert(id);

        for neighbor_id in values.split(",") {
            let neighbor_id = neighbor_id.parse::<usize>().unwrap();
            ids.insert(neighbor_id);

            edges.entry(id).or_default().insert(neighbor_id);
            edges.entry(neighbor_id).or_default().insert(id);
        }
    }

    let mut locations = FxHashMap::default();
    let mut x = 0f32;
    let mut y = 0f32;

    let width = ids.len().isqrt() as f32;

    for &id in ids.iter() {
        locations.insert(id, (x, y));
        x += 1f32;
        if x >= width {
            x = 0f32;
            y += 1f32;
        }
    }

    let mut new_locations = FxHashMap::default();
    for iteration in 0..10_000 {
        let mut all_center = ids
            .iter()
            .map(|neighbor_id| locations.get(neighbor_id).unwrap())
            .fold((0f32, 0f32), |(ax, ay), (nx, ny)| (ax + nx, ay + ny));

        all_center.0 /= ids.len() as f32;
        all_center.1 /= ids.len() as f32;

        for id in ids.iter() {
            let location = locations.get(id).unwrap();
            let mut new_location = *location;

            // Move towards the center of our neighbors
            let mut neighbor_center = edges
                .get(id)
                .unwrap()
                .iter()
                .map(|neighbor_id| locations.get(neighbor_id).unwrap())
                .fold((0f32, 0f32), |(ax, ay), (nx, ny)| (ax + nx, ay + ny));

            neighbor_center.0 /= edges.get(id).unwrap().len() as f32;
            neighbor_center.1 /= edges.get(id).unwrap().len() as f32;

            let direction = (
                neighbor_center.0 - location.0,
                neighbor_center.1 - location.1,
            );
            let direction_length = (direction.0 * direction.0 + direction.1 * direction.1).sqrt();
            if direction_length > 0f32 {
                new_location.0 += direction.0 / direction_length * 1.0f32;
                new_location.1 += direction.1 / direction_length * 1.0f32;
            }

            // Move away from the center of all nodes
            let direction = (all_center.0 - location.0, all_center.1 - location.1);
            let direction_length = (direction.0 * direction.0 + direction.1 * direction.1).sqrt();

            if direction_length > 0f32 {
                new_location.0 -= direction.0 / direction_length * 1.0f32;
                new_location.1 -= direction.1 / direction_length * 1.0f32;
            }

            new_locations.insert(*id, new_location);
        }

        std::mem::swap(&mut locations, &mut new_locations);
        new_locations.clear();

        aoc::render_svg_frame!(
            SVG_WIDTH,
            SVG_HEIGHT,
            graph_svg(&ids, &edges, &locations, iteration)
        );
    }

    aoc::render_svg!(final_state, graph_svg(&ids, &edges, &locations, 10_000));
}

fn build_grid(input: &str) -> FxHashMap<(usize, usize), usize> {
    // Load the input into a graph defined by nodes (ids) and edges
    let mut ids: FxHashSet<usize> = FxHashSet::default();
    let mut edges: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();

    for line in input.lines() {
        let (id, values) = line.split_once("-").unwrap();
        let id = id.parse::<usize>().unwrap();
        ids.insert(id);

        for neighbor_id in values.split(",") {
            let neighbor_id = neighbor_id.parse::<usize>().unwrap();
            ids.insert(neighbor_id);

            edges.entry(id).or_default().insert(neighbor_id);
            edges.entry(neighbor_id).or_default().insert(id);
        }
    }

    // Find the outside edge
    // Start in one corner, then keep finding the next 'outside' node (3 or 2 neighbors) until we finish
    // TODO: Technically we actually only need two edges for how we're expanding this

    let first_corner = *ids
        .iter()
        .find(|id| edges.get(id).unwrap().len() == 2)
        .unwrap();

    let mut border = vec![first_corner];
    let mut current = first_corner;

    while let Some(&next) = edges
        .get(&current)
        .unwrap()
        .iter()
        .find(|&neighbor| edges.get(neighbor).unwrap().len() < 4 && !border.contains(neighbor))
    {
        border.push(next);
        current = next;
    }

    // Assign each border id a location wrapping around from the outside
    let mut locations = FxHashMap::default();
    let offset_max = border.len() / 4;

    for offset in 0..offset_max {
        // Top (left to right)
        locations.insert((offset, 0), border[offset]);

        // Right (top to bottom)
        locations.insert((offset_max, offset), border[offset_max + offset]);

        // Bottom (right to left)
        locations.insert(
            (offset_max - offset, offset_max),
            border[2 * offset_max + offset],
        );

        // Left (bottom to top)
        locations.insert((0, offset_max - offset), border[3 * offset_max + offset]);
    }

    // Now, fill in the rest of the nodes
    // We'll go top to bottom left to right, filling each node based on its top and left neighbor
    // Those should always have been assigned and there should always be exactly 1 node with those in its neighbor list
    let mut assigned = border.clone();

    for y in 1..offset_max {
        for x in 1..offset_max {
            let above = locations[&(x, y - 1)];
            let left = locations[&(x - 1, y)];

            let next = *edges
                .iter()
                .find(|(id, neighbors)| {
                    neighbors.contains(&above)
                        && neighbors.contains(&left)
                        && !assigned.contains(id)
                })
                .unwrap()
                .0;

            locations.insert((x, y), next);
            assigned.push(next);
        }
    }

    locations
}

#[aoc::register]
fn part1_grid(input: &str) -> impl Into<String> {
    let grid = build_grid(input);
    let width = grid.keys().max().unwrap().0;

    grid[&(width / 2, width / 2)].to_string()
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let grid = build_grid(input);
    let grid_inv: FxHashMap<usize, (usize, usize)> =
        grid.iter().map(|(&loc, &id)| (id, loc)).collect();

    // These are the mappings that we're given from the problem statement
    let source = [grid_inv[&1], grid_inv[&2], grid_inv[&3]];
    let target = [(47.0, 30.0), (29.0, 59.0), (56.0, 35.0)];

    // Calculate an affine translation that will convert our grid map from part 1 to the given coordinate system
    let (x1, y1) = (source[0].0 as f64, source[0].1 as f64);
    let (x2, y2) = (source[1].0 as f64, source[1].1 as f64);
    let (x3, y3) = (source[2].0 as f64, source[2].1 as f64);

    let dx21 = x2 - x1;
    let dy21 = y2 - y1;
    let dx31 = x3 - x1;
    let dy31 = y3 - y1;

    let determinant = dx21 * dy31 - dx31 * dy21;

    // Here's the actual transformation function!
    let transform = |point: (usize, usize)| {
        let dx = point.0 as f64 - x1;
        let dy = point.1 as f64 - y1;
        let u = (dx * dy31 - dx31 * dy) / determinant;
        let v = (dx21 * dy - dy21 * dx) / determinant;
        let x = target[0].0 + u * (target[1].0 - target[0].0) + v * (target[2].0 - target[0].0);
        let y = target[0].1 + u * (target[1].1 - target[0].1) + v * (target[2].1 - target[0].1);
        (x.round() as isize, y.round() as isize)
    };

    // Where would the node id 2026 go?
    let (x, y) = transform(grid_inv[&2026]);
    format!("{x},{y}")
}

#[aoc::register]
fn part2_brute_force(input: &str) -> impl Into<String> {
    let grid = build_grid(input);
    let grid_inv: FxHashMap<usize, (usize, usize)> =
        grid.iter().map(|(&location, &id)| (id, location)).collect();

    let source: [(usize, usize); 3] = [grid_inv[&1], grid_inv[&2], grid_inv[&3]];
    let target: [(isize, isize); 3] = [(47, 30), (29, 59), (56, 35)];

    for symmetry in 0..8 {
        let transform = |(x, y): (usize, usize)| -> (isize, isize) {
            let (x, y) = (x as isize, y as isize);
            match symmetry {
                0 => (x, y),
                1 => (-y, x),
                2 => (-x, -y),
                3 => (y, -x),
                4 => (-x, y),
                5 => (x, -y),
                6 => (y, x),
                _ => (-y, -x),
            }
        };

        let transformed_first = transform(source[0]);
        let translation = (
            target[0].0 - transformed_first.0,
            target[0].1 - transformed_first.1,
        );
        let maps_anchor_points = source.iter().zip(target).all(|(&point, expected)| {
            let mapped = transform(point);
            (mapped.0 + translation.0, mapped.1 + translation.1) == expected
        });

        if maps_anchor_points {
            let mapped = transform(grid_inv[&2026]);
            return format!("{},{}", mapped.0 + translation.0, mapped.1 + translation.1);
        }
    }

    "No grid symmetry matches the known points".to_string()
}

aoc::test!(
    text = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
", 
    [part1, part1_distance] => "6"
);

aoc::test!(
    file = "input/2026/day6.txt",
    [part1, /* part1_distance */] => "680",
    [part2, part2_brute_force] => "31,49"
);
