impl Solution {
    pub fn compress(chars: &mut Vec<char>) -> i32 {
        let mut start = 0;
        let mut written = 0;
        for i in 0..=chars.len() {
            if i == chars.len() || chars[i] != chars[start] {
                let len = i - start;
                chars[written] = chars[start];
                written += 1;
                if len > 1 {
                    // `% 10` gives the last digit first, so reverse the digits after the loop.
                    let digits_start = written;
                    let mut rest = len;
                    while rest > 0 {
                        chars[written] = (b'0' + (rest % 10) as u8) as char;
                        written += 1;
                        rest /= 10;
                    }
                    chars[digits_start..written].reverse();
                }
                start = i;
            }
        }
        written as i32
    }
}
