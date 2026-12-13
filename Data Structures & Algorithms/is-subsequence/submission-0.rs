impl Solution {
    pub fn is_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        let mut slow = 0;
        let mut fast = 0;
        while slow < s.len() && fast < t.len() {
            if s[slow] == t[fast] {
                slow += 1;
            }
            fast += 1;
        }
        slow == s.len()
    }
}
