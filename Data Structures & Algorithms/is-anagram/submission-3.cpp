class Solution {
public:
    bool isAnagram(string s, string t) {
        if (s.length() != t.length()) {
            return false;
        }
        int count[26]{};
        for (auto [left, right] : std::views::zip(s,t)) {
            count[left - 'a'] += 1;
            count[right - 'a'] -= 1;
        }
        return std::ranges::all_of(count, [](int x) { return x == 0;});
    }
};
