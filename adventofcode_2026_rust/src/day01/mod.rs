pub fn exec(lines: Vec<String>) {
    println!("[day01][part1] = {}", part1(lines.clone()));
    println!("[day01][part2] = {}", part2(lines));
}

pub fn part1(lines: Vec<String>) -> String {
    let top_three = find_the_three_most_common_in_list(lines);
    let multiplied = top_three.iter().product::<i32>();
    multiplied.to_string()
}

pub fn part2(_lines: Vec<String>) -> String {
    todo!()
}

fn find_the_three_most_common_in_list(lines: Vec<String>) -> Vec<i32> {
    let mut counts = std::collections::HashMap::new();

    for line in lines {
        let count = counts.entry(line).or_insert(0);
        *count += 1;
    }

    let mut counts_vec: Vec<(String, i32)> = counts.into_iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(&a.1));

    counts_vec
        .into_iter()
        .take(3)
        .map(|(line, _)| line.parse::<i32>().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let lines = vec![
            "57",
            "57",
            "55",
            "57",
            "76",
            "78",
            "57",
            "45",
            "43",
            "78",
            "43",
            "76",
            "43",
            "78",
            "57",
            "45",
            "57",
            "76",
            "43",
            "43",
            "76",
        ]
            .iter()
            .map(|s| s.to_string())
            .collect();

        assert_eq!(part1(lines), "186276".to_string());
    }

    // #[test]
    // fn part2_example() {
    //     let lines = vec![
    //         "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
    //     ]
    //         .iter()
    //         .map(|s| s.to_string())
    //         .collect();
    //
    //     assert_eq!(part2(lines), "6".to_string());
    // }
}
