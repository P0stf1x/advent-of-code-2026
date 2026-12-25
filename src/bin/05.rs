use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Clone, Copy)]
pub enum Action {
    Nothing,
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

pub struct Microwave {
    value: u64
}

impl Microwave {
    pub fn new() -> Self { Microwave { value: 0 } }

    pub fn get(&self) -> u64 { self.value }

    pub fn do_action(&mut self, action: &Action) {
        use Action::*;
        match *action {
            Append(v) => self.append(v),
            Multiply(v) => self.multiply(v),
            Divide(v) => self.divide(v),
            Replace(a, b) => self.replace(a, b),
            Octal => self.octal(),
            Backspace => self.backspace(),
            _ => ()
        };
    }

    pub fn append(&mut self, other: u64) {
        self.value *= 10;
        self.value += other;
    }

    pub fn multiply(&mut self, other: u64) {
        self.value *= other;
    }

    pub fn divide(&mut self, other: u64) {
        self.value /= other;
    }

    pub fn replace(&mut self, a: u64, b: u64) {
        let value_str = self.value.to_string();
        let result = value_str.replace(&a.to_string(), &b.to_string());
        self.value = result.parse::<u64>().unwrap();
    }

    pub fn octal(&mut self) {
        let oct = format!("{:o}", self.value);
        self.value = oct.parse::<u64>().unwrap();
    }

    pub fn backspace(&mut self) {
        self.value /= 10;
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counter = 0;
    let mut found_results: HashSet<u64> = HashSet::new();
    // let mut possible_actions: Vec<Action> = vec![Action::Nothing];

    // Decode input
    let input = input.lines().next().unwrap(); // Only first line with \n stripped
    let buttons = input.split_whitespace(); // Only `[abc]` part in each element
    let buttons = buttons.map(|s| s.strip_prefix("[").unwrap().strip_suffix("]").unwrap() );
    let mut actions: Vec<Action> = buttons.map(|s| match s {
        s if s.contains('*') => { Action::Multiply(s.strip_prefix('*').unwrap().parse::<u64>().unwrap()) },
        s if s.contains('/') => { Action::Divide(s.strip_prefix('/').unwrap().parse::<u64>().unwrap()) },
        "oct" => { Action::Octal },
        "bksp" => { Action::Backspace },
        s if s.contains("->") => {
            let mut vals = s.split("->");
            let a = vals.next().unwrap().parse::<u64>().unwrap();
            let b = vals.next().unwrap().parse::<u64>().unwrap();
            Action::Replace(a, b)
        },
        s => Action::Append(s.parse::<u64>().unwrap()),
    }).collect();
    actions.push(Action::Nothing);

    for first in &actions {
        for second in &actions {
            for third in &actions {
                let mut test = Microwave::new();

                test.do_action(first);
                test.do_action(second);
                test.do_action(third);

                if found_results.insert(test.get()) {
                    counter += test.get();
                }
            }
        }
    }

    return Some(counter);
    // todo!()
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
