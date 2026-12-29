impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.len() <= 1 {
            return nums.len() as i32;
        }
        let mut write = 1;
        let mut read_count = 1;
        for read in 1..nums.len() {
            if nums[read] != nums[write - 1] {
                nums[write] = nums[read];
                write += 1;
                read_count = 1;
            } else if nums[read] == nums[write - 1] && read_count < 2 {
                nums[write] = nums[read];
                write += 1;
                read_count += 1;
            }
        }
        write as i32 
    }
}