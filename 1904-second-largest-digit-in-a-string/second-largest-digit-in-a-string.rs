impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let bytes = s.as_bytes().to_vec();
        let mut vis: Vec<bool> = vec![false; 10];
        for i in 0..bytes.len() {
            if bytes[i] >= b'0' && bytes[i] <= b'9' {
                vis[(bytes[i] as u8 - b'0') as usize] = true;
            }
        }
        let mut cnt = 0;
        for i in (0..=9).rev() {
            if vis[i] {
                cnt += 1;
            }
            if cnt == 2 {
                return i as i32;
            }
        }
        return -1;
    }
}