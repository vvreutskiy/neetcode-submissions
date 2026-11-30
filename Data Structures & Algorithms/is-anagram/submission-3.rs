impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        let mut letters = HashMap::with_capacity(26);
        for c in s.chars() {
            letters.entry(c).and_modify(|cnt| *cnt += 1).or_insert(1);
        }

        for c in t.chars() {
            letters.entry(c).and_modify(|cnt| *cnt -= 1).or_insert(-1);
        }

        for (_, cnt) in letters {
            if cnt != 0 {
                return false;
            }
        }

        true
    }
}
