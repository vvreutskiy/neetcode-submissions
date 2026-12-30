impl Solution {
    pub fn min_operations(logs: Vec<String>) -> i32 {
        let mut level = 0;
        for log in logs {
            match (level, log.split('/').nth(0).unwrap()) {
                (0, "..") | (_, ".") => {},
                (_, "..") => { level -= 1;},
                (_, _) => { level += 1; }
            }
        }
        level
    }
}
