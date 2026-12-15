impl Solution {
    pub fn count_seniors(details: Vec<String>) -> i32 {
        let mut count = 0i32;
        for s in details.iter() {
            let age_str = &s.as_bytes()[11..13];
            let age: i16 = (age_str[0] as i16 - b'0' as i16) * 10 + (age_str[1] - b'0') as i16;
            if age > 60 {
                count += 1;
            }
        }
        count
    }
}
