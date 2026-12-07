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

#[allow(unused)]
// #[aoc::register]
fn part2_direct(input: &str) -> impl Into<String> {
    let mut rules: FxHashSet<Rule> = input.lines().map(Rule::from).collect();

    // Add inverse From rules
    let mut new_rules = vec![];
    for rule in rules.iter() {
        if let Rule::From {
            target,
            dx,
            dy,
            other,
        } = rule
        {
            new_rules.push(Rule::From {
                target: other.clone(),
                dx: -dx,
                dy: -dy,
                other: target.clone(),
            });
        }
    }
    rules.extend(new_rules);

    // Add reversed Between rules
    // Helps generate the next set
    let mut new_rules = vec![];
    for rule in rules.iter() {
        if let Rule::Between {
            target,
            other1,
            other2,
        } = rule
        {
            new_rules.push(Rule::Between {
                target: target.clone(),
                other1: other2.clone(),
                other2: other1.clone(),
            });
        }
    }
    rules.extend(new_rules);

    // If we have B A C D E with B A C between and C D E between
    // Then we can add A C D and B C E between
    // TODO: This is not correct because it's not guaranteeing that they are both linear with only 1 point overlapping
    for _ in 0..4 {
        let mut new_rules = vec![];
        for rule1 in rules.iter() {
            for rule2 in rules.iter() {
                if let Rule::Between {
                    target: a,
                    other1: b,
                    other2: c1,
                } = rule1
                    && let Rule::Between {
                        target: d,
                        other1: c2,
                        other2: e,
                    } = rule2
                    && c1 == c2
                {
                    // Inner (A C D)
                    new_rules.push(Rule::Between {
                        target: c1.clone(),
                        other1: a.clone(),
                        other2: d.clone(),
                    });

                    new_rules.push(Rule::Between {
                        target: c1.clone(),
                        other1: d.clone(),
                        other2: a.clone(),
                    });

                    // Outer (B C E)
                    new_rules.push(Rule::Between {
                        target: c1.clone(),
                        other1: b.clone(),
                        other2: e.clone(),
                    });

                    new_rules.push(Rule::Between {
                        target: c1.clone(),
                        other1: e.clone(),
                        other2: b.clone(),
                    });
                }
            }
        }
        rules.extend(new_rules);
        println!("{}", rules.len());
    }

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
    let target = String::from("X");

    loop {
        let mut changed = false;
        log::debug!("known location: {} of {}", locations.len(), location_count);

        let mut new_rules = vec![];
        for rule in rules.iter() {
            // Apply all currently known rules
            match rule {
                Rule::At { target, x, y } => {
                    if !locations.contains_key(target) {
                        locations.insert(target.clone(), (*x, *y));
                        log::debug!(
                            "- [{}/{}] applied {rule:?}",
                            locations.len(),
                            location_count
                        );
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
                        locations.insert(
                            target.clone(),
                            ((*other1_x + *other2_x) / 2, (*other1_y + *other2_y) / 2),
                        );
                        log::debug!(
                            "- [{}/{}] applied {rule:?}",
                            locations.len(),
                            location_count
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
                        locations.insert(target.clone(), (*other_x + *dx, *other_y + *dy));
                        log::debug!(
                            "- [{}/{}] applied {rule:?}",
                            locations.len(),
                            location_count
                        );
                        changed = true;
                    }
                }
            }

            // Add From rules based on Between rules
            for rule in rules.iter() {
                if let Rule::Between {
                    target,
                    other1,
                    other2,
                } = rule
                {
                    if let Some((tx, ty)) = locations.get(target)
                        && let Some((ox, oy)) = locations.get(other1)
                    {
                        new_rules.push(Rule::From {
                            target: other2.clone(),
                            dx: tx - ox,
                            dy: ty - oy,
                            other: target.clone(),
                        })
                    }

                    if let Some((tx, ty)) = locations.get(target)
                        && let Some((ox, oy)) = locations.get(other2)
                    {
                        new_rules.push(Rule::From {
                            target: other1.clone(),
                            dx: tx - ox,
                            dy: ty - oy,
                            other: target.clone(),
                        })
                    }
                }
            }
        }

        let old_len = rules.len();
        rules.extend(new_rules);
        if rules.len() != old_len {
            changed = true;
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

#[allow(unused)]
// #[aoc::register]
fn part2_direct_ids(input: &str) -> impl Into<String> {
    let rules: FxHashSet<Rule> = input.lines().map(Rule::from).collect();

    // Generate a map of String -> id
    let ids: FxHashMap<&String, usize> = rules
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
        .sorted()
        .enumerate()
        .map(|(k, v)| (v, k))
        .collect();

    let target_id = ids[&String::from("X")];

    // Apply all At rules once starting our location map of id -> location
    let mut locations: FxHashMap<usize, (isize, isize)> = FxHashMap::default();
    for rule in rules.iter() {
        if let Rule::At { target, x, y } = rule {
            locations.insert(ids[&target], (*x, *y));
        }
    }
    log::debug!("{} locations known after At rules", locations.len());

    // Generate a map of From rules of id -> id, delta
    let mut from_rules: FxHashMap<(usize, usize), (isize, isize)> = FxHashMap::default();
    for rule in rules.iter() {
        if let Rule::From {
            target,
            dx,
            dy,
            other,
        } = rule
        {
            let target_id = ids[&target];
            let other_id = ids[&other];

            from_rules.insert((other_id, target_id), (*dx, *dy));
            from_rules.insert((target_id, other_id), (-*dx, -*dy));
        }
    }
    log::debug!("stored {} from rules", from_rules.len());

    // Generate a map of Between rules of (id, id) -> id
    // The key should always have the lower id first
    let mut between_rules: FxHashSet<(usize, usize, usize)> = FxHashSet::default();
    for rule in rules.iter() {
        if let Rule::Between {
            target,
            other1,
            other2,
        } = rule
        {
            let target_id = ids[&target];
            let other_id1 = ids[&other1];
            let other_id2 = ids[&other2];

            between_rules.insert((other_id1, target_id, other_id2));
            between_rules.insert((other_id2, target_id, other_id1));
        }
    }
    log::debug!("stored {} between rules", between_rules.len());

    // // Expand the between rules
    // loop {
    //     let previous_length = between_rules.len();

    //     let mut new_rules = FxHashSet::default();

    //     // For a sequence of A B C D E
    //     // If we know A B C, B C D, and C D E we can imply A C E
    //     for (a1, b1, c1) in between_rules.iter() {
    //         for (b2, c2, d2) in between_rules.iter() {
    //             for (c3, d3, e3) in between_rules.iter() {
    //                 if c1 == c2 && c2 == c3 && b1 == b2 && d2 == d3 {
    //                     new_rules.insert((*a1, *c1, *e3));
    //                     new_rules.insert((*e3, *c1, *a1));
    //                 }
    //             }
    //         }
    //     }

    //     // If we know A B C, B C D, and A C E we can imply C D E
    //     for (a1, b1, c1) in between_rules.iter() {
    //         for (b2, c2, d2) in between_rules.iter() {
    //             for (a3, c3, e3) in between_rules.iter() {
    //                 if c1 == c2 && c2 == c3 && b1 == b2 && a1 == a3 {
    //                     new_rules.insert((*c1, *d2, *e3));
    //                     new_rules.insert((*e3, *d2, *c1));
    //                 }
    //             }
    //         }
    //     }

    //     between_rules.extend(new_rules);

    //     if previous_length == between_rules.len() {
    //         break;
    //     } else {
    //         log::debug!("extended between rules to {} rules", between_rules.len());
    //     }
    // }

    // Apply rules until we settle or find the target
    loop {
        let starting_location_count = locations.len();
        let starting_from_rules_count = from_rules.len();

        log::debug!(
            "iterating; {} of {} locations known; {} from_rules",
            starting_location_count,
            ids.len(),
            starting_from_rules_count,
        );

        // Apply any between rules where we know 2 of 3
        for (a, c, b) in between_rules.iter() {
            if locations.contains_key(a) && locations.contains_key(b) {
                let (ax, ay) = locations[a];
                let (bx, by) = locations[b];

                locations.insert(*c, ((ax + bx) / 2, (ay + by) / 2));
            }

            if locations.contains_key(a) && locations.contains_key(c) {
                let (ax, ay) = locations[a];
                let (cx, cy) = locations[c];

                locations.insert(*b, (cx + cx - ax, cy + cy - ay));
            }

            if locations.contains_key(b) && locations.contains_key(c) {
                let (bx, by) = locations[b];
                let (cx, cy) = locations[c];

                locations.insert(*a, (cx + cx - bx, cy + cy - by));
            }
        }

        // Apply any from rules where we know either one
        for ((a, b), (dx, dy)) in from_rules.iter() {
            if locations.contains_key(a) {
                let (ax, ay) = locations[a];
                locations.insert(*b, (ax + dx, ay + dy));
            }

            if locations.contains_key(b) {
                let (bx, by) = locations[b];
                locations.insert(*a, (bx - dx, by - dy));
            }
        }

        // Generate an offset from any two known points in a between rule.
        for (ba, bb, bc) in between_rules.iter() {
            if let Some((bax, bay)) = locations.get(ba)
                && let Some((bbx, bby)) = locations.get(bb)
            {
                let dx = bbx - bax;
                let dy = bby - bay;

                from_rules.insert((*bb, *bc), (dx, dy));
                from_rules.insert((*bc, *bb), (-dx, -dy));
            }

            if let Some((bbx, bby)) = locations.get(bb)
                && let Some((bcx, bcy)) = locations.get(bc)
            {
                let dx = bbx - bcx;
                let dy = bby - bcy;

                from_rules.insert((*bb, *ba), (dx, dy));
                from_rules.insert((*ba, *bb), (-dx, -dy));
            }

            if let Some((bax, bay)) = locations.get(ba)
                && let Some((bcx, bcy)) = locations.get(bc)
            {
                let dx = bcx - bax;
                let dy = bcy - bay;
                if dx % 2 == 0 && dy % 2 == 0 {
                    from_rules.insert((*ba, *bb), (dx / 2, dy / 2));
                }
            }
        }

        // If we have A B C D with between rules A B C and B C D
        for (_b1a, b1b, b1c) in between_rules.iter() {
            for (b2b, b2c, _b2d) in between_rules.iter() {
                if b1b != b2b || b1c != b2c {
                    continue;
                }

                panic!();
            }
        }

        // We found our target!
        if locations.contains_key(&target_id) {
            break;
        }

        // If we didn't change anything, the simulation is stable (and we didn't solve it)
        if locations.len() == starting_location_count
            && from_rules.len() == starting_from_rules_count
        {
            break;
        }
    }

    let (x, y) = locations.get(&target_id).expect("couldn't find target");
    format!("{x},{y}")
}

// An equation of A = 2B - X form
// In this case, it would be LHS = A, rhs = [(2, B), (-1, X)], and C = (0, 0)
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Equation {
    lhs: String,
    rhs: Vec<(String, isize)>,
    c: (isize, isize),
}

impl std::fmt::Display for Equation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_const() {
            write!(f, "{} = <{},{}>", self.lhs, self.c.0, self.c.1)
        } else if self.c.0 == 0 && self.c.1 == 0 {
            write!(
                f,
                "{} = {}",
                self.lhs,
                self.rhs
                    .iter()
                    .map(|(k, v)| if *v == 1 {
                        k.clone()
                    } else {
                        format!("{v} {k}")
                    })
                    .join(" + ")
            )
        } else {
            write!(
                f,
                "{} = {} + <{},{}>",
                self.lhs,
                self.rhs
                    .iter()
                    .map(|(k, v)| if *v == 1 {
                        k.clone()
                    } else {
                        format!("{v} {k}")
                    })
                    .join(" + "),
                self.c.0,
                self.c.1
            )
        }
    }
}

impl Equation {
    fn is_const(&self) -> bool {
        self.rhs.is_empty()
    }

    fn apply_eqn(&self, other: &Equation) -> Equation {
        if !self.rhs.iter().any(|(k, _)| *k == other.lhs) {
            return self.clone();
        }

        let mut coefficients: FxHashMap<String, isize> = FxHashMap::default();
        let mut new_c = self.c;

        for (rhs_k, rhs_v) in self.rhs.iter() {
            if rhs_k == &other.lhs {
                new_c.0 += rhs_v * other.c.0;
                new_c.1 += rhs_v * other.c.1;

                for (other_k, other_v) in other.rhs.iter() {
                    *coefficients.entry(other_k.clone()).or_default() += rhs_v * other_v;
                }
            } else {
                *coefficients.entry(rhs_k.clone()).or_default() += rhs_v;
            }
        }

        let new_rhs = coefficients
            .into_iter()
            .filter(|(_, coefficient)| *coefficient != 0)
            .sorted_by(|(name_a, _), (name_b, _)| name_a.cmp(name_b))
            .collect();

        Equation {
            lhs: self.lhs.clone(),
            rhs: new_rhs,
            c: new_c,
        }
    }

    fn apply_const(&self, k: &String, v: (isize, isize)) -> Equation {
        let mut new_rhs = Vec::new();
        let mut new_c = self.c;

        for (rhs_k, rhs_c) in self.rhs.iter() {
            if rhs_k == k {
                new_c.0 += rhs_c * v.0;
                new_c.1 += rhs_c * v.1;
            } else {
                new_rhs.push((rhs_k.clone(), *rhs_c))
            }
        }

        Equation {
            lhs: self.lhs.clone(),
            rhs: new_rhs,
            c: new_c,
        }
    }
}

#[allow(unused)]
// #[aoc::register]
fn part2_equation(input: &str) -> impl Into<String> {
    let rules: FxHashSet<Rule> = input.lines().map(Rule::from).collect();
    let target = String::from("X");

    let mut equations: FxHashSet<Equation> = FxHashSet::default();
    let mut constants: FxHashMap<String, (isize, isize)> = FxHashMap::default();

    for rule in rules.iter() {
        match rule {
            Rule::At { target, x, y } => {
                constants.insert(target.clone(), (*x, *y));
            }
            Rule::Between {
                target,
                other1,
                other2,
            } => {
                // If we have A--B--C
                // Generate A = 2B - C and C = 2B - A
                equations.insert(Equation {
                    lhs: other1.clone(),
                    rhs: vec![(target.clone(), 2), (other2.clone(), -1)]
                        .into_iter()
                        .sorted()
                        .collect(),
                    c: (0, 0),
                });

                equations.insert(Equation {
                    lhs: other2.clone(),
                    rhs: vec![(target.clone(), 2), (other1.clone(), -1)]
                        .into_iter()
                        .sorted()
                        .collect(),
                    c: (0, 0),
                });
            }
            Rule::From {
                target,
                dx,
                dy,
                other,
            } => {
                equations.insert(Equation {
                    lhs: target.clone(),
                    rhs: vec![(other.clone(), 1)],
                    c: (*dx, *dy),
                });

                equations.insert(Equation {
                    lhs: other.clone(),
                    rhs: vec![(target.clone(), 1)],
                    c: (-*dx, -*dy),
                });
            }
        }
    }

    loop {
        let starting_equations = equations.clone();
        let starting_constants = constants.clone();

        println!(
            "iterating, {} equations, {} constants",
            equations.len(),
            constants.len()
        );

        // Start by collecting all current constants

        // Try applying every equation to every other equation
        // This is *so* inefficient :smile:
        let mut new_equations = equations.clone();
        for eqn1 in equations.iter() {
            for eqn2 in equations.iter() {
                if eqn1.rhs.iter().find(|(k, _)| *k == eqn2.lhs).is_some() {
                    new_equations.insert(eqn1.apply_eqn(eqn2));
                }
            }
        }
        equations.extend(new_equations);

        // Apply all constants to all equations
        equations = equations
            .iter()
            .cloned()
            .map(|eqn| {
                constants
                    .iter()
                    .fold(eqn, |eqn, (ck, cv)| eqn.apply_const(ck, *cv))
            })
            .collect();

        // Update constants (and remove those from equations)
        for eqn in equations.iter() {
            if eqn.is_const() {
                if let Some(&known) = constants.get(&eqn.lhs) {
                    assert_eq!(known, eqn.c, "conflicting constants for {}", eqn.lhs);
                } else {
                    constants.insert(eqn.lhs.clone(), eqn.c);
                }
            }
        }

        // If we ever have an equation where lhs is constant, rhs is only one variable, and c is divisible
        // We can set a new constant
        // l = a R + c
        // a R = c - l
        // R = (c - l) / a
        for eqn in equations.iter() {
            if let Some(l) = constants.get(&eqn.lhs)
                && eqn.rhs.len() == 1
                && (eqn.c.0 - l.0) % eqn.rhs[0].1 == 0
                && (eqn.c.1 - l.1) % eqn.rhs[0].1 == 0
            {
                constants.insert(
                    eqn.rhs[0].0.clone(),
                    (
                        (l.0 - eqn.c.0) / eqn.rhs[0].1,
                        (l.1 - eqn.c.1) / eqn.rhs[0].1,
                    ),
                );
            }
        }

        equations.retain(|eqn| !eqn.is_const());

        // Also remove X = X
        equations.retain(|eqn| {
            !(eqn.c.0 == 0
                && eqn.c.1 == 0
                && eqn.rhs.len() == 1
                && eqn.rhs[0].1 == 1
                && eqn.rhs[0].0 == eqn.lhs)
        });

        // Remove any equation where lhs is constant
        equations.retain(|eqn| !constants.contains_key(&eqn.lhs));

        // DEBUG: remove any 'complicated' rhs?
        equations.retain(|eqn| eqn.rhs.len() < 3);

        // We have a valid solution
        if let Some((x, y)) = constants.get(&target) {
            return format!("{x},{y}");
        }

        // Equations are stable; whether or not we found an answer
        if equations == starting_equations && constants == starting_constants {
            break;
        }
    }

    println!("{}", equations.iter().join("\n"));
    println!();
    for (k, (vx, vy)) in constants {
        println!("{k} = <{vx},{vy}>");
    }

    panic!("no solution found");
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
    [part1] => "10185,13797"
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
    [part2_v4] => "10185,13797"
);

aoc::test!(
    file = "input/2026/day7.txt",
    [part1] => "17845,13930",
    [part2_v2] => "11957,19491"
);
