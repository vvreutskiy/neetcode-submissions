impl Solution {
    pub fn array_strings_are_equal(word1: Vec<String>, word2: Vec<String>) -> bool {
        fn get_chars(v: Vec<String>) -> impl Iterator<Item=u8> {
            v.into_iter().flat_map(|s| s.into_bytes())
        }
        get_chars(word1).eq(get_chars(word2))
    }
}
