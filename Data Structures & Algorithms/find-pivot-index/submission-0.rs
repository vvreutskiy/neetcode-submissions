impl Solution {
    pub fn pivot_index(nums: Vec<i32>) -> i32 {
        let total_sum: i32 = nums.iter().sum();
        let mut left_sum = 0;
        for (idx, &val) in nums.iter().enumerate() {
            let right_sum = total_sum - left_sum - val;
            if left_sum == right_sum {
                return idx as i32;
            }
            left_sum += val;
        }
        -1
    }
}
