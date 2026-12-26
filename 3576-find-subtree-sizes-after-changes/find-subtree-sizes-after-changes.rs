impl Solution {
    pub fn find_subtree_sizes(parent: Vec<i32>, s: String) -> Vec<i32> {
        let mut graph: Vec<Vec<usize>> = vec![vec![]; parent.len()];

        let mut par2: Vec<i32> = parent.clone();

        for i in 1..parent.len() {
            graph[parent[i] as usize].push(i);
        }

        let mut track: Vec<i32> = vec![-1; 26];
        let bytes = s.as_bytes();

        pub fn get(c: u8) -> usize {
            ((c) - b'a') as usize
        }

        pub fn dfs(
            cur: usize,
            track: &mut [i32],
            bytes: &[u8],
            graph: &[Vec<usize>],
            par2: &mut [i32],
        ) {
            let idx: usize = get(bytes[cur as usize]);
            let bef: i32 = track[idx];

            if bef != -1 {
                par2[cur] = bef;
            }

            track[idx] = cur as i32;
            for i in 0..graph[cur].len() {
                dfs(graph[cur][i], track, bytes, graph, par2);
            }
            track[idx] = bef;
        }

        dfs(0, &mut track, &bytes, &graph, &mut par2);

        let mut graph2: Vec<Vec<usize>> = vec![vec![]; par2.len()];

        for i in 1..par2.len() {
            if par2[i] != -1 {
                graph2[par2[i] as usize].push(i);
            }
        }

        let mut answer: Vec<i32> = vec![0; par2.len()];
        pub fn dfs2(cur: usize, graph2: &[Vec<usize>], answer: &mut [i32]) {
            answer[cur] = 1;
            for i in 0..graph2[cur].len() {
                dfs2(graph2[cur][i], graph2, answer);
                answer[cur] += answer[graph2[cur][i] as usize]
            }
        }

        dfs2(0, &mut graph2, &mut answer);

        answer
    }
}