impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut A: Vec<bool> = vec![false; 101];
        for i in 0..bulbs.len(){
            A[bulbs[i] as usize] = !A[(bulbs[i]) as usize];
        }
        let mut res: Vec<i32> = Vec::new();
        for i in 0..101 {
            if(A[i] == true) {
                res.push((i) as i32);
            }
        }
        res
    }
}