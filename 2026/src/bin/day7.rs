use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::Zero;

aoc::main!(day7);

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Rule {
    At {
        target: String,
        x: isize,
        y: isize,
    },
    Between {
        target: String,
        other1: String,
        other2: String,
    },
    From {
        target: String,
        dx: isize,
        dy: isize,
        other: String,
    },
}

impl From<&str> for Rule {
    fn from(value: &str) -> Self {
        let parts: Vec<&str> = value.split_ascii_whitespace().collect();

        if parts[2] == "at" {
            let (x, y) = parts[3].split_once(',').unwrap();
            Rule::At {
                target: parts[0].to_string(),
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            }
        } else if parts[3] == "from" {
            let (x, y) = parts[2].split_once(',').unwrap();
            Rule::From {
                target: parts[0].to_string(),
                dx: x.parse().unwrap(),
                dy: y.parse().unwrap(),
                other: parts[4].to_string(),
            }
        } else if parts[2] == "between" {
            Rule::Between {
                target: parts[0].to_string(),
                other1: parts[3].to_string(),
                other2: parts[5].to_string(),
            }
        } else {
            unreachable!("found a rule {value} that we don't know how to handle");
        }
    }
}

#[aoc::register]
fn part1_direct(input: &str) -> impl Into<String> {
    let rules: Vec<Rule> = input.lines().map(Rule::from).collect();

    let location_count = rules
        .iter()
        .flat_map(|rule| match rule {
            Rule::At { target, .. } => vec![target],
            Rule::Between {
                target,
                other1,
                other2,
            } => vec![target, other1, other2],
            Rule::From { target, other, .. } => vec![target, other],
        })
        .unique()
        .count();

    let mut locations: FxHashMap<String, (isize, isize)> = FxHashMap::default();
    let target = String::from("SHOVEL");

    loop {
        let mut changed = false;
        log::debug!("known location: {} of {}", locations.len(), location_count);

        for rule in rules.iter() {
            match rule {
                Rule::At { target, x, y } => {
                    if !locations.contains_key(target) {
                        log::debug!("- applied {rule:?}");
                        locations.insert(target.clone(), (*x, *y));
                        changed = true;
                    }
                }
                Rule::Between {
                    target,
                    other1,
                    other2,
                } => {
                    if !locations.contains_key(target)
                        && let Some((other1_x, other1_y)) = locations.get(other1)
                        && let Some((other2_x, other2_y)) = locations.get(other2)
                    {
                        log::debug!("- applied {rule:?}");
                        locations.insert(
                            target.clone(),
                            ((*other1_x + *other2_x) / 2, (*other1_y + *other2_y) / 2),
                        );
                        changed = true;
                    }
                }
                Rule::From {
                    target,
                    dx,
                    dy,
                    other,
                } => {
                    if !locations.contains_key(target)
                        && let Some((other_x, other_y)) = locations.get(other)
                    {
                        log::debug!("- applied {rule:?}");
                        locations.insert(target.clone(), (*other_x + *dx, *other_y + *dy));
                        changed = true;
                    }
                }
            }
        }

        if locations.contains_key(&target) || !changed {
            break;
        }
    }

    let (x, y) = locations
        .get(&target)
        .expect("nothing changed, but couldn't find target");
    format!("{x},{y}")
}

// An equation of A = 2B - X form
// In this case, it would be LHS = A, rhs = [(2, B), (-1, X)], and C = (0, 0)
#[derive(Clone, Debug, PartialEq)]
struct Equation {
    coefficients: FxHashMap<String, f32>,
    value: (f32, f32),
}

impl std::fmt::Display for Equation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} = <{},{}>",
            self.coefficients
                .iter()
                .map(|(k, v)| if *v == 1f32 {
                    k.clone()
                } else {
                    format!("{v} {k}")
                })
                .join(" + "),
            self.value.0,
            self.value.1,
        )
    }
}

impl Equation {
    fn get_constant(&self) -> Option<(String, (f32, f32))> {
        if self.coefficients.len() == 1 {
            let key = self.coefficients.keys().collect_vec()[0];
            Some((
                key.clone(),
                (
                    self.value.0 / self.coefficients[key],
                    self.value.1 / self.coefficients[key],
                ),
            ))
        } else {
            None
        }
    }

    fn apply_const(&self, k: &String, v: (f32, f32)) -> Equation {
        let mut coefficients = self.coefficients.clone();
        let mut value = self.value;

        if let Some(coefficient) = coefficients.get(k) {
            value.0 -= coefficient * v.0;
            value.1 -= coefficient * v.1;
            coefficients.remove(k);
        }

        Equation {
            coefficients,
            value,
        }
    }
}

