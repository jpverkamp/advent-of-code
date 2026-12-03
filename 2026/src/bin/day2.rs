aoc::main!(day2);

fn index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("{c} is not a color"),
    }
}

#[aoc::register]
fn part1_math(input: &str) -> impl Into<String> {
    // Advancing is easy
    // Staying on the same color just goes one loop around
    // Going 'back' a color is 6 - the difference

    let mut current = 0;
    let mut dist = 0;

    for c in input.chars().take_while(|&c| c != '\n') {
        let next = index(c);
        let delta = if current == next {
            6
        } else if current > next {
            6 - current + next
        } else {
            next - current
        };

        dist += delta;
        current = next;
    }

    dist.to_string()
}

#[aoc::register]
fn part1_cycle(input: &str) -> impl Into<String> {
    // Create a literal infinite cycle of waypoints and just advance through it

    let mut waypoints = "roygbv".chars().cycle();
    waypoints.next();

    let mut dist = 0;

    for c in input.chars().take_while(|&c| c != '\n') {
        for n in waypoints.by_ref() {
            dist += 1;
            if n == c {
                break;
            }
        }
    }

    dist.to_string()
}

#[aoc::register]
fn part1_cycle_enumerate(input: &str) -> impl Into<String> {
    // Use enumerate to count distant and find to advance

    let mut waypoints = "roygbv".chars().cycle().enumerate().skip(1).peekable();

    for c in input.chars().take_while(|&c| c != '\n') {
        waypoints.find(|&(_, w)| c == w);
    }

    (waypoints.next().unwrap().0 - 1).to_string()
}

#[aoc::register_render(sample = 10)]
fn part1_render(input: &str) {
    const WIDTH: usize = 640;
    const HEIGHT: usize = 360;

    const COLORS: [(u8, u8, u8); 6] = [
        (255, 92, 92),
        (255, 159, 72),
        (255, 221, 78),
        (82, 222, 133),
        (89, 160, 255),
        (190, 130, 255),
    ];
    const DIGITS: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 1, 1, 1],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];

    fn frame(
        input: &[usize],
        target: usize,
        distance: usize,
    ) -> impl Fn(usize, usize) -> (u8, u8, u8) + '_ {
        let digits = distance.to_string().into_bytes();
        let page = target.min(input.len().saturating_sub(1)) / 1000;
        move |x, y| {
            let background = (24, 31, 35);
            let light = (239, 244, 238);

            let digits_start = 620usize.saturating_sub(digits.len() * 12);
            if (5..20).contains(&y) && x >= digits_start {
                let offset = x - digits_start;
                if let Some(&digit) = digits.get(offset / 12) {
                    let column = (offset % 12) / 3;
                    if column < 3
                        && DIGITS[(digit - b'0') as usize][(y - 5) / 3] & (4 >> column) != 0
                    {
                        return light;
                    }
                }
            }

            if (20..620).contains(&x) && (30..270).contains(&y) {
                let column = (x - 20) / 12;
                let row = (y - 30) / 12;
                let position = page * 1000 + row * 50 + column;
                let local_x = (x - 20) % 12;
                let local_y = (y - 30) % 12;
                if local_x < 10
                    && local_y < 10
                    && let Some(&color) = input.get(position)
                {
                    if position == target {
                        if !(2..8).contains(&local_x) || !(2..8).contains(&local_y) {
                            return light;
                        }
                        return COLORS[color];
                    }
                    return COLORS[color];
                }
            }

            if (290..342).contains(&y) {
                let slot = (x + 28) / 64;
                let local_x = (x + 28) % 64;
                if local_x < 52 {
                    let color = (distance as isize + slot as isize - 5).rem_euclid(6) as usize;
                    if slot == 5 {
                        if !(3..49).contains(&local_x) || !(293..339).contains(&y) {
                            return light;
                        }
                        return COLORS[color];
                    }
                    return COLORS[color];
                }
            }

            background
        }
    }

    let input: Vec<usize> = input
        .chars()
        .take_while(|&c| c != '\n')
        .map(index)
        .collect();
    let mut current = 0;
    let mut distance = 0;

    aoc::render_frame!(WIDTH, HEIGHT, frame(&input, 0, distance), force = true);
    for (target, &next) in input.iter().enumerate() {
        loop {
            current = (current + 1) % 6;
            distance += 1;
            aoc::render_frame!(WIDTH, HEIGHT, frame(&input, target, distance));
            if current == next {
                break;
            }
        }
    }
    aoc::render_frame!(
        WIDTH,
        HEIGHT,
        frame(&input, input.len(), distance),
        force = true
    );
    aoc::render_image!(frame, WIDTH, HEIGHT, frame(&input, input.len(), distance));
}

#[aoc::register]
fn part2_math(input: &str) -> impl Into<String> {
    // 6 for each length
    // Then subtract for each transition we have to make, like r => v is only 5 not 6

    let mut seen: [bool; 6] = [false; 6];
    let mut count = 0;
    for c in input.chars().take_while(|&c| c != '\n') {
        seen[index(c)] = true;
        count += 1;
    }

    let correction = (1..6).find(|&i| seen[i]).map_or(0, |i| 6 - i);

    (6 * count - correction).to_string()
}

#[aoc::register]
fn part2_sort(input: &str) -> impl Into<String> {
    // Sort so that we start with 'r' then go backwards through the colors

    let mut sorted: Vec<char> = input.chars().take_while(|&c| c != '\n').collect();
    sorted.sort_by(|a, b| {
        let a = index(*a).wrapping_sub(1);
        let b = index(*b).wrapping_sub(1);

        b.cmp(&a)
    });

    part1_math(&sorted.iter().collect::<String>()).into()
}

aoc::test!(text = "roygbv", [part1_math, part1_cycle, part1_cycle_enumerate] => "11");
aoc::test!(text = "vbgyor", [part1_math, part1_cycle, part1_cycle_enumerate] => "30");
aoc::test!(text = "vvvvvv", [part1_math, part1_cycle, part1_cycle_enumerate] => "35");
aoc::test!(text = "obbvb", [part1_math, part1_cycle, part1_cycle_enumerate] => "16");

aoc::test!(text = "rybryb", [part2_math, part2_sort] => "32");
aoc::test!(text = "vrvbvg", [part2_math, part2_sort] => "33");
aoc::test!(text = "groovyyoyo", [part2_math, part2_sort] => "55");
aoc::test!(text = "roygbvroygbvroygbv", [part2_math, part2_sort] => "103");

aoc::test!(
    file = "input/2026/day2.txt",
    [part1_math, part1_cycle] => "3527",
    [part2_math, part2_sort] => "5851"
);
