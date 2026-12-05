impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        if nums.is_empty() {
            panic!()
        }

        let (mut result, mut count) = (nums[0], 1);
        for num in nums.iter().skip(1) {
            if result == *num {
                count += 1;
            } else if count == 1 {
                result = *num;
            } else {
                count -= 1;
            }
        }

        result
    }
}
