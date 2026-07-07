use std::collections::HashMap;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut map: HashMap<i32, usize> = HashMap::new();

        for (i, num) in nums.into_iter().enumerate() {
            if let Some(v) = map.get(&(target - num)) {
                return vec![*v as i32, i as i32];
            } else {
                map.insert(num, i);
            }
        } 

        vec![-1, -1]
    }
}
