//20×20 occupancy bitmap used for collision prediction

#[derive(Clone, Debug)]
pub struct State {
    board: Vec<Vec<bool>>,          

}
impl State {
    pub fn new() -> Self {
        Self { board: vec![vec![false; 20]; 20] }
    }

    #[inline]
    pub fn is_occupied(&self, x: usize, y: usize) -> bool {
        x < 20 && y < 20 && self.board[x][y]
    }

    #[inline]
    pub fn occupy(&mut self, x: usize, y: usize) {
        if x < 20 && y < 20 {
            self.board[x][y] = true;
        }
    }
}
