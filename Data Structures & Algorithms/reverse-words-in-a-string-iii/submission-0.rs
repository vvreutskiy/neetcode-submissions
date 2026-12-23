impl Solution {
    pub fn reverse_words(s: String) -> String {
        let mut result = String::with_capacity(s.len() + 1);
        for word in s.as_bytes().split(|&c| c == b' ') {
            for &c in word.iter().rev() {
                result.push(c as char);
            }
            result.push(' ');
        }
        result.pop();
        result
    }
}
