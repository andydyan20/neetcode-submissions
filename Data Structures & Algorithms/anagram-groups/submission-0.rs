use std::collections::HashMap;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::with_capacity(strs.len());

        for s in &strs {
            let mut chars: Vec<char> = s.chars().collect();
            chars.sort();
            let order_s: String = chars.into_iter().collect();
            map.entry(order_s).or_default().push(s.to_string());
        }

        map.values().cloned().collect()
    }
}
