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

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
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

aoc::test!(text = "rybryb", [part2, part2_sort] => "32");
aoc::test!(text = "vrvbvg", [part2, part2_sort] => "33");
aoc::test!(text = "groovyyoyo", [part2, part2_sort] => "55");
aoc::test!(text = "roygbvroygbvroygbv", [part2, part2_sort] => "103");
aoc::test!(text = "r", [part2, part2_sort] => "6");
aoc::test!(text = "yv", [part2, part2_sort] => "8");
aoc::test!(text = "yv\n", [part2, part2_sort] => "8");
aoc::test!(text = "", [part2, part2_sort] => "0");

aoc::test!(
    file = "input/2026/day2.txt",
    [part1_math, part1_cycle] => "3527",
    [part2, part2_sort] => "5851"
);
