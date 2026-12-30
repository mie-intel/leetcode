use std::collections::HashMap;
impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut mp = HashMap::<&String, i32>::new();
        for i in 0..arr.len() {
        	*mp.entry(&arr[i]).or_insert(0) += 1;
        }
        let mut total = 0;
        for i in 0..arr.len() {
        	if mp[&arr[i]] == 1 {
        		total += 1;
        		if total == k {
        			return arr[i].clone();
        		}
        	}
        }        
    	"".to_string()
    }
}
