impl Solution {
    pub fn pivot_array(nums: Vec<i32>, pivot: i32) -> Vec<i32> {
        let mut result = vec![pivot; nums.len()];
        let (mut left, mut right) = (0, nums.len());
        for num in nums {
            match num.cmp(&pivot) {
                std::cmp::Ordering::Less => {
                    result[left] = num;
                    left += 1;
                },
                std::cmp::Ordering::Greater => {
                    result[right - 1] = num;
                    right -= 1;
                },
                _ => continue,
            }
        }
        result[right..].reverse();
        result
    }
}
