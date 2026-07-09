impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let mut s = String::new();
        for sub in &strs {
            let m = sub.len();
            s.push_str(&m.to_string());
            s.push('#');
            s.push_str(&sub);
        }

        s
    }

    pub fn decode(s: String) -> Vec<String> {
        let bytes = s.as_bytes();
        let mut ans = Vec::new();
        let mut i = 0;

        while i < bytes.len() {
            let mut len = 0;
            while bytes[i] != b'#' {
                len = len * 10 + (bytes[i] - b'0') as usize;
                i += 1;
            }

            i += 1;

            let sub = &s[i..i + len];
            ans.push(sub.to_string());

            i += len;
        }

        ans
    }
}
