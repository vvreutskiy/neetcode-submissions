pub struct NumArray {
    prefixes: Vec<i32>
}

impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        let mut prefixes = Vec::with_capacity(nums.len());
        let mut acc = 0;
        for i in nums {
            acc += i;
            prefixes.push(acc);
        }
        dbg!(&prefixes);
        Self {
            prefixes
        }
    }

    /// Sum of nums[left..=right].
    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        let subtrahend = if left > 0 {
            self.prefixes[left as usize - 1]
        } else {
            0
        };
        self.prefixes[right as usize] - subtrahend
    }
}