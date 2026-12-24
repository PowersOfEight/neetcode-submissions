impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut mp: HashMap<String,Vec<String>> = HashMap::new();

        for s in strs {
            let mut letters = s.as_bytes().to_vec();
            letters.sort_unstable();
            let hash: String = String::from_utf8(letters).unwrap();
            match mp.get_mut(&hash) {
                Some(v) => {v.push(s);},
                None => {mp.insert(hash, vec![s]);},
            }
        }
        mp.into_values().collect()

    }
}
