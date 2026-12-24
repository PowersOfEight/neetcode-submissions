impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut mp: HashMap<[u8; 26],Vec<String>> = HashMap::new();
        for s in strs {
            let mut counts = [0u8; 26];
            for letter in s.bytes() {
                counts[(letter - b'a') as usize] += 1;
            }
            mp.entry(counts).or_default().push(s);
        }
        mp.into_values().collect()
    }
}
