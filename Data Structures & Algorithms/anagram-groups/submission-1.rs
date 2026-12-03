impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut hashmap: HashMap<[u8; 26], Vec<usize>> = HashMap::new();
        for (idx, str) in strs.iter().enumerate() {
            let mut hash_arr = [0u8; 26];
            for chr in str.as_bytes() {
                hash_arr[(*chr - b'a') as usize] += 1;
            }
            hashmap.entry(hash_arr)
                .or_default()
                .push(idx);
        }
        hashmap.values().map(|indexes| {
            let mut v = Vec::new();
            for idx in indexes.iter() {
                v.push(strs[*idx].clone());
            }
            v
        }).collect()
    }
}
