impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: std::collections::HashMap<i32, usize> = std::collections::HashMap::new();
        nums.iter().for_each(|&num| *counts.entry(num).or_insert(0) += 1);

        let mut heap: std::collections::BinaryHeap<(usize, i32)> = counts
        .into_iter().map(|(num, count)| (count, num))
        .collect();

        (0..k)
            .filter_map(|_| heap.pop().map(|(_, num)| num))
            .collect()
    }
}
