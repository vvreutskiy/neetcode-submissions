impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut hash: HashMap<i32, usize> = HashMap::with_capacity(nums.len());
        for idx in 0..nums.len() {
            let complement = target - nums[idx];
            match hash.get(&complement) {
                Some(existing_idx) => {
                    return vec![*existing_idx as i32, idx as i32];
                }
                None => {
                    hash.insert(nums[idx], idx);
                }
            }
        }
        vec![]
    }
}
