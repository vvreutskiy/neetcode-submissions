impl Solution {
    pub fn cal_points(operations: Vec<String>) -> i32 {
        let mut score = Vec::<i32>::with_capacity(operations.len());
        for op in operations {
            match (op.as_str(), score.as_slice()) {
                ("C", _) => {
                    score.pop();
                }
                ("D", &[.., last]) => {
                    score.push(last * 2);
                }
                ("+", &[.., pre_last, last]) => {
                    score.push(pre_last + last);
                }
                (x, _) => score.push(x.parse().unwrap())
            }
        }
        score.iter().sum()
    }
}
