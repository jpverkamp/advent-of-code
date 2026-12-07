use itertools::Itertools;
use rand::Rng;

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Convert(char, char),
    Octal,
    Backspace,
}

impl Button {
    fn random() -> Button {
        let mut rng = rand::rng();
        match rng.random_range(0..6) {
            0 => Button::Append(rng.random_range(0..=9)),
            1 => Button::Multiply(rng.random_range(0..=9)),
            2 => Button::Divide(rng.random_range(1..=9)),
            3 => Button::Convert(rng.random_range('0'..='9'), rng.random_range('0'..='9')),
            4 => Button::Octal,
            5 => Button::Backspace,
            _ => unreachable!("cannot randomly generate a different value 0..6"),
        }
    }
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(v) => write!(f, "[{v}]"),
            Button::Multiply(v) => write!(f, "[*{v}]"),
            Button::Divide(v) => write!(f, "[/{v}]"),
            Button::Convert(a, b) => write!(f, "[{a}->{b}]"),
            Button::Octal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn main() {
    let mut count = 9;

    let mut args = std::env::args();
    if args.len() == 2 {
        count = args
            .next_back()
            .unwrap()
            .parse()
            .expect("arg should be a number");
    }

    println!("{}", (0..count).map(|_| Button::random()).join(" "));
}
