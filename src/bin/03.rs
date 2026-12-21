advent_of_code::solution!(3);

pub fn get_size(input: &str) -> usize {
    input.lines().next().unwrap().len()
}

pub struct Tree {
    pub x: usize,
    pub y: usize,
}

pub fn is_tree(input: &str, x: usize, y: usize) -> bool {
    let size = get_size(input);
    if x >= size || y >= size { return false };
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
    let mut trees: Vec<Tree> = Vec::new();
    for y in 0..get_size(input) {
        for x in 0..get_size(input) {
            if is_tree(input, x, y) {
                trees.push(Tree { x, y }); // Naturally in increasing y order
            }
        }
    }

    let mut counter = 0;
    for tree_id in 0..trees.len() {
        let x0 = trees[tree_id].x;
        let y0 = trees[tree_id].y;
        for corner_id in tree_id+1..trees.len() {
            if trees[corner_id].x > trees[tree_id].x {
                let x1 = trees[corner_id].x;
                let y1 = trees[corner_id].y;

                let dx = x1.wrapping_sub(x0);
                let dy = y1.wrapping_sub(y0);

                let x2 = x1.wrapping_add(dy);
                let y2 = y1.wrapping_sub(dx);
                if !is_tree(input, x2, y2) { continue }

                let x3 = x0.wrapping_add(dy);
                let y3 = y0.wrapping_sub(dx);
                if !is_tree(input, x3, y3) { continue }

                counter += 1;
            }
        }
    }
    return Some(counter);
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
        assert_eq!(result, Some(50));
    }
}
