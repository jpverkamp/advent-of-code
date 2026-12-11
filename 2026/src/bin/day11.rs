use itertools::Itertools;

aoc::main!(day11);

#[derive(Debug, Clone)]
enum Instruction {
    Add(isize),
    SubFrom(isize),
    IfLess(isize, Box<Instruction>),
    IfGreater(isize, Box<Instruction>),
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let parts = value.split_ascii_whitespace().collect_vec();

        let instruction = if parts[3] == "+" {
            Instruction::Add(parts[4].parse().unwrap())
        } else if parts[3] == "-" {
            Instruction::SubFrom(parts[2].parse().unwrap())
        } else {
            panic!("unknown expression form {value}");
        };

        if parts.len() > 5 {
            if parts[7] == "<" {
                Instruction::IfLess(parts[8].parse().unwrap(), Box::new(instruction))
            } else if parts[7] == ">" {
                Instruction::IfGreater(parts[8].parse().unwrap(), Box::new(instruction))
            } else {
                panic!("unknown if form {value}");
            }
        } else {
            instruction
        }
    }
}

impl Instruction {
    fn apply(&self, acc: isize) -> isize {
        match self {
            Instruction::Add(v) => acc + v,
            Instruction::SubFrom(v) => v - acc,
            Instruction::IfLess(c, inner) => {
                if acc < *c {
                    inner.apply(acc)
                } else {
                    acc
                }
            }
            Instruction::IfGreater(c, inner) => {
                if acc > *c {
                    inner.apply(acc)
                } else {
                    acc
                }
            }
        }
    }

