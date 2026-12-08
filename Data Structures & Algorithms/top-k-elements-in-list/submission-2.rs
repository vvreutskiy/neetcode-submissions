impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::with_capacity(nums.len());
        for elem in nums.iter() {
            *counts.entry(*elem).or_insert(0) += 1;
        }
        let mut freqs = vec![vec![]; nums.len() + 1];
        for (num, count) in counts {
            freqs[count].push(num);
        }
        let mut result = Vec::with_capacity(k as usize);
        for freq in freqs.iter().rev() {
            for &num in freq {
                result.push(num);
                if result.len() == k as usize {
                    return result;
                }
            }
        }
        result
    }
}
