impl Solution {
    pub fn valid_word_abbreviation(word: String, abbr: String) -> bool {
        let word = word.as_bytes();
        let abbr = abbr.as_bytes();
        let chunked = abbr.chunk_by(|a, b| a.is_ascii_digit() == b.is_ascii_digit());
        let mut word_idx = 0usize;
        let mut abbr_idx = 0usize;
        for chunk in chunked {
            if chunk[0].is_ascii_digit() {
                if chunk[0] == b'0' {
                    return false;
                }
                let str = str::from_utf8(chunk).unwrap();
                let num = str.parse::<usize>().unwrap();
                word_idx += num;
                abbr_idx += chunk.len();
            } else {
                for i in 0..chunk.len() {
                    if word_idx >= word.len() {
                        return false;
                    }
                    if word[word_idx] != abbr[abbr_idx] {
                        return false;
                    }
                    word_idx += 1;
                    abbr_idx += 1;
                }
            }
        }
        word_idx == word.len()
    }
}
