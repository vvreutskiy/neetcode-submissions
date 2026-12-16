impl Solution {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut max = 0;
        let mut current = 0;
        for &i in &nums {
            if i == 1 {
                current += 1;
            } else {
                current = 0;
            }

            if current > max {
                max = current;
            }
        }
        max
    }
}
