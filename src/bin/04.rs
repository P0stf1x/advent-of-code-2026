use std::{collections::VecDeque, ops::Rem};

advent_of_code::solution!(4);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

pub struct PrinterInstruction {
    colours: Vec<Colour>,
    i: usize,
}

impl Iterator for PrinterInstruction {
    type Item = Colour;

    fn next(&mut self) -> Option<Self::Item> {
        let colour = self.colours[self.i];

        self.i += 1;
        if self.i >= self.colours.len() { self.i = 0 }

        return Some(colour);
    }
}

impl PrinterInstruction {
    pub fn new(colours: Vec<Colour>) -> Self {
        Self {
            colours,
            i: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.colours.len()
    }
}

pub struct Barcode {
    colours: Vec<Option<Colour>>,
    has_r: bool,
    has_o: bool,
    has_y: bool,
    has_g: bool,
    has_b: bool,
    has_v: bool,
}

impl Barcode {
    pub fn new(line: &str) -> Self {
        let mut colours = Vec::new();
        let mut has_r = false;
        let mut has_o = false;
        let mut has_y = false;
        let mut has_g = false;
        let mut has_b = false;
        let mut has_v = false;
        for symbol in line.chars() {
            colours.push(
                match symbol {
                    'r' => { has_r = true; Some(Colour::Red) },
                    'o' => { has_o = true; Some(Colour::Orange) },
                    'y' => { has_y = true; Some(Colour::Yellow) },
                    'g' => { has_g = true; Some(Colour::Green) },
                    'b' => { has_b = true; Some(Colour::Blue) },
                    'v' => { has_v = true; Some(Colour::Violet) },
                    '\n'=> panic!("We have an \\n out here!"),
                     _  => None,
                }
            );
        };
        return Self {
            colours,
            has_r,
            has_o,
            has_y,
            has_g,
            has_b,
            has_v,
        };
    }

    pub fn check(&self, instruction: &mut PrinterInstruction) -> bool {
        for barcode_symbol in &self.colours {
            let instruction_color = instruction.next().unwrap();
            if let Some(actual_colour) = barcode_symbol {
                if actual_colour != &instruction_color {
                    return false;
                }
            }
        };
        return true;
    }

    pub fn get_i(&self, i: usize) -> Option<Colour> {
        self.colours[i]
    }

    pub fn get_colours(&self) -> Vec<Colour> {
        let mut result = Vec::with_capacity(6);
        if self.has_r { result.push(Colour::Red) }
        if self.has_o { result.push(Colour::Orange) }
        if self.has_y { result.push(Colour::Yellow) }
        if self.has_g { result.push(Colour::Green) }
        if self.has_b { result.push(Colour::Blue) }
        if self.has_v { result.push(Colour::Violet) }
        return result;
    }

    pub fn len(&self) -> usize {
        self.colours.len()
    }

    pub fn slice(&self, i: usize) -> Vec<Option<Colour>> {
        self.colours[0..i].to_owned()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counter = 0;
    for line in input.lines() {
        let bc = Barcode::new(line);
        if bc.get_colours().len() == 0 { counter += 1; continue; }

        let mut queue: VecDeque<Vec<Colour>> = bc.get_colours().iter().map(|c|vec![*c]).collect();
        loop {
            let inst_seq = queue.pop_front().unwrap();
            if inst_seq.len() > bc.len() { panic!("oh shit") }
            for next_colour in bc.get_colours() {
                let mut new_seq = inst_seq.clone();
                new_seq.push(next_colour);
                queue.push_back(new_seq);
            }
            let mut inst = PrinterInstruction::new(inst_seq);
            if bc.check(&mut inst) {
                counter += inst.len();
                break;
            }
        }
    }
    return Some(counter as u64);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counter = 1;
    let bc = Barcode::new(input.replace("\n", "").as_str());
    if bc.get_colours().len() == 0 { return Some(1) }

    'daloop: loop {
        let mut inst_seq = bc.slice(counter);
        if inst_seq.len() > bc.len() { panic!("oh shit") }

        for i in 0..bc.len() {
            let inst_i = i.rem(inst_seq.len());
            if let Some(actual_colour) = bc.get_i(i) { // if ? we skip
                if let Some(inst_colour) = inst_seq[inst_i] {
                    if inst_colour != actual_colour {
                        counter += 1;
                        continue 'daloop;
                    }
                } else { // if instruction colour is any - we replace it with the first applicable colour
                    inst_seq[inst_i] = Some(actual_colour);
                }
            }
        }

        return Some(counter as u64);
    }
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
        assert_eq!(result, Some(29));
    }
}
