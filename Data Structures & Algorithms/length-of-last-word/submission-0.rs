impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        let s = s.as_bytes();
        let mut end = s.len() as i32;
        while end > 0 && s[end as usize - 1] == b' ' {
            end -= 1;
        }
        let mut start: i32 = end - 1;
        while start >= 0 && s[start as usize] != b' ' {
            start -= 1;
        }
        end - start - 1
    }
}
