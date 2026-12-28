use std::cmp::{max, min};

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let mut v: Vec<i32> = vec![0; lights.len() + 2];
        for i in 0..lights.len() {
            if lights[i] != 0 {
                v[max(0, i as i32 - lights[i]) as usize] += 1;
                v[min(lights.len() - 1, i + lights[i] as usize) + 1 as usize] -= 1;
            }
        }
        for i in 1..lights.len() {
            v[i] += v[i - 1];
        }
        let mut answer: i32 = 0;
        let mut cnt: i32 = 0;
        for i in 0..lights.len() {
            print!("{} ", v[i]);
            if v[i] == 0 {
                cnt += 1;
            } else {
                answer += cnt / 3 + (cnt % 3 != 0) as i32;
                cnt = 0;
            }
        }
        answer += cnt / 3 + (cnt % 3 != 0) as i32;
        answer
    }
}