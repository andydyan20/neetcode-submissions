impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let n = strs.len();
        let mut s = String::new();
        s.push_str(&n.to_string());
        s.push('.');
        for sub in &strs {
            let m = sub.len();
            s.push_str(&m.to_string());
            s.push('.');
        }
        for sub in &strs {
            s.push_str(&sub.to_string());
        }
        
        s
    }

    pub fn decode(s: String) -> Vec<String> {
        let chars: Vec<char> = s.chars().collect();
        let len_chars = chars.len();
        let mut n = -1;
        let mut init_n = -1;
        let mut temp_s = String::new();
        let mut len_subs = Vec::new();
        let mut i_ans = 0 as i32;
        let mut ans = Vec::<String>::new();
        let mut last_i_sub = 0 as i32;
        
        for i in 0..len_chars {
            let c = chars[i];
            if n == -1 {
                if c != '.' {
                    temp_s.push(c);
                } else {
                    let num: i32 = temp_s.parse().unwrap();
                    if num == 0 {
                        return ans;
                    }
                    n = num;
                    init_n = n;
                    temp_s = String::new();
                }
                continue;
            }
            if n > 0 {
                if c != '.' {
                    temp_s.push(c);
                } else {
                    let num: i32 = temp_s.parse().unwrap();
                    len_subs.push(num);
                    n -= 1;
                    temp_s = String::new();
                }
                continue;
            }
            if last_i_sub == 0 {
                last_i_sub = i as i32 + len_subs[i_ans as usize];
            }
            if i == last_i_sub as usize {
                println!("{:?} {}", len_subs, last_i_sub);
                ans.push(temp_s);
                temp_s = String::new();
                i_ans += 1;
                last_i_sub = i as i32 + len_subs[i_ans as usize];
            }
            temp_s.push(c);
            
            
        }
        ans.push(temp_s);
        println!("{} {}", i_ans, last_i_sub);
        i_ans += 1;
        while i_ans < init_n && len_subs[i_ans as usize] == 0 {
            ans.push(String::new());
            i_ans += 1;
        }

        ans
    }
}
