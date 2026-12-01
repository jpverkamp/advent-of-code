use fxhash::FxHashMap;
use itertools::Itertools;

aoc::main!(day1);

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let mut counts = vec![];
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let index = line.parse::<usize>().unwrap();
        if index >= counts.len() {
            counts.resize(index + 1, 0);
        }
        counts[index] += 1;
    }

    let mut indexed_counts = counts.iter().enumerate().collect::<Vec<_>>();
    indexed_counts.sort_by(|a, b| b.1.cmp(a.1));

    (indexed_counts[0].0 * indexed_counts[1].0 * indexed_counts[2].0).to_string()
}

#[aoc::register]
fn part1_nocopy(input: &str) -> impl Into<String> {
    let mut counts = vec![];
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let index = line.parse::<usize>().unwrap();
        if index >= counts.len() {
            counts.resize(index + 1, 0);
        }
        counts[index] += 1;
    }

    let mut maxkey = [0, 0, 0];
    let mut maxval = [0, 0, 0];

    for (key, &val) in counts.iter().enumerate() {
        for i in 0..3 {
            if val > maxval[i] {
                for j in (i + 1..3).rev() {
                    maxval[j] = maxval[j - 1];
                    maxkey[j] = maxkey[j - 1];
                }
                maxval[i] = val;
                maxkey[i] = key;
                break;
            }
        }
    }

    (maxkey[0] * maxkey[1] * maxkey[2]).to_string()
}

#[aoc::register]
fn part1_hash(input: &str) -> impl Into<String> {
    let mut counts = FxHashMap::default();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let index = line.parse::<usize>().unwrap();
        *counts.entry(index).or_insert(0) += 1;
    }

    let mut indexed_counts = counts.iter().collect::<Vec<_>>();
    indexed_counts.sort_by(|a, b| b.1.cmp(a.1));

    (indexed_counts[0].0 * indexed_counts[1].0 * indexed_counts[2].0).to_string()
}

#[aoc::register]
fn part1_fn(input: &str) -> impl Into<String> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.parse::<usize>().unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|(k, _)| k)
        .product::<usize>()
        .to_string()
}

#[aoc::register_render(sample = 10)]
fn part1_svg(input: &str) {
    const SVG_WIDTH: usize = 500;
    const SVG_HEIGHT: usize = 300;

    fn generate_svg(counts: Vec<(usize, &usize)>) -> String {
        let min_key = counts.iter().map(|&(k, _)| k).min().unwrap_or(0);
        let max_key = counts.iter().map(|&(k, _)| k).max().unwrap_or(0);

        let bar_count = max_key - min_key + 1;
        let bar_width = 0f32.max(SVG_WIDTH as f32 / bar_count as f32);

        let mut svg = format!(
            "<svg width=\"{}\" height=\"{}\" xmlns=\"http://www.w3.org/2000/svg\">",
            SVG_WIDTH, SVG_HEIGHT
        );

        let max_val = counts.iter().map(|&(_, &c)| c).max().unwrap_or(0);

        let sorted_counts = {
            let mut c = counts.clone();
            c.sort_by(|a, b| b.1.cmp(a.1));
            c
        };

        for (key, val) in counts {
            let bar_height = (val * SVG_HEIGHT) / max_val;

            let fill = if sorted_counts.iter().take(3).any(|&(k, _)| k == key) {
                "red"
            } else {
                "blue"
            };

            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" />",
                (key - min_key) as f32 * bar_width,
                SVG_HEIGHT - bar_height,
                bar_width,
                bar_height,
                fill
            ));
        }

        for (i, &(key, val)) in sorted_counts.iter().take(3).enumerate() {
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"12\" text-anchor=\"end\" fill=\"black\">{}: {}</text>",
                SVG_WIDTH - 5,
                15 + i * 15,
                key,
                val
            ));
        }

        svg.push_str("</svg>");
        svg
    }

    let mut counts = vec![];
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let index = line.parse::<usize>().unwrap();
        if index >= counts.len() {
            counts.resize(index + 1, 0);
        }
        counts[index] += 1;

        aoc::render_svg_frame!(
            SVG_WIDTH,
            SVG_HEIGHT,
            generate_svg(counts.iter().enumerate().collect::<Vec<_>>()),
        );
    }

    let mut indexed_counts = counts.iter().enumerate().collect::<Vec<_>>();
    indexed_counts.sort_by(|a, b| b.1.cmp(a.1));

    aoc::render_svg_frame!(SVG_WIDTH, SVG_HEIGHT, generate_svg(indexed_counts),);
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    let mut counts = vec![];
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let index = line.parse::<usize>().unwrap();
        if index >= counts.len() {
            counts.resize(index + 1, 0);
        }
        counts[index] += 1;
    }

    let mut indexed_counts = counts.iter().enumerate().collect::<Vec<_>>();
    indexed_counts.sort_by(|a, b| a.1.cmp(b.1));
    indexed_counts.retain(|&(_, &count)| count != 0);

    (indexed_counts[0].0 * indexed_counts[1].0 * indexed_counts[2].0).to_string()
}

#[aoc::register]
fn part2_hash(input: &str) -> impl Into<String> {
    let mut counts = FxHashMap::default();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let index = line.parse::<usize>().unwrap();
        *counts.entry(index).or_insert(0) += 1;
    }

    let mut indexed_counts = counts.iter().collect::<Vec<_>>();
    indexed_counts.sort_by(|a, b| a.1.cmp(b.1));

    (indexed_counts[0].0 * indexed_counts[1].0 * indexed_counts[2].0).to_string()
}

aoc::test!(
    text = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
", 
    [part1, part1_hash, part1_nocopy, part1_fn] => "186276",
    [part2, part2_hash] => "193050"
);

aoc::test!(
    file = "input/2026/day1.txt",
    [part1, part1_hash, part1_nocopy, part1_fn] => "76923790",
    [part2, part2_hash] => "117046800"
);
