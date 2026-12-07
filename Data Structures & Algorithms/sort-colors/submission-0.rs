impl Solution {
    pub fn sort_colors(nums: &mut Vec<i32>) {
        let mut counts = [0u8; 3];
        for i in nums.iter() {
            counts[*i as usize] += 1;
        }
        let mut current_start = 0;
        for (num, count) in counts.iter().enumerate() {
            let slice = &mut nums[current_start..current_start + (*count as usize)];
            slice.fill(num as i32);
            current_start += *count as usize;
        }
    }
}
