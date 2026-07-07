use std::collections::HashMap;

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let n = nums.len();
        let mut fre: HashMap<i32, i32> = HashMap::with_capacity(n);
        let mut bucket: Vec<Vec<i32>> = vec![Vec::new(); n + 1];
        let mut ans: Vec<i32> = Vec::with_capacity(k as usize);
        let mut cnt = k;

        for num in nums {
            *fre.entry(num).or_insert(0) += 1;
        }
        for (&k, &v) in fre.iter() {
            // println!("v{} k{}", v, k);
            bucket[v as usize].push(k);
        }
        for i in (1..n + 1).rev() {
            // println!("{}", i);
            for &v in bucket[i].iter() {
                // println!("{}", v);
                if cnt == 0 {
                    return ans;
                }
                ans.push(v);
                cnt -= 1;
            }
        }

        ans
    }
}
