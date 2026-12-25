impl Solution {
    pub fn find_content_children(mut g: Vec<i32>, mut s: Vec<i32>) -> i32 {
        g.sort_unstable();
        s.sort_unstable();
        let mut result = 0;
        let mut sp = 0;
        let mut gp = 0;
        while gp < g.len() && sp < s.len() {
            if g[gp] <= s[sp] {
                result += 1;
                gp += 1;
                sp += 1;
            } else {
                sp += 1;
            }
        }
        result
    }
}
