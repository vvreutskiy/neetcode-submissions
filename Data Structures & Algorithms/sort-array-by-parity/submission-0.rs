impl Solution {
    pub fn sort_array_by_parity(nums: Vec<i32>) -> Vec<i32> {
        let mut result = vec![0; nums.len()];
        let (mut left, mut right) = (0, nums.len());
        for i in nums {
            if i % 2 == 0 {
                result[left] = i;
                left += 1;
            } else {
                result[right - 1] = i;
                right -= 1;
            }
        }
        result
    }
}
