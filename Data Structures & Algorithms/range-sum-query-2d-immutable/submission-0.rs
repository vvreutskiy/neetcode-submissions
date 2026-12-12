pub struct NumMatrix {
    prefixes: Vec<Vec<i32>>,
}

impl NumMatrix {
    pub fn new(matrix: Vec<Vec<i32>>) -> Self {
        let mut prefixes = vec![vec![0; matrix[0].len() + 1]; matrix.len() + 1];
        for row_idx in 1..=matrix.len() {
            for col_idx in 1..=matrix[0].len() {
                prefixes[row_idx][col_idx] = matrix[row_idx - 1][col_idx - 1]
                    + prefixes[row_idx - 1][col_idx]
                    + prefixes[row_idx][col_idx - 1]
                    - prefixes[row_idx - 1][col_idx - 1]
            }
        }
        Self { prefixes }
    }

    pub fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (r1, c1, r2, c2) = (
            row1 as usize,
            col1 as usize,
            row2 as usize + 1,
            col2 as usize + 1,
        );
        self.prefixes[r2][c2] - self.prefixes[r1][c2] - self.prefixes[r2][c1]
            + self.prefixes[r1][c1]
    }
}
