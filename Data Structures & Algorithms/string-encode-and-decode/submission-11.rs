impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let mut s = String::new();
        for sub in &strs {
            let m = sub.len();
            s.push_str(&m.to_string());
            s.push('#');
            s.push_str(&sub.to_string());
        }
        
        s
    }

    pub fn decode(s: String) -> Vec<String> {
        let chars: Vec<char> = s.chars().collect();
        let len_chars = chars.len();
        let mut temp_s = String::new();
        let mut last_i = -1;
        let mut ans = Vec::new();
        
        for i in 0..len_chars {
            let c = chars[i];
            let i = i as i32;
            if last_i < i {
                if c != '#' {
                    temp_s.push(c);
                    continue;
                }
                if temp_s == "0" {
                    ans.push(String::new());
                    temp_s = String::new();
                    continue;
                }
                let len: i32 = temp_s.parse().unwrap();
                last_i = i + len;
                temp_s = String::new();
                
            } else if last_i == i {
                temp_s.push(c);
                ans.push(temp_s);
                temp_s = String::new();
            } else if last_i > i {
                temp_s.push(c);
            }
            
            
            
        }
        ans
    }
}
