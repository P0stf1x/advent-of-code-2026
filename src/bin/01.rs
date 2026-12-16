use std::collections::HashMap;

advent_of_code::solution!(1);

fn find_containers(input: &str, ascending: bool) -> Vec<(&str, u64)> {
    let mut ids: HashMap<&str, u64> = HashMap::new();

    for id in input.lines() {
        ids.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    };

    let mut sorted_ids = ids.into_iter()
        .collect::<Vec<_>>();
    if ascending {
        sorted_ids
            .sort_by(|a, b| a.1.cmp(&b.1));
    } else {
        sorted_ids
            .sort_by(|a, b| b.1.cmp(&a.1));
    }

    return sorted_ids;
}

pub fn part_one(input: &str) -> Option<u64> {
    let sorted_ids = find_containers(input, false);
    let result =
        sorted_ids[0].0.parse::<u64>().unwrap() *
        sorted_ids[1].0.parse::<u64>().unwrap() *
        sorted_ids[2].0.parse::<u64>().unwrap();
    return Some(result);
}

pub fn part_two(input: &str) -> Option<u64> {
    let sorted_ids = find_containers(input, true);
    let result =
        sorted_ids[0].0.parse::<u64>().unwrap() *
        sorted_ids[1].0.parse::<u64>().unwrap() *
        sorted_ids[2].0.parse::<u64>().unwrap();
    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
