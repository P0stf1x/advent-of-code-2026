advent_of_code::solution!(3);

pub fn get_size(input: &str) -> usize {
    input.lines().next().unwrap().len()
}

pub fn is_tree(input: &str, x: usize, y: usize) -> bool {
    let size = get_size(input);
    if x >= size || y >= size { panic!("Invalid size") };
                        // fuck \n all my homies hate \n
    match input.chars().filter(|c|*c!='\n').nth(x + y*size).unwrap() {
        '#' => true,
         _  => false,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut trees = 0;
    let size = get_size(input);

    for y in 0..size-1 {
        for x in 0..size-1 {
            if !is_tree(input, x, y) { continue; }
            let distance_to_corner = (size-x).min(size-y);
            for i in 1..distance_to_corner {
                if is_tree(input, x+i, y) &&
                   is_tree(input, x, y+i) &&
                   is_tree(input, x+i, y+i) {
                    trees += 1;
                }
            }
        }
    };
    return Some(trees);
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
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
