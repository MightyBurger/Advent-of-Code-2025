fn process(input: &str) -> i32 {
    todo!()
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
        assert_eq!(process(check), 11)
    }
}