impl From<&Rule> for Equation {
    fn from(value: &Rule) -> Self {
        match value {
            Rule::At { target, x, y } => {
                let mut coefficients = FxHashMap::default();
                coefficients.insert(target.clone(), 1f32);

                Equation {
                    coefficients,
                    value: (*x as f32, *y as f32),
                }
            }
            Rule::Between {
                target,
                other1,
                other2,
            } => {
                let mut coefficients = FxHashMap::default();
                coefficients.insert(target.clone(), -2f32);
                coefficients.insert(other1.clone(), 1f32);
                coefficients.insert(other2.clone(), 1f32);

                Equation {
                    coefficients,
                    value: (0f32, 0f32),
                }
            }
            Rule::From {
                target,
                dx,
                dy,
                other,
            } => {
                let mut coefficients = FxHashMap::default();
                coefficients.insert(target.clone(), 1f32);
                coefficients.insert(other.clone(), -1f32);

                Equation {
                    coefficients,
                    value: (*dx as f32, *dy as f32),
                }
            }
        }
    }
}

#[aoc::register]
fn part2_equation(input: &str) -> impl Into<String> {
    let rules: FxHashSet<Rule> = input.lines().map(Rule::from).collect();
    let target = String::from("X");

    let mut equations: Vec<Equation> = rules.iter().map(Equation::from).collect_vec();
    let mut constants: FxHashMap<String, (f32, f32)> = FxHashMap::default();

    for eqn in equations.iter() {
        log::debug!("{eqn}, {:?}", eqn.get_constant());
    }

    loop {
        let initial_equations = equations.clone();
        let initial_constants = constants.clone();

        log::debug!(
            "iterating! {} equations, {} constants",
            equations.len(),
            constants.len()
        );

        // Calculate any constants
        for eqn in equations.iter() {
            // Apply all known constants to the equation
            let eqn = constants
                .iter()
                .fold(eqn.clone(), |eqn, (key, val)| eqn.apply_const(key, *val));

            // If a constant value is remaining, store it
            if let Some((k, v)) = eqn.get_constant() {
                constants.insert(k.clone(), v);
            }
        }

        // Remove any equations that have only constants remaining
        // (We stored them as constants above)
        equations.retain(|eqn| {
            eqn.coefficients
                .iter()
                .any(|(k, _)| !constants.contains_key(k))
        });

        // Update equations with constants
        // TODO: Should I do this?
        equations = equations
            .into_iter()
            .map(|eqn| {
                constants
                    .iter()
                    .fold(eqn, |eqn, (key, val)| eqn.apply_const(key, *val))
            })
            .collect_vec();

        // Find any sets of 2 equations with 2 unknowns
        for eqn1 in equations.iter() {
            if eqn1.coefficients.len() != 2 {
                continue;
            }
            let keys = eqn1.coefficients.keys().sorted().collect_vec();

            for eqn2 in equations.iter() {
                if eqn1 == eqn2
                    || eqn2.coefficients.len() != 2
                    || !eqn2.coefficients.contains_key(keys[0])
                    || !eqn2.coefficients.contains_key(keys[1])
                {
                    continue;
                }

                log::debug!("- solving 2 equations for: {keys:?}");

                let a1 = eqn1.coefficients[keys[0]];
                let b1 = eqn1.coefficients[keys[1]];
                let v1 = eqn1.value;

                let a2 = eqn2.coefficients[keys[0]];
                let b2 = eqn2.coefficients[keys[1]];
                let v2 = eqn2.value;

                let d = b1 * a2 - a1 * b2;
                if d == 0f32 {
                    log::debug!("determinant is zero:\n{eqn1}\n{eqn2}");
                    panic!();
                }

                let b = (a2 * v1.0 / d - a1 * v2.0 / d, a2 * v1.1 / d - a1 * v2.1 / d);
                constants.insert(keys[1].clone(), b);

                let a = ((v1.0 - b1 * b.0) / a1, (v1.1 - b1 * b.1) / a1);
                constants.insert(keys[0].clone(), a);

                log::debug!("2 equations, 2 unknowns: {eqn1} {eqn2}");
            }
        }

        if constants.contains_key(&target)
            || initial_equations == equations && initial_constants == constants
        {
            break;
        }
    }

    if let Some((x, y)) = constants.get(&target) {
        format!("{x},{y}")
    } else {
        "no solution found".to_string()
    }
}

