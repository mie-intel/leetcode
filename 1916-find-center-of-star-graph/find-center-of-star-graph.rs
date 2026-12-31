impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let mut v: Vec<i32> = vec![0; 100005];
        for i in 0..edges.len() {
            v[edges[i][0] as usize] += 1;
            v[edges[i][1] as usize] += 1;
        }
        for i in 0..v.len() {
            if v[i] > 1 {
                return i as i32;
            }
        }
        return 0;
    }
}