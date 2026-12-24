impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut diffs: std::collections::HashMap<i32, usize> = HashMap::new();
        for (i, val) in nums.iter().enumerate() {
            if let Some(&x) = diffs.get(val) {
                return vec![x as i32,i as i32];
            } else {
                diffs.insert(target - val, i);
            }
        }
        vec![-1,-1]
    }
}
