impl Solution {
    pub fn backspace_compare(s: String, t: String) -> bool {
        fn next_valid_char_and_idx(str: &[u8]) -> (Option<u8>, usize) {
            let mut to_backspace = 0;
            for (idx, &i) in str.iter().enumerate().rev() {
                match (to_backspace == 0, i.is_ascii_alphabetic()) {
                    (true, true) => return (Some(i), idx),
                    (_, false) => to_backspace += 1,
                    (false, true) => to_backspace -= 1,
                }
            }
            (None, 0)
        }

        let mut s = s.as_bytes();
        let mut t = t.as_bytes();
        loop {
            match (next_valid_char_and_idx(s), next_valid_char_and_idx(t)) {
                ((None, _), (None, _)) => return true,
                ((Some(sc), s_idx), (Some(tc), t_idx)) if sc == tc => {
                    s = &s[0..s_idx];
                    t = &t[0..t_idx];
                    continue;
                }
                _ => return false,
            }
        }
    }
}
