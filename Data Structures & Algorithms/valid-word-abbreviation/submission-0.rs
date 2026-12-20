impl Solution {
    pub fn valid_word_abbreviation(word: String, abbr: String) -> bool {
        // CHEAT
        let (word, abbr) = (word.as_bytes(), abbr.as_bytes());
        let (mut i, mut j) = (0, 0);
        while j < abbr.len() {
            if abbr[j].is_ascii_digit() {
                if abbr[j] == b'0' {
                    return false; // leading zero, or the number 0
                }
                let mut skip = 0;
                while j < abbr.len() && abbr[j].is_ascii_digit() {
                    skip = skip * 10 + (abbr[j] - b'0') as usize;
                    j += 1;
                }
                i += skip;
            } else {
                if i >= word.len() || word[i] != abbr[j] {
                    return false;
                }
                i += 1;
                j += 1;
            }
        }
        i == word.len()
    }
}
