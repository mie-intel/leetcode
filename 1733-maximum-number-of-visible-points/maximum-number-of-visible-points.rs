use std::f64::consts::PI;

impl Solution {
    pub fn visible_points(points: Vec<Vec<i32>>, angle: i32, location: Vec<i32>) -> i32 {
        let mut new_p: Vec<Vec<f64>> = vec![];
        let mut same = 0;
        for i in 0..points.len() {
            let dx = points[i][0] as f64 - location[0] as f64;
            let dy = points[i][1] as f64 - location[1] as f64;
            if dx == 0.0 && dy == 0.0 {
                same += 1;
            } else {
                new_p.push(vec![dx, dy]);
            }
        }

        pub fn max(a: i32, b: i32) -> i32 {
            if a > b { a } else { b }
        }

        let mut angles: Vec<f64> = vec![];
        for i in 0..new_p.len() {
            angles.push(new_p[i][1].atan2(new_p[i][0]));
        }

        // sort
        angles.sort_by(f64::total_cmp);

        let mut len = angles.len();
        for i in 0..len {
            angles.push(angles[i] + PI * 2.0 as f64);
        }

        let rad = (angle as f64).to_radians();

        let mut answer = 0;

        // lakuin binser 2 kali
        for i in 0..len {
            // binser kiri
            let mut l: i32 = i as i32;
            let mut r: i32 = i as i32 + len as i32 - 1;

            while l <= r {
                let mut m: i32 = (l + r) / 2;
                if angles[m as usize] - angles[i as usize] <= rad {
                    answer = max(answer, m - i as i32 + 1);
                    l = m + 1;
                } else {
                    r = m - 1;
                }
            }
        }
        answer + same
    }
}