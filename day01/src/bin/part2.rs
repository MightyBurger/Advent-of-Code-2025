fn process(input: &str) -> i32 {
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    enum Dir {
        Left,
        Right,
    }
    let mut count = 0;
    let mut position = 50;
    for line in input.lines() {
        let mut line_iter = line.chars();
        let this_dir = match line_iter.next().unwrap() {
            'L' => Dir::Left,
            'R' => Dir::Right,
            _ => panic!(),
        };
        let rest = line_iter.as_str();
        let mut move_by = i32::from_str_radix(rest, 10).unwrap();

        while move_by > 0 {
            match this_dir {
                Dir::Left => {
                    position += 1;
                    if position > 99 {
                        position = 0;
                    }
                }
                Dir::Right => {
                    position -= 1;
                    if position < 0 {
                        position = 99;
                    }
                }
            }
            if position == 0 {
                count += 1;
            }
            move_by -= 1;
        }
    }
    count
}

fn main() {
    let input = include_str!("../../../day01/input1.txt");
    let result = process(input);
    println!("The result is {}", result);
}

/* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * *
  *            *    *                   *        *              *       *
        *                  *        *                   *     *
                                Unit Tests                          *
    *       *         *           *        *       *         *
       *           *         *      *             *                    *
* * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * * */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let check = include_str!("../../../day01/check1.txt");
        assert_eq!(process(check), 6)
    }
}