#[allow(clippy::needless_range_loop)]
#[aoc::register]
fn part2_gaussian(input: &str) -> impl Into<String> {
    #[derive(Clone)]
    struct Row {
        coefficients: FxHashMap<usize, BigRational>,
        rhs: [BigRational; 2],
    }

    fn add_coefficient(
        coefficients: &mut FxHashMap<usize, BigRational>,
        variable: usize,
        value: isize,
    ) {
        let coefficient = coefficients
            .entry(variable)
            .or_insert_with(BigRational::zero);
        *coefficient += BigRational::from_integer(BigInt::from(value));
        if coefficient.is_zero() {
            coefficients.remove(&variable);
        }
    }

    let rules: Vec<_> = input.lines().map(Rule::from).collect();

    let mut names: Vec<String> = rules
        .iter()
        .flat_map(|rule| match rule {
            Rule::At { target, .. } => vec![target],
            Rule::Between {
                target,
                other1,
                other2,
            } => vec![target, other1, other2],
            Rule::From { target, other, .. } => vec![target, other],
        })
        .cloned()
        .collect::<FxHashSet<_>>()
        .into_iter()
        .collect();
    names.sort();

    let indices: FxHashMap<_, _> = names
        .iter()
        .enumerate()
        .map(|(index, name)| (name.clone(), index))
        .collect();

    let target_index = indices[&String::from("X")];

    let mut rows = Vec::new();
    for rule in &rules {
        let mut coefficients = FxHashMap::default();
        let mut rhs = [BigRational::zero(), BigRational::zero()];

        match rule {
            Rule::At { target, x, y } => {
                add_coefficient(&mut coefficients, indices[target], 1);
                rhs = [
                    BigRational::from_integer(BigInt::from(*x)),
                    BigRational::from_integer(BigInt::from(*y)),
                ];
            }
            Rule::From {
                target,
                dx,
                dy,
                other,
            } => {
                add_coefficient(&mut coefficients, indices[target], 1);
                add_coefficient(&mut coefficients, indices[other], -1);
                rhs = [
                    BigRational::from_integer(BigInt::from(*dx)),
                    BigRational::from_integer(BigInt::from(*dy)),
                ];
            }
            Rule::Between {
                target,
                other1,
                other2,
            } => {
                add_coefficient(&mut coefficients, indices[target], 2);
                add_coefficient(&mut coefficients, indices[other1], -1);
                add_coefficient(&mut coefficients, indices[other2], -1);
            }
        }

        rows.push(Row { coefficients, rhs });
    }

    let mut pivot_row = 0;
    for column in 0..names.len() {
        let Some(pivot_index) = (pivot_row..rows.len())
            .filter(|&row| rows[row].coefficients.contains_key(&column))
            .min_by_key(|&row| rows[row].coefficients.len())
        else {
            continue;
        };
        rows.swap(pivot_row, pivot_index);

        let pivot_coefficient = rows[pivot_row].coefficients[&column].clone();
        for coefficient in rows[pivot_row].coefficients.values_mut() {
            *coefficient /= pivot_coefficient.clone();
        }
        for value in &mut rows[pivot_row].rhs {
            *value /= pivot_coefficient.clone();
        }

        let pivot = rows[pivot_row].clone();
        for row_index in 0..rows.len() {
            if row_index == pivot_row {
                continue;
            }
            let Some(factor) = rows[row_index].coefficients.remove(&column) else {
                continue;
            };
            if factor.is_zero() {
                continue;
            }

            for (&other_column, pivot_value) in &pivot.coefficients {
                if other_column == column {
                    continue;
                }
                let entry = rows[row_index]
                    .coefficients
                    .entry(other_column)
                    .or_insert_with(BigRational::zero);

                *entry -= factor.clone() * pivot_value.clone();
            }
            rows[row_index]
                .coefficients
                .retain(|_, value| !value.is_zero());

            for coordinate in 0..2 {
                rows[row_index].rhs[coordinate] -= factor.clone() * pivot.rhs[coordinate].clone();
            }
        }

        pivot_row += 1;
    }

    for row in &rows {
        if row.coefficients.is_empty() {
            assert!(
                row.rhs.iter().all(Zero::is_zero),
                "inconsistent rule system"
            );
        }
    }

    let solution = rows
        .iter()
        .find(|row| row.coefficients.contains_key(&target_index))
        .unwrap();

    format!("{},{}", solution.rhs[0].numer(), solution.rhs[1].numer())
}

