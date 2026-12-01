use fxhash::FxHashMap;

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
    [part1, part1_hash, part1_nocopy] => "186276",
    [part2, part2_hash] => "193050"
);

aoc::test!(
    file = "input/2026/day1.txt",
    [part1, part1_hash, part1_nocopy] => "76923790",
    [part2, part2_hash] => "117046800"
);
