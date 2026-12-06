use std::collections::HashSet;
use std::time::Instant;

#[derive(Debug)]
struct Button {
    action: char,
    value: u32,
    affecting: u32,
}

impl Button {
    pub fn new(label: &str) -> Self {
        let mut chars = label.trim_matches(|c| c == '[' || c == ']').chars().collect::<Vec<char>>();
        let mut affecting = 0;
        let mut value = 0;
        let action;

        let last_char = chars.pop().unwrap_or(' ');
        if last_char == 't' {
            action = '8';
        } else if last_char == 'p' {
            action = '<'
        } else  {
            value = last_char.to_digit(10).unwrap_or(0);
            if chars.is_empty() {
                action = ' '
            } else {
                let first_char = chars.remove(0);
                if first_char == '*' {
                    action = '*';
                } else if first_char == '/' {
                    action = '/';
                } else {
                    action = '>';
                    affecting = first_char.to_digit(10).unwrap_or(0);
                }
            }
        }
        Self {
            action,
            value,
            affecting,
        }
    }

    pub fn press(&self, input: u32) -> u32 {
        match self.action {
            ' ' => input * 10 + self.value,
            '*' => input * self.value,
            '/' => input / self.value,
            '<' => input / 10,
            '>' => {
                input.to_string()
                    .split(self.affecting.to_string().as_str())
                    .collect::<Vec<&str>>()
                    .join(self.value.to_string().as_str())
                    .parse::<u32>()
                    .unwrap_or(0)
            }
            '8' => {
                let mut current = input;
                let mut stack = Vec::new();
                while current > 0 {
                    stack.push(current % 8);
                    current /= 8;
                }
                let mut result = 0;
                while !stack.is_empty() {
                    result = result * 10 + stack.pop().unwrap();
                }
                result
            }
            _ => panic!("Unknown action: {}", self.action),
        }
    }
}



fn solve_1(input: &str) -> u32 {
    let buttons = input.trim().split(" ")
        .map(|label| Button::new(label))
        .collect::<Vec<Button>>();
    let mut current_values:HashSet<u32> = HashSet::from([0]);
    for _ in 0..3 {
        let mut new_values: HashSet<u32> = HashSet::new();
        for current in current_values {
            new_values.insert(current); // no button pressed

            for button in &buttons {
                let new_value = button.press(current);
                new_values.insert(new_value);
            }
        }
        current_values = new_values;
    }
    current_values.iter().sum()
}


fn solve_2(input: &str) -> u32 {
    let buttons = input.trim().split(" ")
        .map(|label| Button::new(label))
        .collect::<Vec<Button>>();
    let mut visited:HashSet<u32> = HashSet::new();
    let mut current_values:HashSet<u32> = HashSet::from([0]);

    while !current_values.is_empty() {
        let mut new_values: HashSet<u32> = HashSet::new();

        for current in current_values {
            visited.insert(current);

            for button in &buttons {
                let value = button.press(current);
                if value < 10000 && !visited.contains(&value) {
                    new_values.insert(value);
                }
            }
        }

        current_values = new_values;
    }

    visited.iter().sum()
}


fn main() {
    let timer = Instant::now();

    println!("Day 05");

    let file_contents: &str = include_str!("../../input/day_05.txt");

    print!("1: ");
    println!("{}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));

    println!("t = {:?}", timer.elapsed());
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_press() {
        let button = Button::new("[3]");
        assert_eq!(button.press(0), 3);
        assert_eq!(button.press(3), 33);

        let button = Button::new("[*9]");
        assert_eq!(button.press(0), 0);
        assert_eq!(button.press(1), 9);
        assert_eq!(button.press(5), 45);


        let button = Button::new("[/7]");
        assert_eq!(button.press(118), 16);
        assert_eq!(button.press(16), 2);

        let button = Button::new("[1->8]");
        assert_eq!(button.press(101), 808);

        let button = Button::new("[0->8]");
        assert_eq!(button.press(101), 181);

        let button = Button::new("[0->8]");
        assert_eq!(button.press(0), 8);


        let button = Button::new("[oct]");
        assert_eq!(button.press(123), 173);
        assert_eq!(button.press(173), 255);

        let button = Button::new("[bksp]");
        assert_eq!(button.press(1234), 123);
    }

    #[test]
    fn test_solve_1() {
        const FIXTURES: [(&str, u32); 1] = [
            ("[9] [*9] [/2] [1->9] [oct] [bksp]\n", 4268),
        ];

        for (input, expected) in FIXTURES {
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, u32); 1] = [
            ("[9] [*9] [/2] [1->9] [oct] [bksp]\n", 35332647),
        ];

        for (input, expected) in FIXTURES {
            assert_eq!(solve_2(input), expected);
        }
    }
}
