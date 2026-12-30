class Solution:

    def encode(self, strs: List[str]) -> str:
        result = []
        for i,s in enumerate(strs):
            result.append('<string>')
            result.append(s)
            result.append('</string>')
        return "".join(result)

    def find_positions(self, s: str) -> List[tuple[int,int]]:
        result: List[int] = []
        start_tag: str = '<string>'
        end_tag: str = '</string>'
        i: int = 0 # index of the full input string
        curr: int = 0 # current index of the tag
        reading: bool = False
        # Simple state machine with two states:
        # Either reading (True) or not (False)
        while i < len(s):
            if reading :
                # poll for an end tag
                if end_tag[curr] == s[i]:
                    curr += 1
                    if curr == len(end_tag):
                        begindx,endx = result[-1]
                        result[-1] = (begindx, i - curr + 1)
                        reading = False
                        curr = 0
                else:
                    curr = 0
            else :
                if start_tag[curr] == s[i]:
                    curr += 1
                    if curr == len(start_tag):
                        result.append((i + 1, -1))
                        reading = True
                        curr = 0
                else:
                    curr = 0
            i += 1
        return result

    def decode(self, s: str) -> List[str]:
        result: List[str] = []
        for (begindx, endx) in self.find_positions(s):
            result.append(s[begindx:endx])
        return result

