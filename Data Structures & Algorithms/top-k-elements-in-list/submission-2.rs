impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        // Create the counts map
        let mut counts: HashMap<i32, usize> = HashMap::new();
        nums.iter().for_each(|&num| *counts.entry(num).or_insert(0) +=1 );

        // divide this into buckets
        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); nums.len() + 1];
        for (num, freq) in counts {
            buckets[freq].push(num);
        }

        // now we just take the top k elements
        // note how rust's idiomatic way of doing this
        // is monadic
        buckets.into_iter()
            .rev() // <-- reverse the list
            .flatten() // <-- will skip empty lists
            .take(k as usize) // <-- only take k elements
            .collect()
    }
}
