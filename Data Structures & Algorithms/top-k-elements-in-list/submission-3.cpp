class Solution {
public:
    vector<int> topKFrequent(vector<int>& nums, int k) {
        std::unordered_map<int, int> counts;
        std::for_each(nums.begin(), nums.end(), [&counts](int& num) {counts[num]++;});

        // this time we'll create buckets
        std::vector<std::vector<int>> buckets(nums.size() + 1);
        for (auto [num, freq] : counts) {
            buckets[freq].push_back(num);
        }

        std::vector<int> result;
        result.reserve(k);
        for (int freq = buckets.size() - 1; freq >= 1 && result.size() < k; freq--) {
            for (int num : buckets[freq]) {
                result.push_back(num);
                if (result.size() >= k) {
                    break;
                }
            }
        }
        return result;
    }
};
