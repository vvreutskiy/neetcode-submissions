impl Solution {
    pub fn merge_arrays(nums1: Vec<Vec<i32>>, nums2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let (mut p1, mut p2) = (0, 0);
        let mut result = Vec::<Vec<i32>>::with_capacity(nums1.len() + nums2.len());
        while p1 < nums1.len() && p2 < nums2.len() {
            let (x1, x2) = (&nums1[p1], &nums2[p2]);
            match x1[0].cmp(&x2[0]) {
                Ordering::Equal => {
                    result.push(vec![x1[0],x1[1] + x2[1]]);
                    p1 += 1;
                    p2 += 1;
                },
                Ordering::Less => {
                    result.push(x1.clone());
                    p1 += 1;
                },
                Ordering::Greater => {
                    result.push(x2.clone());
                    p2 += 1;
                }
            }
        }
        result.extend_from_slice(&nums1[p1..]);
        result.extend_from_slice(&nums2[p2..]);
        result
    }
}
