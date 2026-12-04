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
fn part1_skip(input: &str) -> impl Into<String> {
    let mut total_instructions = 0;

    for barcode in input.lines() {
        let barcode = barcode.as_bytes();
        'length_loop: for length in 1.. {
            // Iterate over every pair of 'chunks' of a given length
            // If any pair of chunks doesn't match eqishly, this isn't a valid length
            for (i, chunk1) in barcode.chunks(length).enumerate() {
                for chunk2 in barcode.chunks(length).skip(i + 1) {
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

#[aoc::register_render(sample = 2, speed_up = true, speed_up_delay = 300)]
fn part1_render(input: &str) {
    const WIDTH: usize = 400;
    const HEIGHT: usize = 200;

    fn frame(
        barcodes: &[&str],
        current: usize,
        length: usize,
        comparison: Option<(usize, usize, usize, bool)>,
    ) -> String {
        let max_length = barcodes
            .iter()
            .map(|barcode| barcode.len())
            .max()
            .unwrap_or(1);
        let char_width = (350.0 / max_length.max(1) as f64).min(10.0);
        let font_size = char_width / 0.6;
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}">
            <rect width="100%" height="100%" fill="#172022"/>
            "##
        );

        #[allow(clippy::needless_range_loop)]
        for row in current.saturating_sub(3)..(current + 4).min(barcodes.len()) {
            let y = 100 + (row as isize - current as isize) * 24;
            if row == current
                && let Some((first, second, second_len, matches)) = comparison
            {
                for (start, chunk_len, color) in [
                    (first, length, "#151a1b"),
                    (
                        second,
                        second_len,
                        if matches { "#59cc83" } else { "#f06a66" },
                    ),
                ] {
                    let x = 20.0 + start as f64 * char_width;
                    let box_width = chunk_len as f64 * char_width;
                    if start == first {
                        svg.push_str(&format!(
                            r##"<rect x="{}" y="{}" width="{}" height="22" fill="#d5ded8"/>"##,
                            x - 1.0,
                            y - 11,
                            box_width + 2.0
                        ));
                    }
                    svg.push_str(&format!(
                            r##"<rect x="{x}" y="{}" width="{box_width}" height="20" fill="{color}"/><rect x="{}" y="{}" width="{}" height="16" fill="#172022"/>"##,
                            y - 10, x + 2.0, y - 8, (box_width - 4.0).max(0.0)
                        ));
                }
            }

            for (position, character) in barcodes[row].bytes().enumerate() {
                let character = match character {
                    b'&' => "&amp;".to_string(),
                    b'<' => "&lt;".to_string(),
                    b'>' => "&gt;".to_string(),
                    _ => (character as char).to_string(),
                };
                let x = 20.0 + (position as f64 + 0.5) * char_width;
                let color = if row == current { "#f1f5ee" } else { "#8d9f99" };
                svg.push_str(&format!(
                    r##"<text x="{x}" y="{}" text-anchor="middle" font-family="monospace" font-size="{font_size}" fill="{color}">{character}</text>"##,
                    y + (font_size * 0.35) as isize
                ));
            }
        }

        svg.push_str("</svg>");
        svg
    }

    let barcodes: Vec<&str> = input.lines().collect();
    for (current, barcode_str) in barcodes.iter().enumerate() {
        let barcode = barcode_str.as_bytes();
        'length_loop: for length in 1.. {
            let mut compared = false;
            for (i, chunk1) in barcode.chunks(length).enumerate() {
                for (j, chunk2) in barcode.chunks(length).enumerate().skip(i + 1) {
                    compared = true;
                    let matches = eqish(chunk1, chunk2);
                    aoc::render_svg_frame!(
                        WIDTH,
                        HEIGHT,
                        frame(
                            &barcodes,
                            current,
                            length,
                            Some((i * length, j * length, chunk2.len(), matches))
                        )
                    );

                    // For blog post cover
                    if current == 7 && i == 0 && j == 2 {
                        aoc::render_svg!(
                            sample,
                            frame(
                                &barcodes,
                                current,
                                length,
                                Some((i * length, j * length, chunk2.len(), matches))
                            )
                        );
                    }

                    if !matches {
                        continue 'length_loop;
                    }
                }
            }

            if !compared {
                aoc::render_svg_frame!(WIDTH, HEIGHT, frame(&barcodes, current, length, None));
            }
            log::debug!("{barcode_str:?} repeats at length {length}");

            break;
        }
    }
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
            for chunk2 in barcode.chunks(length).skip(i + 1) {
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
    [part1, part1_skip] => "16"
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
    [part1, part1_skip] => "8064",
    [part2, part2_skip] => "1640"
);
