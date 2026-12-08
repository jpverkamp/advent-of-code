use fxhash::FxHashMap;
use itertools::Itertools;

aoc::main!(day8);

#[derive(Clone, Debug)]
struct AnticryptographicalStringGenerator {
    state: Vec<char>,
    next_i: usize,
    output_i: usize,
}

impl AnticryptographicalStringGenerator {
    fn new(seed: &str) -> Self {
        Self {
            state: seed.chars().collect(),
            next_i: 1,
            output_i: 0,
        }
    }

    fn extend(&mut self) {
        let lo = self.next_i - 1;
        let hi = self.next_i + self.next_i - 1;
        let rev_start = self.state.len();

        self.state.extend_from_within(lo..hi);
        self.state[rev_start..].reverse();

        self.next_i += 1;

        log::debug!(
            "extended at i={} to {}",
            self.next_i - 1,
            self.state.iter().collect::<String>()
        );
    }
}

impl Iterator for AnticryptographicalStringGenerator {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        while self.output_i >= self.state.len() {
            self.extend();
        }

        let next = self.state[self.output_i];
        self.output_i += 1;

        log::debug!("output at {}: {}", self.output_i - 1, next);

        Some(next)
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let input_values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_vec();

    let seed = input_values[0];
    let start = input_values[1].parse::<usize>().unwrap();
    let length = input_values[2].parse::<usize>().unwrap();

    AnticryptographicalStringGenerator::new(seed)
        .skip(start - 1)
        .take(length)
        .collect::<String>()
}

#[aoc::register_render(scale = 8, speed_up = true, speed_up_delay = 120)]
fn part1_render(input: &str) {
    let input_values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_vec();

    let seed = input_values[0];
    let start = input_values[1].parse::<usize>().unwrap();
    let length = input_values[2].parse::<usize>().unwrap();

    let chars = seed.chars().unique().collect_vec();
    let mut char_colors = Vec::new();
    for i in 0..chars.len() {
        let hue = (360 * i / chars.len()) as f64;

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

        char_colors.push((r.round() as u8, g.round() as u8, b.round() as u8))
    }
    let char_colors = chars
        .into_iter()
        .zip(char_colors.into_iter())
        .collect::<FxHashMap<_, _>>();

    let mut ohno = AnticryptographicalStringGenerator::new(seed);

    const ROW_SIZE: usize = 60;
    const COL_SIZE: usize = 30;
    for i in 0..(start + length + 1) {
        aoc::render_frame!(ROW_SIZE, COL_SIZE, |x, y| {
            let pixel_i = y * ROW_SIZE + x;

            if pixel_i == i {
                (255, 255, 255)
            } else if pixel_i < ohno.state.len() {
                let (r, g, b) = char_colors[&ohno.state[pixel_i]];

                if pixel_i >= ohno.next_i - 2 && pixel_i < 2 * (ohno.next_i - 1) - 1 {
                    // Copy from section
                    (r, g, b)
                } else if pixel_i > ohno.state.len() - ohno.next_i - 1 {
                    // Copy to
                    (r, g, b)
                } else {
                    (3 * r / 4, 3 * g / 4, 3 * g / 4)
                }
            } else {
                (0, 0, 0)
            }
        });

        ohno.next();
    }
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let input_values = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_vec();

    let seed = input_values[0].chars().collect_vec();
    let start = input_values[1].parse::<usize>().unwrap() + 100000000000000;
    let length = input_values[2].parse::<usize>().unwrap();

    fn char_at(seed: &[char], mut index: usize) -> char {
        if index < seed.len() {
            return seed[index];
        }

        // Each time you extend the password by the next N you have grown a total of sum(1..=N) characters
        // So first, we need to calculate which block we ended up in
        // sum(1..=N) = N(N+1)/2; solving this gives us the `block`

        let offset = index - seed.len();
        let mut block = (((8.0 * offset as f64 + 1.0).sqrt() + 1.0) / 2.0).floor() as usize;

        // Now, we know where the character is in our block; repeatedly work backwards into previous blocks
        // The index is the only thing that has to move here, when we're in the first block/seed
        // Then we have the seed character that became the target character

        loop {
            if index < seed.len() {
                return seed[index];
            }

            let previous_len = seed.len() + (block - 1) * block / 2;
            if index >= previous_len {
                index = 2 * block - 2 - (index - previous_len);
            }
            block -= 1;
        }
    }

    (0..length)
        .map(|i| char_at(&seed, start + i - 1))
        .collect::<String>()
}

aoc::test!(
    text = "\
Seed: abcde
Password start: 60
Password length: 8
", 
    [part1] => "dceacbed",
    [part2] => "edebcaac"
);

aoc::test!(
    file = "input/2026/day8.txt",
    [part1] => "mdjtkvmdqwdjwvmd",
    [part2] => "wtkvvwjdqwtkdmvw"
);
