aoc::main!(day5);

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Convert(char, char),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        if value == "oct" {
            Button::Octal
        } else if value == "bksp" {
            Button::Backspace
        } else if value.starts_with('*') {
            Button::Multiply(value.strip_prefix('*').unwrap().parse().unwrap())
        } else if value.starts_with('/') {
            Button::Divide(value.strip_prefix('/').unwrap().parse().unwrap())
        } else if value.len() == 4 {
            let chars = value.as_bytes();
            Button::Convert(chars[0] as char, chars[3] as char)
        } else {
            Button::Append(value.parse().unwrap())
        }
    }
}

impl Button {
    fn apply(&self, input: usize) -> usize {
        match self {
            Button::Append(v) => input * 10 + v,
            Button::Multiply(v) => input * v,
            Button::Divide(v) => input / v,
            Button::Convert(a, b) => input
                .to_string()
                .chars()
                .map(|c| if c == *a { *b } else { c })
                .collect::<String>()
                .parse()
                .unwrap(),
            Button::Octal => format!("{input:o}").parse().unwrap(),
            Button::Backspace => input / 10,
        }
    }
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = fxhash::FxHashSet::default();

    for b1 in buttons.iter() {
        for b2 in buttons.iter() {
            for b3 in buttons.iter() {
                let result = b3.apply(b2.apply(b1.apply(0)));

                if !values.contains(&result) {
                    log::debug!("{b1:?} {b2:?} {b3:?} -> {result}");
                }

                values.insert(result);
            }
        }
    }

    values.iter().sum::<usize>().to_string()
}

#[aoc::register]
fn part1_expand(input: &str) -> impl Into<String> {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = fxhash::FxHashSet::default();
    values.insert(0);

    for _ in 0..3 {
        let new_values = values
            .iter()
            .flat_map(|v| buttons.iter().map(|b| b.apply(*v)))
            .collect::<fxhash::FxHashSet<usize>>();

        values.extend(new_values);
    }

    values.iter().sum::<usize>().to_string()
}

#[aoc::register]
fn part2_hash(input: &str) -> impl Into<String> {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = fxhash::FxHashSet::default();
    values.insert(0);

    loop {
        let mut changed = false;

        for b in buttons.iter() {
            let mut new_values = fxhash::FxHashSet::default();
            for i in values.iter() {
                let r = b.apply(*i);
                if r < 10000 && !values.contains(&r) {
                    new_values.insert(r);
                    changed = true;
                }
            }
            values.extend(new_values.iter());
        }

        if !changed {
            break;
        }
    }

    values.iter().sum::<usize>().to_string()
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = [false; 10000];
    values[0] = true;

    loop {
        let mut changed = false;

        for b in buttons.iter() {
            for i in 0..10000 {
                if values[i] {
                    let r = b.apply(i);
                    if r < 10000 && !values[r] {
                        values[r] = true;
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    values
        .iter()
        .enumerate()
        .flat_map(|(i, b)| if *b { Some(i) } else { None })
        .sum::<usize>()
        .to_string()
}

#[aoc::register_render(scale = 4, sample = 2, speed_up = true, speed_up_delay = 60)]
fn part2_render(input: &str) {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = [None; 10000];
    values[0] = Some(0);

    let mut button_colors = vec![(255, 255, 255)];
    for i in 0..buttons.len() {
        let hue = (360 * i / buttons.len()) as f64;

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

        button_colors.push((r.round() as u8, g.round() as u8, b.round() as u8))
    }

    let render = |values: [Option<usize>; 10000]| {
        aoc::render_frame!(100, 100, |x, y| {
            let index = (x as usize) * 100 + (y as usize);
            if let Some(b) = values[index] {
                button_colors[b]
            } else {
                (0, 0, 0)
            }
        });
    };
    render(values);

    loop {
        let mut changed = false;

        for (bi, b) in buttons.iter().enumerate() {
            for i in 0..10000 {
                if values[i].is_some() {
                    let r = b.apply(i);
                    if r < 10000 && values[r].is_none() {
                        values[r] = Some(bi + 1);
                        changed = true;
                        render(values);
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    render(values);

    aoc::render_image!(final_state, 400, 400, |x, y| {
        let index = ((x / 4) as usize) * 100 + ((y / 4) as usize);
        if let Some(b) = values[index] {
            button_colors[b]
        } else {
            (0, 0, 0)
        }
    });
}

#[aoc::register_render(scale = 4, sample = 2, speed_up = true, speed_up_delay = 60)]
fn part2_render_gen(input: &str) {
    let buttons: Vec<Button> = input
        .split_ascii_whitespace()
        .map(|b| {
            b.strip_prefix('[')
                .unwrap()
                .strip_suffix(']')
                .unwrap()
                .into()
        })
        .collect();

    let mut values = [None; 10000];
    values[0] = Some(0);

    let mut gen_colors = vec![(255, 255, 255)];
    let gen_count = 6;
    for i in 0..gen_count {
        let hue = (360 * i / gen_count) as f64;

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

        gen_colors.push((r.round() as u8, g.round() as u8, b.round() as u8))
    }

    let render = |values: [Option<usize>; 10000]| {
        aoc::render_frame!(100, 100, |x, y| {
            let index = (x as usize) * 100 + (y as usize);
            if let Some(b) = values[index] {
                gen_colors[b]
            } else {
                (0, 0, 0)
            }
        });
    };
    render(values);

    for generation in 0.. {
        let mut changed = false;

        for b in buttons.iter() {
            for i in 0..10000 {
                if values[i].is_some() {
                    let r = b.apply(i);
                    if r < 10000 && values[r].is_none() {
                        values[r] = Some(generation + 1);
                        changed = true;
                        render(values);
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    render(values);
}

aoc::test!(
    text = "[9] [*9] [/2] [1->9] [oct] [bksp]",
    [part1, part1_expand] => "4268",
    [part2] => "35332647"
);

aoc::test!(
    file = "input/2026/day5.txt",
    [part1, part1_expand] => "26902",
    [part2] => "42615836"
);
