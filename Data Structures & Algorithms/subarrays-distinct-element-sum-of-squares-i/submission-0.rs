impl Solution {
    pub fn sum_counts(nums: Vec<i32>) -> i32 {
        let mut total = 0i32;
        let mut hash = HashSet::<i32>::with_capacity(nums.len());
        for i in 0..nums.len() {
            for &num in nums.iter().skip(i) {
                hash.insert(num);
                total += (hash.len() as i32).pow(2);
            }
            hash.clear();
        }
        total
    }
}
