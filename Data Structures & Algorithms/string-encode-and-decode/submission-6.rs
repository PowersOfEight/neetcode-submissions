use std::fmt::Write as _;
impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let mut result: String = String::new();
        for s in strs {
            write!(&mut result, "{}#{}", s.len() as usize, s).unwrap();
        }
        result
    }

    pub fn decode(s: String) -> Vec<String> {
        let mut i: usize = 0;
        let mut start: usize = i;
        let mut result: Vec<String> = Vec::new();
        while i < s.len() {
            if s.chars().nth(i).unwrap() == '#' {
                let length = s[start..i].parse::<usize>().unwrap();
                result.push(String::from(&s[i+1..i+1+length]));
                i += 1 + length;
                start = i
            }
            i += 1;
        }
        result
    }
}
