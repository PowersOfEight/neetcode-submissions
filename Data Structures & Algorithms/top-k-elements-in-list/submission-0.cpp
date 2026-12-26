class Solution {
public:
    vector<int> topKFrequent(vector<int>& nums, int k) {
        // Start with the simplest algorithm
        // Use a hashmap for the counts (as per usual)
        std::unordered_map<int, int> counts;
        std::for_each(nums.begin(), nums.end(), [&counts](int& num) {counts[num]++;});

        // must use std::pair here as the underlying item type for
        // map entries
        using Pair = std::pair<int, int>;
        auto comparator = [](const Pair& left, const Pair& right) {
            return left.second < right.second;
        };

        // Now create the priority queue with the comparator 
        // function created in the previous step
        // This is called heapifying
        std::priority_queue<Pair, std::vector<Pair>, decltype(comparator)> max_heap( 
            counts.begin(), counts.end(), comparator
        );

        // Now we poll the priority queue for the top k elements
        std::vector<int> result;
        result.reserve(k);
        for (int i = 0; i < k && !max_heap.empty(); i++) {
            // don't forget that these are pairs, need to return the 'first' or key
            result.push_back(max_heap.top().first);
            max_heap.pop();
        }
        return result;

    }
};
