impl Solution {
    pub fn append_characters(s: String, t: String) -> i32 {
        let t = t.as_bytes();
        let mut t_idx = 0usize;
        for &i in s.as_bytes() {
            if i == t[t_idx] {
                t_idx += 1;
            }
            if t_idx == t.len() {
                break;
            }
        }
        (t.len() - t_idx) as i32
    }
}
