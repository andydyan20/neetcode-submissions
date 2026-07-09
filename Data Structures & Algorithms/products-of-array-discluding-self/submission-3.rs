use std::collections::HashSet;

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut pro = 1;
        let mut ans = Vec::with_capacity(n);
        let mut set_0: HashSet<usize> = HashSet::new();

        for i in 0..n {
            let num = nums[i];
            if num == 0 {
                set_0.insert(i);
                continue;
            }
            pro *= num;
        }
        let len_set_0 = set_0.len();
        for i in 0..n {
            if len_set_0 == 0 {
                ans.push(pro / nums[i]);
                continue;
            }
            if len_set_0 > 1 {
                ans.push(0);
                continue;
            }

            let num = if set_0.contains(&i) { pro } else { 0 };
            ans.push(num);
        }

        ans
    }
}
