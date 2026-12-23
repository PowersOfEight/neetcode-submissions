impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
            let mut s_rank: HashMap<u8,i32> = HashMap::new();
            let mut t_rank: HashMap<u8,i32> = HashMap::new();

            for letter in s.bytes() {
                match s_rank.get(&letter) {
                    Some(rank) => s_rank.insert(letter, rank + 1),
                    None => s_rank.insert(letter, 1),
                };
            }

            for letter in t.bytes() {
                match t_rank.get(&letter) {
                    Some(rank) => t_rank.insert(letter, rank + 1),
                    None => t_rank.insert(letter, 1),
                };
            }

            for (letter, rank) in s_rank {
                match t_rank.get(&letter) {
                    Some(&o_rank) => if o_rank != rank {return false;},
                    None => {return false;},
                };
            }

            true
        
    }
}
