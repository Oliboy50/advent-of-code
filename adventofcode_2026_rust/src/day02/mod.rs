pub fn exec(lines: Vec<String>) {
    println!("[day02][part1] = {}", part1(lines.clone()));
    println!("[day02][part2] = {}", part2(lines));
}

pub fn part1(lines: Vec<String>) -> String {
    let mut distance: usize = 0;
    lines[0].chars().fold(START_CHARACTER, |acc, x| {
        distance += move_to_next_position(acc, x);
        x
    });

    distance.to_string()
}

pub fn part2(_lines: Vec<String>) -> String {
    todo!()
}

const RED: char = 'r';
const ORANGE: char = 'o';
const YELLOW: char = 'y';
const GREEN: char = 'g';
const BLUE: char = 'b';
const VIOLET: char = 'v';
const START_CHARACTER: char = RED;
const DISTANCE_FROM_RED_TO_RED: usize = 6;
const DISTANCE_FROM_RED_TO_ORANGE: usize = 1;
const DISTANCE_FROM_RED_TO_YELLOW: usize = 2;
const DISTANCE_FROM_RED_TO_GREEN: usize = 3;
const DISTANCE_FROM_RED_TO_BLUE: usize = 4;
const DISTANCE_FROM_RED_TO_VIOLET: usize = 5;
const DISTANCE_FROM_ORANGE_TO_RED: usize = 5;
const DISTANCE_FROM_ORANGE_TO_ORANGE: usize = 6;
const DISTANCE_FROM_ORANGE_TO_YELLOW: usize = 1;
const DISTANCE_FROM_ORANGE_TO_GREEN: usize = 2;
const DISTANCE_FROM_ORANGE_TO_BLUE: usize = 3;
const DISTANCE_FROM_ORANGE_TO_VIOLET: usize = 4;
const DISTANCE_FROM_YELLOW_TO_RED: usize = 4;
const DISTANCE_FROM_YELLOW_TO_ORANGE: usize = 5;
const DISTANCE_FROM_YELLOW_TO_YELLOW: usize = 6;
const DISTANCE_FROM_YELLOW_TO_GREEN: usize = 1;
const DISTANCE_FROM_YELLOW_TO_BLUE: usize = 2;
const DISTANCE_FROM_YELLOW_TO_VIOLET: usize = 3;
const DISTANCE_FROM_GREEN_TO_RED: usize = 3;
const DISTANCE_FROM_GREEN_TO_ORANGE: usize = 4;
const DISTANCE_FROM_GREEN_TO_YELLOW: usize = 5;
const DISTANCE_FROM_GREEN_TO_GREEN: usize = 6;
const DISTANCE_FROM_GREEN_TO_BLUE: usize = 1;
const DISTANCE_FROM_GREEN_TO_VIOLET: usize = 2;
const DISTANCE_FROM_BLUE_TO_RED: usize = 2;
const DISTANCE_FROM_BLUE_TO_ORANGE: usize = 3;
const DISTANCE_FROM_BLUE_TO_YELLOW: usize = 4;
const DISTANCE_FROM_BLUE_TO_GREEN: usize = 5;
const DISTANCE_FROM_BLUE_TO_BLUE: usize = 6;
const DISTANCE_FROM_BLUE_TO_VIOLET: usize = 1;
const DISTANCE_FROM_VIOLET_TO_RED: usize = 1;
const DISTANCE_FROM_VIOLET_TO_ORANGE: usize = 2;
const DISTANCE_FROM_VIOLET_TO_YELLOW: usize = 3;
const DISTANCE_FROM_VIOLET_TO_GREEN: usize = 4;
const DISTANCE_FROM_VIOLET_TO_BLUE: usize = 5;
const DISTANCE_FROM_VIOLET_TO_VIOLET: usize = 6;

