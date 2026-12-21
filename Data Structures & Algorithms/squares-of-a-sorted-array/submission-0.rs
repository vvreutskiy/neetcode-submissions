impl Solution {
    pub fn sorted_squares(nums: Vec<i32>) -> Vec<i32> {
        let mut result = vec![0; nums.len()];

        let mut left_idx = 0;
        let mut right_idx = nums.len();
        let mut current_idx = nums.len();
        while left_idx < right_idx {
            current_idx -= 1;
            if nums[left_idx].abs() >= nums[right_idx - 1].abs() {
                result[current_idx] = nums[left_idx] * nums[left_idx];
                left_idx += 1;
            } else {
                right_idx -= 1;
                result[current_idx] = nums[right_idx] * nums[right_idx];
            }
        }
        result
    }
}
