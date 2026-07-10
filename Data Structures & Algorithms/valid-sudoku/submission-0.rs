use std::collections::HashSet;

impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let n = board.len();

        let mut rows = vec![HashSet::new(); n];
        let mut cols = vec![HashSet::new(); n];
        let mut squares = vec![HashSet::new(); n];

        for i in 0..n {
            for j in 0..n {
                let num = board[i][j];
                if num == '.' {
                    continue;
                }
                if rows[i].contains(&num) {
                    return false;
                }
                if cols[j].contains(&num) {
                    return false;
                }
                let square_idx = (i / 3) * 3 + j / 3; 
                if squares[square_idx].contains(&num) {
                    return false;
                }
                rows[i].insert(num);
                cols[j].insert(num);
                squares[square_idx].insert(num);
            }
        }
        return true;
    }
}
