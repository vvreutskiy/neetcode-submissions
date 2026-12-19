impl Solution {
    pub fn score_of_string(s: String) -> i32 {
        let mut sum = 0i32;
        for (&l, &r) in s.as_bytes().iter().zip(s.as_bytes().iter().skip(1)) {
            sum += l.abs_diff(r) as i32;
        }
        sum
    }
}
