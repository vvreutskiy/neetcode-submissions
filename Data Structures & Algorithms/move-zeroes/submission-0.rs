impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut slow = 0usize;
        for fast in 0..nums.len() {
            if nums[fast] != 0 {
                nums.swap(slow, fast);
                slow += 1;
            }
        }
    }
}
