impl Solution {
    pub fn first_palindrome(words: Vec<String>) -> String {
        for word in words {
            let mut is_palindrome = true;
            let word_bytes = word.as_bytes();
            for i in 0..word_bytes.len() / 2 {
                if word_bytes[i] != word_bytes[word_bytes.len() - i - 1] {
                    is_palindrome = false;
                    break;
                }
            }
            if is_palindrome {
                return word;
            }
        }
        "".into()
    }
}
