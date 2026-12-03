use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;

aoc::main!(day3);

fn random_rect_color() -> (u8, u8, u8) {
    (
        rand::random_range(0..=64),
        rand::random_range(0..=64),
        rand::random_range(0..=64),
    )
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let mut points: FxHashSet<(usize, usize)> = FxHashSet::default();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    let mut rects = 0;

    for p1 in points.iter() {
        for p2 in points.iter() {
            if p1 == p2 || p2.0 <= p1.0 || p2.1 != p1.1 {
                continue;
            }

            let size = p2.0 - p1.0;

            let p3 = (p1.0, p1.1 + size);
            let p4 = (p1.0 + size, p1.1 + size);

            if points.contains(&p3) && points.contains(&p4) {
                rects += 1;
            }
        }
    }

    rects.to_string()
}

#[aoc::register_render(scale = 4, sample = 2, speed_up = true, speed_up_delay = 60)]
fn part1_render(input: &str) {
    let mut points: FxHashSet<(usize, usize)> = FxHashSet::default();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    let width = points.iter().map(|(x, _)| x).max().unwrap() + 1;
    let height = points.iter().map(|(_, y)| y).max().unwrap() + 1;

    let mut old_rect_points = FxHashMap::default();

    for p1 in points.iter().sorted() {
        for p2 in points.iter().sorted() {
            if p1 == p2 || p2.0 <= p1.0 || p2.1 != p1.1 {
                continue;
            }

            let size = p2.0 - p1.0;

            if p1.1 + size > height {
                continue;
            }

            let p3 = (p1.0, p1.1 + size);
            let p4 = (p1.0 + size, p1.1 + size);

            let valid = points.contains(&p3) && points.contains(&p4);

            let on_rect = |x, y| {
                (x == p1.0 && y >= p1.1 && y <= p1.1 + size)
                    || (x == p1.0 + size && y >= p1.1 && y <= p1.1 + size)
                    || (y == p1.1 && x >= p1.0 && x <= p1.0 + size)
                    || (y == p1.1 + size && x >= p1.0 && x <= p1.0 + size)
            };

            let pixel = |x, y| {
                let p = (x, y);
                if &p == p1 || &p == p2 || p == p3 || p == p4 {
                    (255, 0, 0)
                } else if points.contains(&p) {
                    (0, 128, 0)
                } else if on_rect(x, y) {
                    if valid { (255, 0, 0) } else { (64, 64, 0) }
                } else if let Some(&color) = old_rect_points.get(&p) {
                    color
                } else {
                    (0, 0, 0)
                }
            };

            if valid {
                aoc::render_frame!(width, height, pixel, force = false);
                let color = random_rect_color();
                for offset in 0..=size {
                    old_rect_points.insert((p1.0 + offset, p1.1), color);
                    old_rect_points.insert((p1.0 + offset, p3.1), color);
                    old_rect_points.insert((p1.0, p1.1 + offset), color);
                    old_rect_points.insert((p2.0, p1.1 + offset), color);
                }
            } else {
                aoc::render_frame!(width, height, pixel);
            }
        }
    }

    aoc::render_frame!(
        width,
        height,
        |x, y| {
            let p = (x, y);
            if points.contains(&p) {
                (0, 128, 0)
            } else if let Some(&color) = old_rect_points.get(&p) {
                color
            } else {
                (0, 0, 0)
            }
        },
        force = true
    );
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let mut points: FxHashSet<(usize, usize)> = FxHashSet::default();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    let mut rects = 0;

    for p1 in points.iter() {
        for p2 in points.iter() {
            if p1 == p2 || p2.0 <= p1.0 || p2.1 < p1.1 {
                continue;
            }

            let dx = p2.0 - p1.0;
            let dy = p2.1 - p1.1;

            if p1.0 < dy {
                continue;
            }

            let p3 = (p1.0 - dy, p1.1 + dx);
            let p4 = (p3.0 + dx, p3.1 + dy);

            if points.contains(&p3) && points.contains(&p4) {
                rects += 1;
            }
        }
    }

    rects.to_string()
}

