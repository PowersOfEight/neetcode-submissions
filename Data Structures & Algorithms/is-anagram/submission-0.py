class Solution:
    def isAnagram(self, s: str, t: str) -> bool:
        if len(s) != len(t) :
            return False
        
        s_dict = {}

        t_dict = {}

        for letter in s :
            s_dict[letter] = s_dict.get(letter, 0) + 1
        
        for letter in t :
            t_dict[letter] = t_dict.get(letter, 0) + 1

        for key in s_dict :
            if t_dict.get(key, -1) != s_dict[key]:
                return False
        return True