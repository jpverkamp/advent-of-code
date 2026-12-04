aoc::main!(day4);

// Custom equality that basically ignores ? and only matches the prefix on diff lengths
fn eqish(a: &[u8], b: &[u8]) -> bool {
    for (ac, bc) in a.iter().zip(b.iter()) {
        if ac != bc && *ac != b'?' && *bc != b'?' {
            return false;
        }
    }

    true
}

#[aoc::register]
fn part1(input: &str) -> impl Into<String> {
    let mut total_instructions = 0;

    for barcode in input.lines() {
        let barcode = barcode.as_bytes();
        'length_loop: for length in 1.. {
            // Iterate over every pair of 'chunks' of a given length
            // If any pair of chunks doesn't match eqishly, this isn't a valid length
            for chunk1 in barcode.chunks(length) {
                for chunk2 in barcode.chunks(length) {
                    if !eqish(chunk1, chunk2) {
                        continue 'length_loop;
                    }
                }
            }

            log::debug!("{barcode:?} repeats at length {length}");

            total_instructions += length;
            break;
        }
    }

    total_instructions.to_string()
}

#[aoc::register]
fn part2(input: &str) -> impl Into<String> {
    // Drop newlines
    let barcode: Vec<u8> = input
        .as_bytes()
        .iter()
        .filter(|b| **b != b'\n')
        .copied()
        .collect();

    'length_loop: for length in 1.. {
        for chunk1 in barcode.chunks(length) {
            for chunk2 in barcode.chunks(length) {
                if !eqish(chunk1, chunk2) {
                    continue 'length_loop;
                }
            }
        }

        return length.to_string();
    }

    unreachable!("infinite loops!");
}

#[aoc::register]
fn part2_skip(input: &str) -> impl Into<String> {
    let barcode: Vec<u8> = input
        .as_bytes()
        .iter()
        .filter(|b| **b != b'\n')
        .copied()
        .collect();

    // Slight optimization to only compare each pair of chunks once
    // Rather than twice with chunk1 vs chunk2 being the 'first' chunk
    'length_loop: for length in 1.. {
        for (i, chunk1) in barcode.chunks(length).enumerate() {
            for chunk2 in barcode.chunks(length).skip(i) {
                if !eqish(chunk1, chunk2) {
                    continue 'length_loop;
                }
            }
        }

        return length.to_string();
    }

    unreachable!("infinite loops!");
}

aoc::test!(
    text = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
", 
    [part1] => "16"
);

aoc::test!(
    text = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
", 
    [part2, part2_skip] => "16"
);

aoc::test!(
    file = "input/2026/day4.txt",
    [part1] => "8064",
    [part2, part2_skip] => "1640"
);
