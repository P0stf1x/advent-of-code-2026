use std::collections::HashMap;

use crate::Colour::Red;

advent_of_code::solution!(2);

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Robot {
    position: u64,
}

impl Robot {
    pub fn new() -> Self {
        Self { position: 0 }
    }

    pub fn position(&self) -> u64 {
        self.position
    }

    pub fn colour(&self) -> Colour {
        match self.position.rem_euclid(6) {
            0 => Colour::Red,
            1 => Colour::Orange,
            2 => Colour::Yellow,
            3 => Colour::Green,
            4 => Colour::Blue,
            5 => Colour::Violet,
            _ => panic!("How did we get here?")
        }
    }

    pub fn goto(&mut self, colour: &Colour) {
        loop {
            self.position += 1;
            if &self.colour() == colour {
                break;
            }
        }
    }

    pub fn try_goto(&mut self, colour: &Colour) -> u64 {
        let previous_position = self.position;
        self.goto(colour);
        let new_position = self.position;

        self.position = previous_position;

        return new_position-previous_position;
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut robot = Robot::new();
    for ch in input.chars().filter(|c|c != &'\n') {
                                // Fuck \n all my homies hate \n
        robot.goto(&match ch {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            _ => panic!("That's not a valid character btw!"),
        })
    };
    return Some(robot.position());
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut left_inputs: HashMap<Colour, usize> = HashMap::new();
    let mut robot = Robot::new();
    for ch in input.chars().filter(|c|c != &'\n') {
                                // Fuck \n all my homies hate \n
        match ch {
            'r' => left_inputs.entry(Colour::Red    ).and_modify(|counter| *counter += 1).or_insert(1),
            'o' => left_inputs.entry(Colour::Orange ).and_modify(|counter| *counter += 1).or_insert(1),
            'y' => left_inputs.entry(Colour::Yellow ).and_modify(|counter| *counter += 1).or_insert(1),
            'g' => left_inputs.entry(Colour::Green  ).and_modify(|counter| *counter += 1).or_insert(1),
            'b' => left_inputs.entry(Colour::Blue   ).and_modify(|counter| *counter += 1).or_insert(1),
            'v' => left_inputs.entry(Colour::Violet ).and_modify(|counter| *counter += 1).or_insert(1),
            _ => panic!("That's not a valid character btw!"),
        };
    };

    loop { // Ugly. But beautiful code would be like 10 times longer
        let mut left_colours = left_inputs.keys().collect::<Vec<_>>();
        if left_colours.len() < 1 { break };

        left_colours.sort_by_key(|colour|robot.try_goto(colour)); // Only 1050 inputs, so it's not a big deal to sort at most 6 values a bunch of times
        let best_colour = left_colours[left_colours.len()-1].clone(); // Only 71 µs per run on my M1 Pro. Can literally run thousands of times per second
        robot.goto(&best_colour);
        left_inputs.entry(best_colour).and_modify(|count| *count -= 1);

        let best_colour_left = *left_inputs.get(&best_colour).unwrap();
        if best_colour_left < 1 {
            left_inputs.remove(&best_colour);
        };
    }

    return Some(robot.position());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
