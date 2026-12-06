impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let strings_len: usize = strs.iter().map(|s| s.len()).sum();
        let result_len = strings_len + strs.len() * 3;
        let mut result = String::with_capacity(result_len);
        for s in &strs {
            let num = format!("{:03}", s.len());
            result.push_str(&num);
            result.push_str(s);
        }
        result
    }

    pub fn decode(s: String) -> Vec<String> {
        let mut result: Vec<String> = Vec::new();
        let mut current_idx = 0;
        while current_idx < s.len() {
            let str_len: usize = s[current_idx..(current_idx + 3)].parse().unwrap();
            current_idx += 3;
            result.push(s[current_idx..(current_idx + str_len)].to_string());
            current_idx += str_len;
        }
        result
    }
}