#[allow(clippy::needless_range_loop)]
#[aoc::register_render(scale = 2)]
fn part2_gaussian_render(input: &str) {
    #[derive(Clone)]
    struct Row {
        coefficients: FxHashMap<usize, BigRational>,
        rhs: [BigRational; 2],
    }

    fn add_coefficient(
        coefficients: &mut FxHashMap<usize, BigRational>,
        variable: usize,
        value: isize,
    ) {
        let coefficient = coefficients
            .entry(variable)
            .or_insert_with(BigRational::zero);
        *coefficient += BigRational::from_integer(BigInt::from(value));
        if coefficient.is_zero() {
            coefficients.remove(&variable);
        }
    }

    let rules: Vec<_> = input.lines().map(Rule::from).collect();
    let mut names: Vec<String> = rules
        .iter()
        .flat_map(|rule| match rule {
            Rule::At { target, .. } => vec![target],
            Rule::Between {
                target,
                other1,
                other2,
            } => vec![target, other1, other2],
            Rule::From { target, other, .. } => vec![target, other],
        })
        .cloned()
        .collect::<FxHashSet<_>>()
        .into_iter()
        .collect();
    names.sort();

    let indices: FxHashMap<_, _> = names
        .iter()
        .enumerate()
        .map(|(index, name)| (name.clone(), index))
        .collect();

    let mut rows = Vec::with_capacity(rules.len());
    for rule in &rules {
        let mut coefficients = FxHashMap::default();
        let mut rhs = [BigRational::zero(), BigRational::zero()];

        match rule {
            Rule::At { target, x, y } => {
                add_coefficient(&mut coefficients, indices[target], 1);
                rhs = [
                    BigRational::from_integer(BigInt::from(*x)),
                    BigRational::from_integer(BigInt::from(*y)),
                ];
            }
            Rule::From {
                target,
                dx,
                dy,
                other,
            } => {
                add_coefficient(&mut coefficients, indices[target], 1);
                add_coefficient(&mut coefficients, indices[other], -1);
                rhs = [
                    BigRational::from_integer(BigInt::from(*dx)),
                    BigRational::from_integer(BigInt::from(*dy)),
                ];
            }
            Rule::Between {
                target,
                other1,
                other2,
            } => {
                add_coefficient(&mut coefficients, indices[target], 2);
                add_coefficient(&mut coefficients, indices[other1], -1);
                add_coefficient(&mut coefficients, indices[other2], -1);
            }
        }
        rows.push(Row { coefficients, rhs });
    }

    let width = names.len() + 2;
    let height = rows.len();
    let draw = |rows: &[Row], pivot: Option<(usize, usize)>, frame: bool| {
        let pixel = |x: usize, y: usize| {
            if pivot.is_some_and(|(pivot_row, pivot_column)| y == pivot_row || x == pivot_column) {
                return (255, 96, 48);
            }
            let nonzero = if x < names.len() {
                rows[y]
                    .coefficients
                    .get(&x)
                    .is_some_and(|value| !value.is_zero())
            } else if x == names.len() {
                !rows[y].rhs[0].is_zero()
            } else {
                !rows[y].rhs[1].is_zero()
            };
            if nonzero { (255, 255, 255) } else { (0, 0, 0) }
        };

        if frame {
            aoc::render_frame!(width, height, pixel);
        } else {
            aoc::render_image!(matrix, width, height, pixel);
        }
    };

    draw(&rows, None, true);
    let mut pivot_row = 0;
    for column in 0..names.len() {
        let Some(pivot_index) = (pivot_row..rows.len())
            .filter(|&row| rows[row].coefficients.contains_key(&column))
            .min_by_key(|&row| rows[row].coefficients.len())
        else {
            continue;
        };
        rows.swap(pivot_row, pivot_index);

        let pivot_coefficient = rows[pivot_row].coefficients[&column].clone();
        for coefficient in rows[pivot_row].coefficients.values_mut() {
            *coefficient /= pivot_coefficient.clone();
        }
        for value in &mut rows[pivot_row].rhs {
            *value /= pivot_coefficient.clone();
        }

        let pivot = rows[pivot_row].clone();

        #[allow(clippy::needless_range_loop)]
        for row_index in 0..rows.len() {
            if row_index == pivot_row {
                continue;
            }
            let Some(factor) = rows[row_index].coefficients.remove(&column) else {
                continue;
            };
            if factor.is_zero() {
                continue;
            }
            for (&other_column, pivot_value) in &pivot.coefficients {
                if other_column == column {
                    continue;
                }
                let entry = rows[row_index]
                    .coefficients
                    .entry(other_column)
                    .or_insert_with(BigRational::zero);
                *entry -= factor.clone() * pivot_value.clone();
            }
            rows[row_index]
                .coefficients
                .retain(|_, value| !value.is_zero());
            for coordinate in 0..2 {
                rows[row_index].rhs[coordinate] -= factor.clone() * pivot.rhs[coordinate].clone();
            }
        }

        pivot_row += 1;
        if pivot_row == rows.len() / 2 {
            draw(&rows, Some((pivot_row - 1, column)), false);
        }

        draw(&rows, Some((pivot_row - 1, column)), true);
    }
}

aoc::test!(
    text = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
    [part1_direct] => "10185,13797"
);

aoc::test!(
    text = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is +0,-0 from SHOVEL
",
    [part2_equation, part2_gaussian] => "10185,13797"
);

aoc::test!(
    file = "input/2026/day7.txt",
    [part1_direct] => "17845,13930",
    [part2_equation, part2_gaussian] => "11957,19491"
);