    // Given a range of values, split into 0, 1, or 2 ranges that 'unapplying' a value could result in
    // Non conditionals will always return a single value
    // Conditionals will return:
    // - 0 values if the entire range is outside of the conditional and too high/low
    // - 1 value if the entire range is outside and not too high/low
    // - 2 values if the conditional is within the range, splitting into two different possibilities
    fn unapply_range(&self, lo: isize, hi: isize) -> Vec<(isize, isize)> {
        match self {
            Instruction::Add(value) => vec![(lo - *value, hi - *value)],
            Instruction::SubFrom(value) => vec![(*value - hi, *value - lo)],
            Instruction::IfLess(threshold, inner) => {
                let threshold = *threshold;
                let mut ranges: Vec<_> = inner
                    .unapply_range(lo, hi)
                    .into_iter()
                    .filter_map(|(start, end)| {
                        let end = end.min(threshold - 1);
                        (start <= end).then_some((start, end))
                    })
                    .collect();
                if hi >= threshold {
                    ranges.push((lo.max(threshold), hi));
                }
                ranges
            }
            Instruction::IfGreater(threshold, inner) => {
                let threshold = *threshold;
                let mut ranges: Vec<_> = inner
                    .unapply_range(lo, hi)
                    .into_iter()
                    .filter_map(|(start, end)| {
                        let start = start.max(threshold + 1);
                        (start <= end).then_some((start, end))
                    })
                    .collect();
                if lo <= threshold {
                    ranges.push((lo, hi.min(threshold)));
                }
                ranges
            }
        }
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    input
        .lines()
        .fold(2026, |acc, line| Instruction::from(line).apply(acc))
        .to_string()
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    input
        .lines()
        .rev()
        .map(Instruction::from)
        .fold(vec![(2026, 2026)], |ranges, instruction| {
            log::debug!("applying {instruction:?} to {} ranges", ranges.len());

            // Start with the 'range' of just 2026 and repeatedly unapply the function
            // As mentioned in the function definition, this will result in 0, 1, or 2 ranges for each range
            let mut candidates = ranges
                .into_iter()
                .flat_map(|(lo, hi)| instruction.unapply_range(lo, hi))
                .collect_vec();

            // Now, merge resulting overlapping ranges (so if we have 0..10 and 5..15 we should only have 0..15)
            // We very quickly get to hundreds of millions of ranges if we don't do this, even with this we end up with hundreds of thousands
            candidates.sort();
            let mut merged: Vec<(isize, isize)> = Vec::new();
            for (lo, hi) in candidates {
                if let Some((_, previous_hi)) = merged.last_mut()
                    && lo <= previous_hi.saturating_add(1)
                {
                    *previous_hi = (*previous_hi).max(hi);
                } else {
                    merged.push((lo, hi));
                }
            }
            merged
        })
        .into_iter()
        .map(|(lo, hi)| (hi - lo + 1) as usize)
        .sum::<usize>()
        .to_string()
}

fn reverse_range_step(ranges: &[(isize, isize)], instruction: &Instruction) -> Vec<(isize, isize)> {
    let mut candidates = ranges
        .iter()
        .flat_map(|&(lo, hi)| instruction.unapply_range(lo, hi))
        .collect_vec();

    candidates.sort_unstable();

    let mut merged: Vec<(isize, isize)> = Vec::new();
    for (lo, hi) in candidates {
        if let Some((_, previous_hi)) = merged.last_mut()
            && lo <= previous_hi.saturating_add(1)
        {
            *previous_hi = (*previous_hi).max(hi);
        } else {
            merged.push((lo, hi));
        }
    }

    merged
}

fn reverse_range_bounds(instructions: &[Instruction]) -> (isize, isize) {
    let mut ranges = vec![(2026, 2026)];
    let mut minimum = 2026;
    let mut maximum = 2026;

    for instruction in instructions {
        ranges = reverse_range_step(&ranges, instruction);
        if let (Some(&(lo, _)), Some(&(_, hi))) = (ranges.first(), ranges.last()) {
            minimum = minimum.min(lo);
            maximum = maximum.max(hi);
        }
    }

    (minimum, maximum)
}

fn range_density(ranges: &[(isize, isize)], bounds: (isize, isize), width: usize) -> Vec<u8> {
    let minimum = bounds.0 as i128;
    let span = bounds.1 as i128 - minimum + 1;
    let mut index = 0;
    (0..width)
        .map(|column| {
            let start = minimum + span * column as i128 / width as i128;
            let end = (minimum + span * (column + 1) as i128 / width as i128 - 1).max(start);

            while index < ranges.len() && (ranges[index].1 as i128) < start {
                index += 1;
            }

            let covered: i128 = ranges[index..]
                .iter()
                .take_while(|&&(lo, _)| (lo as i128) <= end)
                .map(|&(lo, hi)| (hi as i128).min(end) - (lo as i128).max(start) + 1)
                .sum();

            if covered == 0 {
                0
            } else {
                let fraction = covered as f64 / (end - start + 1) as f64;
                (32.0 + 223.0 * (999.0 * fraction).ln_1p() / 1000.0f64.ln()).round() as u8
            }
        })
        .collect()
}

#[aoc::register_render(fps = 12)]
fn part2_render_timeline(input: &str) {
    const WIDTH: usize = 768;
    const HEIGHT: usize = 512;

    let instructions: Vec<_> = input.lines().rev().map(Instruction::from).collect();
    let bounds = reverse_range_bounds(&instructions);
    let steps = instructions.len() + 1;

    let mut ranges = vec![(2026, 2026)];
    let mut history = vec![range_density(&ranges, bounds, WIDTH)];

    aoc::render_frame!(WIDTH, HEIGHT, |x: usize, y: usize| {
        let step = y * steps / HEIGHT;
        let intensity = history.get(step).map_or(0, |row| row[x]);
        (intensity, intensity, intensity)
    });

    for instruction in &instructions {
        ranges = reverse_range_step(&ranges, instruction);
        history.push(range_density(&ranges, bounds, WIDTH));

        aoc::render_frame!(WIDTH, HEIGHT, |x: usize, y: usize| {
            let step = y * steps / HEIGHT;
            let intensity = history.get(step).map_or(0, |row| row[x]);
            (intensity, intensity, intensity)
        });
    }

    aoc::render_image!(result, WIDTH, HEIGHT, |x: usize, y: usize| {
        let step = y * steps / HEIGHT;
        let intensity = history.get(step).map_or(0, |row| row[x]);
        (intensity, intensity, intensity)
    });
}

aoc::test!(
    text = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
", 
    [part1] => "3545",
    [part2] => "40"
);

aoc::test!(
    file = "input/2026/day11.txt",
    [part1] => "5083369",
    [part2] => "175503000579814"
);
