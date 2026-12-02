impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        match strs.len() {
            0 => panic!("can't be here"),
            1 => strs[0].clone(),
            _ => {
                let mut longest_prefix = strs[0].clone();
                for str in strs.iter().skip(1) {
                    let current = longest_prefix.chars()
                        .zip(str.chars())
                        .take_while(|(l, r)| l == r)
                        .count();
                    if current == 0 {
                        return String::with_capacity(0);
                    }
                    if current < longest_prefix.len() {
                        longest_prefix.truncate(current);
                    }
                }
                longest_prefix
            }
        }
    }
}
