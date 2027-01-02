impl Solution {
    pub fn make_good(s: String) -> String {
        let mut stack = Vec::<u8>::with_capacity(s.len());
        for &c in s.as_bytes() {
            if let Some(top) = stack.last()
                && c.eq_ignore_ascii_case(top)
                && c != *top
            {
                stack.pop();
            } else {
                stack.push(c);
            }
        }
        String::from_utf8(stack).unwrap()
    }
}
