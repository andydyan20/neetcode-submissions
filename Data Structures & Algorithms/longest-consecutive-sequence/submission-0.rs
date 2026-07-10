impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut set = HashSet::new();

        for num in &nums {
            set.insert(num);
        }

        let mut starts = Vec::with_capacity(n);
        for num in &nums {
            if !set.contains(&(num - 1)) {
                starts.push(num);
            }
        }
        
        let mut ans_max = 0;
        for s in &starts {
            let mut next = *s + 1;
            while set.contains(&next) {
                next += 1;
            }
            ans_max = max(ans_max, next - *s); 
        }

        ans_max
    }
}
