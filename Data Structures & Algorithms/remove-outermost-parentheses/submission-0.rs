impl Solution {
    pub fn remove_outer_parentheses(s: String) -> String {
        let mut result = String::with_capacity(s.len());
        let mut opened = 0;
        for x in s.chars() {
            match (x, opened) {
                ('(', 0) => {
                    opened += 1;
                },
                ('(', _) => {
                    result.push(x);
                    opened += 1;
                },
                (')', 1) => {
                    opened -= 1;
                },
                (')', _) => {
                    result.push(x);
                    opened -= 1;
                },
                _ => panic!("Can't be here")
            }
        }
        result
    }
}
