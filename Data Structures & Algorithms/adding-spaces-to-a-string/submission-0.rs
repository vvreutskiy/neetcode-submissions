impl Solution {
    pub fn add_spaces(s: String, spaces: Vec<i32>) -> String {
        let mut result = String::with_capacity(s.len() + spaces.len());
        let mut spaces_idx = 0;
        for (idx, c) in s.chars().enumerate() {
            if let Some(space_idx) = spaces.get(spaces_idx) && *space_idx as usize == idx {
                result.push(' ');
                spaces_idx += 1;
            }
            result.push(c);
        }
        result 
    }
}