#[aoc::register_render(scale = 4, sample = 16, speed_up = true, speed_up_delay = 30)]
fn part2_render(input: &str) {
    let mut points: FxHashSet<(usize, usize)> = FxHashSet::default();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    let width = points.iter().map(|(x, _)| x).max().unwrap() + 1;
    let height = points.iter().map(|(_, y)| y).max().unwrap() + 1;

    let mut old_rect_points = FxHashMap::default();

    for (point_index, p1) in points.iter().sorted().enumerate() {
        if point_index == points.len() / 2 {
            aoc::render_image!(halfway_state, width, height, |x, y| {
                let p = (x, y);
                if points.contains(&p) {
                    (0, 128, 0)
                } else if let Some(&color) = old_rect_points.get(&p) {
                    color
                } else {
                    (0, 0, 0)
                }
            });
        }

        for p2 in points.iter().sorted() {
            if p1 == p2 || p2.0 <= p1.0 || p2.1 < p1.1 {
                continue;
            }

            let dx = p2.0 - p1.0;
            let dy = p2.1 - p1.1;

            if p1.0 < dy || p2.1 + dx > height {
                continue;
            }

            let p3 = (p1.0 - dy, p1.1 + dx);
            let p4 = (p3.0 + dx, p3.1 + dy);
            let valid = points.contains(&p3) && points.contains(&p4);

            let mut rect_points = FxHashSet::default();
            for (start, end) in [(*p1, *p2), (*p2, p4), (p4, p3), (p3, *p1)] {
                let (mut x, mut y) = (start.0 as isize, start.1 as isize);
                let (end_x, end_y) = (end.0 as isize, end.1 as isize);
                let dx = (end_x - x).abs();
                let dy = -(end_y - y).abs();
                let step_x = (end_x - x).signum();
                let step_y = (end_y - y).signum();
                let mut error = dx + dy;

                loop {
                    rect_points.insert((x as usize, y as usize));
                    if x == end_x && y == end_y {
                        break;
                    }
                    let twice_error = 2 * error;
                    if twice_error >= dy {
                        error += dy;
                        x += step_x;
                    }
                    if twice_error <= dx {
                        error += dx;
                        y += step_y;
                    }
                }
            }

            let on_rect = |x, y| rect_points.contains(&(x, y));

            let pixel = |x, y| {
                let p = (x, y);
                if &p == p1 || &p == p2 || p == p3 || p == p4 {
                    (255, 0, 0)
                } else if points.contains(&p) {
                    (0, 128, 0)
                } else if on_rect(x, y) {
                    if valid { (255, 0, 0) } else { (64, 64, 0) }
                } else if let Some(&color) = old_rect_points.get(&p) {
                    color
                } else {
                    (0, 0, 0)
                }
            };

            if valid {
                aoc::render_frame!(width, height, pixel, force = false);
                let color = random_rect_color();
                old_rect_points.extend(rect_points.iter().map(|&point| (point, color)));
            } else {
                aoc::render_frame!(width, height, pixel);
            }
        }
    }

    aoc::render_frame!(
        width,
        height,
        |x, y| {
            let p = (x, y);
            if points.contains(&p) {
                (0, 128, 0)
            } else if let Some(&color) = old_rect_points.get(&p) {
                color
            } else {
                (0, 0, 0)
            }
        },
        force = true
    );

    aoc::render_image!(final_state, width, height, |x, y| {
        let p = (x, y);
        if points.contains(&p) {
            (0, 128, 0)
        } else if let Some(&color) = old_rect_points.get(&p) {
            color
        } else {
            (0, 0, 0)
        }
    });
}

aoc::test!(
    text = "\
#.###
.##.#
##.##
.#.#.
.##.#
", 
    [part1] => "1"
);

aoc::test!(
    text = "\
.##..
.##.#
.....
#.##.
..##.
", 
    [part1] => "2"
);

aoc::test!(
    text = "\
#.#.#
.....
#.#.#
.....
#.#.#
", 
    [part1] => "5"
);

aoc::test!(
    text = "\
#####
#####
#####
#####
#####
", 
    [part1] => "30"
);

aoc::test!(
    text = "\
....#..
.......
#......
.......
......#
.......
..#....
", 
    [part2] => "1"
);

aoc::test!(
    text = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
", 
    [part2] => "6"
);

aoc::test!(
    text = "\
#.###
.##.#
##.##
.#.#.
.##.#
", 
    [part2] => "5"
);

aoc::test!(
    text = "\
#######
#######
#######
#######
#######
#######
#######
", 
    [part2] => "196"
);

aoc::test!(
    file = "input/2026/day3.txt",
    [part1] => "352",
    [part2] => "1794"
);
