use std::cmp::max;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let mut bit: Vec<i32> = vec![0; n as usize];
        for i in 0..edges.len() {
            bit[edges[i][1] as usize] |= 1 << edges[i][0];
        }
        let nn = 1 << n;
        let mut dp = vec![-1; nn];
        dp[0] = 0;
        for i in 1..nn {
            for j in 0..n {
                if i & (1 << j) > 0
                    && (bit[j as usize] & i as i32) >= bit[j as usize]
                    && dp[i & !(1 << j)] != -1
                {
                    let cnt = i.count_ones() as i32;
                    dp[i] = max(dp[i], dp[i & !(1 << j)] + score[j as usize] * (cnt));
                }
            }
        }
        dp[nn - 1]
    }
}
