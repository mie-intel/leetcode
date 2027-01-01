// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

use std::cmp::min;

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
		let mut l: i64 = 1;
        let mut r: i64 = n as i64 - 1;
        let mut answer: i64 = n as i64;
        while l <= r {
            let m = (l + r)/2;
            if self.isBadVersion(m as i32) {
                answer = min(answer, m);
                r = m - 1;
            }
            else {
                l = m + 1;
            }
        } 
        answer as i32
    }
}