fn move_to_next_position(current: char, next: char) -> usize {
    match (current, next) {
        (RED, RED) => DISTANCE_FROM_RED_TO_RED,
        (RED, ORANGE) => DISTANCE_FROM_RED_TO_ORANGE,
        (RED, YELLOW) => DISTANCE_FROM_RED_TO_YELLOW,
        (RED, GREEN) => DISTANCE_FROM_RED_TO_GREEN,
        (RED, BLUE) => DISTANCE_FROM_RED_TO_BLUE,
        (RED, VIOLET) => DISTANCE_FROM_RED_TO_VIOLET,
        (ORANGE, RED) => DISTANCE_FROM_ORANGE_TO_RED,
        (ORANGE, ORANGE) => DISTANCE_FROM_ORANGE_TO_ORANGE,
        (ORANGE, YELLOW) => DISTANCE_FROM_ORANGE_TO_YELLOW,
        (ORANGE, GREEN) => DISTANCE_FROM_ORANGE_TO_GREEN,
        (ORANGE, BLUE) => DISTANCE_FROM_ORANGE_TO_BLUE,
        (ORANGE, VIOLET) => DISTANCE_FROM_ORANGE_TO_VIOLET,
        (YELLOW, RED) => DISTANCE_FROM_YELLOW_TO_RED,
        (YELLOW, ORANGE) => DISTANCE_FROM_YELLOW_TO_ORANGE,
        (YELLOW, YELLOW) => DISTANCE_FROM_YELLOW_TO_YELLOW,
        (YELLOW, GREEN) => DISTANCE_FROM_YELLOW_TO_GREEN,
        (YELLOW, BLUE) => DISTANCE_FROM_YELLOW_TO_BLUE,
        (YELLOW, VIOLET) => DISTANCE_FROM_YELLOW_TO_VIOLET,
        (GREEN, RED) => DISTANCE_FROM_GREEN_TO_RED,
        (GREEN, ORANGE) => DISTANCE_FROM_GREEN_TO_ORANGE,
        (GREEN, YELLOW) => DISTANCE_FROM_GREEN_TO_YELLOW,
        (GREEN, GREEN) => DISTANCE_FROM_GREEN_TO_GREEN,
        (GREEN, BLUE) => DISTANCE_FROM_GREEN_TO_BLUE,
        (GREEN, VIOLET) => DISTANCE_FROM_GREEN_TO_VIOLET,
        (BLUE, RED) => DISTANCE_FROM_BLUE_TO_RED,
        (BLUE, ORANGE) => DISTANCE_FROM_BLUE_TO_ORANGE,
        (BLUE, YELLOW) => DISTANCE_FROM_BLUE_TO_YELLOW,
        (BLUE, GREEN) => DISTANCE_FROM_BLUE_TO_GREEN,
        (BLUE, BLUE) => DISTANCE_FROM_BLUE_TO_BLUE,
        (BLUE, VIOLET) => DISTANCE_FROM_BLUE_TO_VIOLET,
        (VIOLET, RED) => DISTANCE_FROM_VIOLET_TO_RED,
        (VIOLET, ORANGE) => DISTANCE_FROM_VIOLET_TO_ORANGE,
        (VIOLET, YELLOW) => DISTANCE_FROM_VIOLET_TO_YELLOW,
        (VIOLET, GREEN) => DISTANCE_FROM_VIOLET_TO_GREEN,
        (VIOLET, BLUE) => DISTANCE_FROM_VIOLET_TO_BLUE,
        (VIOLET, VIOLET) => DISTANCE_FROM_VIOLET_TO_VIOLET,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let lines = vec!["obbvb"].iter().map(|s| s.to_string()).collect();
        assert_eq!(part1(lines), "16".to_string());

        let lines = vec!["roygbv"].iter().map(|s| s.to_string()).collect();
        assert_eq!(part1(lines), "11".to_string());

        let lines = vec!["vbgyor"].iter().map(|s| s.to_string()).collect();
        assert_eq!(part1(lines), "30".to_string());

        let lines = vec!["vvvvvv"].iter().map(|s| s.to_string()).collect();
        assert_eq!(part1(lines), "35".to_string());
    }

    #[test]
    fn part2_example() {}
}
